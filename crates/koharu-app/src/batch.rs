//! Headless folder processing for the command line.
//!
//! Each input folder becomes a new library project, is processed with the
//! requested stages in project order, and has its source script written next to
//! the other exports. The desktop window, canvas, and IPC channels are not
//! involved, so pipeline output is committed directly to the project session.

use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result, bail};
use koharu_pipeline::{
    Committer, Operation, Pipeline, Progress, Request, RunStatus, Scope, Stage, StageOutput,
};
use koharu_scene::Snapshot;

use crate::commands::{
    import,
    project::{Project, ProjectLibrary},
};

pub struct Batch {
    /// Folders to import, one project each, processed in the given order.
    pub inputs: Vec<PathBuf>,
    /// Directory that receives one `<folder>.txt` per input.
    pub output: PathBuf,
    /// Prepended to each folder name to form its project name.
    pub project_prefix: String,
    pub stages: Vec<Stage>,
}

pub async fn batch(batch: Batch) -> Result<()> {
    if batch.inputs.is_empty() {
        bail!("no input folders were given");
    }
    let names = batch
        .inputs
        .iter()
        .map(|input| {
            input
                .file_name()
                .and_then(|name| name.to_str())
                .map(str::to_owned)
                .with_context(|| format!("{} has no usable folder name", input.display()))
        })
        .collect::<Result<Vec<_>>>()?;
    tokio::fs::create_dir_all(&batch.output)
        .await
        .with_context(|| format!("failed to create {}", batch.output.display()))?;

    #[cfg(target_os = "windows")]
    koharu_runtime::Store::configure(
        std::env::current_exe()
            .context("failed to locate the Koharu executable")?
            .parent()
            .context("the Koharu executable has no parent directory")?
            .join("store"),
    )?;
    koharu_ml::init()
        .await
        .context("failed to initialize the ML runtime")?;
    let pipeline = Pipeline::load(koharu_ml::device(false))?;
    let library = ProjectLibrary::new()?;

    let operation = if batch.stages.len() == Stage::ALL.len() {
        Operation::Full
    } else {
        Operation::Stages {
            stages: batch.stages.clone(),
        }
    };
    let mut failures = Vec::new();
    for (input, name) in batch.inputs.iter().zip(&names) {
        let project = format!("{}{name}", batch.project_prefix);
        let output = batch.output.join(format!("{name}.txt"));
        println!("[{name}] {} -> {}", input.display(), output.display());
        if let Err(error) =
            process_folder(&pipeline, &library, input, &project, &operation, &output).await
        {
            eprintln!("[{name}] failed: {error:#}");
            failures.push(name.clone());
        }
    }
    if !failures.is_empty() {
        bail!("{} folder(s) failed: {}", failures.len(), failures.join(", "));
    }
    Ok(())
}

async fn process_folder(
    pipeline: &Pipeline,
    library: &ProjectLibrary,
    input: &Path,
    name: &str,
    operation: &Operation,
    output: &Path,
) -> Result<()> {
    if !input.is_dir() {
        bail!("{} is not a folder", input.display());
    }
    let files = import::folder_files(input);
    if files.is_empty() {
        bail!("no supported images were found in {}", input.display());
    }
    let pages = tokio::task::spawn_blocking(move || import::import(files))
        .await
        .context("page import worker stopped unexpectedly")??;
    let mut project = library
        .create(name)
        .await
        .with_context(|| format!("failed to create project {name:?}"))?;
    project.add_pages(pages).await?;
    println!("  project {name:?}: {} pages", project.snapshot().pages().len());

    let steps = std::sync::Mutex::new((0_usize, 0_usize));
    let request = Request {
        operation: operation.clone(),
        scope: Scope::Project,
        progress: Some(std::sync::Arc::new(move |event| {
            let mut steps = steps.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            match event {
                Progress::Started { pages, stages } => {
                    *steps = (0, pages.len() * stages.len());
                }
                Progress::Loading { stage, model, .. } => {
                    println!("  loading {model} for {stage}");
                }
                Progress::Finished { stage, elapsed, .. } => {
                    steps.0 += 1;
                    println!(
                        "  [{}/{}] {stage} {:.1}s",
                        steps.0,
                        steps.1,
                        elapsed.as_secs_f64()
                    );
                }
                Progress::Skipped { stage, .. } => {
                    steps.0 += 1;
                    println!("  [{}/{}] {stage} skipped", steps.0, steps.1);
                }
                Progress::Running { .. } => {}
            }
        })),
        ..Request::default()
    };
    let snapshot = project.snapshot();
    let mut committer = ProjectCommitter {
        project: &mut project,
    };
    let report = pipeline
        .execute(snapshot, request, &mut committer)
        .await
        .map_err(|error| anyhow::anyhow!("{error:#}"))?;
    if report.status == RunStatus::Stopped {
        bail!("processing stopped before finishing");
    }

    let script = project.snapshot().source_script()?;
    tokio::fs::write(output, script)
        .await
        .with_context(|| format!("failed to write {}", output.display()))?;
    Ok(())
}

struct ProjectCommitter<'a> {
    project: &'a mut Project,
}

#[async_trait::async_trait]
impl Committer for ProjectCommitter<'_> {
    async fn commit(&mut self, output: StageOutput) -> Result<Snapshot> {
        if let Some(commit) = self.project.commit_rebased(output.patch).await? {
            self.project.record_commit(&commit);
        }
        Ok(self.project.snapshot())
    }
}
