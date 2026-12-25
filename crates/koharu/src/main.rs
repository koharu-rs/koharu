#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(all(target_os = "linux", target_env = "gnu"))]
mod mallinfo;

use clap::Parser as _;
use koharu::panic;
use koharu::sentry;
use koharu_app as app;
use tracing_subscriber::{Layer as _, filter::filter_fn, layer::SubscriberExt as _};

#[derive(clap::Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(clap::Subcommand)]
enum Command {
    /// Import each folder into a new project, process every page, and export its text.
    Batch {
        /// Folders of page images; each becomes its own project.
        #[arg(required = true)]
        inputs: Vec<std::path::PathBuf>,
        /// Directory that receives one `<folder>.txt` per input.
        #[arg(short, long)]
        output: std::path::PathBuf,
        /// Prepended to each folder name to form its project name.
        #[arg(long, default_value = "")]
        project_prefix: String,
        /// Stages to run, in pipeline order regardless of how they are listed.
        #[arg(
            long,
            value_delimiter = ',',
            default_value = "detection,ocr,scene"
        )]
        stages: Vec<koharu_pipeline::Stage>,
    },
}

#[tokio::main]
#[tauri::cef_entry_point]
async fn main() {
    #[cfg(target_os = "windows")]
    {
        // SAFETY: This only requests the existing parent console. It does not allocate one.
        let _ = unsafe {
            windows::Win32::System::Console::AttachConsole(
                windows::Win32::System::Console::ATTACH_PARENT_PROCESS,
            )
        };
    }

    let cli = Cli::parse();
    let _guard = sentry::initialize();
    panic::install();
    let filter = filter_fn(|metadata| metadata.target() != "koharu_metrics");
    tracing::subscriber::set_global_default(
        tracing_subscriber::registry()
            .with(
                tracing_subscriber::filter::EnvFilter::builder()
                    .with_default_directive(tracing::Level::INFO.into())
                    .from_env_lossy(),
            )
            .with(sentry::tracing_layer().with_filter(filter.clone()))
            .with(koharu_metrics::layer())
            .with(koharu::tracing::TimingLayer::new().with_filter(filter)),
    )
    .expect("failed to set the global tracing subscriber");
    match cli.command {
        Some(Command::Batch {
            inputs,
            output,
            project_prefix,
            stages,
        }) => {
            let result = app::batch(app::Batch {
                inputs,
                output,
                project_prefix,
                stages,
            })
            .await;
            koharu_metrics::shutdown();
            if let Err(error) = result {
                eprintln!("error: {error:#}");
                std::process::exit(1);
            }
        }
        None => tokio::task::block_in_place(|| app::run(tauri::generate_context!()))
            .expect("failed to run the desktop application"),
    }
}
