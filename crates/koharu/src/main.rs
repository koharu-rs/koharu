#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(target_os = "windows")]
mod elevation;
#[cfg(all(target_os = "linux", target_env = "gnu"))]
mod mallinfo;

use std::{io::IsTerminal as _, path::PathBuf};

use ::sentry::integrations::tracing::{BreadcrumbLayer, ErrorLayer, LogLayer, SpanLayer};
use clap::Parser as _;
use koharu::panic;
use koharu::sentry;
use tracing_subscriber::{Layer as _, filter::LevelFilter, layer::SubscriberExt as _};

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

#[tauri_runtime_cef::cef_entry_point]
fn main() {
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
    let cli = Cli::parse();
    #[cfg(target_os = "windows")]
    if elevation::hand_off(cli.de_elevated) {
        return;
    }
    panic::install();
    tracing::subscriber::set_global_default(
        tracing_subscriber::registry()
            .with(
                tracing_subscriber::filter::EnvFilter::builder()
                    .with_default_directive(tracing::Level::INFO.into())
                    .from_env_lossy()
                    // Tauri runs an async command inside its own DEBUG span,
                    // made where the commands are dispatched; it carries the
                    // command's span, and with it the interface's trace, into
                    // the command's task.
                    .add_directive(
                        "koharu_desktop::commands=debug"
                            .parse()
                            .expect("the directive parses"),
                    )
                    // The `cef` crate's texture importer logs every frame.
                    .add_directive("cef=warn".parse().expect("the directive parses")),
            )
            // INFO and up as spans, logs, and breadcrumbs, since a crash report
            // carries breadcrumbs and not logs; errors as issues.
            .with(SpanLayer::new().with_filter(LevelFilter::INFO))
            .with(LogLayer::new().with_filter(LevelFilter::INFO))
            .with(BreadcrumbLayer::new().with_filter(LevelFilter::INFO))
            .with(ErrorLayer::new().with_filter(LevelFilter::ERROR))
            .with(
                tracing_subscriber::fmt::layer()
                    .with_writer(std::io::stderr)
                    .with_ansi(std::io::stderr().is_terminal()),
            ),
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
