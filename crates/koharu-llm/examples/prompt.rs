use anyhow::Result;
use clap::Parser;
use koharu_llm::{AgentBuilder, Size, rig::completion::Message};

#[derive(Debug, Parser)]
struct Cli {
    /// A `vendor/model` reference; one of Koharu's own runs on llama.cpp, and
    /// may name a quantization after a colon.
    #[arg(short, long, default_value = "koharu/index-translate-9b")]
    model: String,

    #[arg(short, long, value_name = "TEXT")]
    prompt: String,

    #[arg(short, long, value_name = "TEXT")]
    system: Option<String>,

    /// The most tokens a local model holds, prompt and answer together.
    #[arg(long, default_value_t = 4096)]
    context: u32,

    /// Overrides the model's own sampling temperature; 0 decodes greedily.
    #[arg(long)]
    temperature: Option<f64>,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    let cli = Cli::parse();

    let size = Size {
        sequences: 1,
        context: cli.context,
        images: false,
    };
    let model = koharu_llm::connect(&cli.model, size).await?;
    let mut agent = AgentBuilder::new(model);
    if let Some(system) = &cli.system {
        agent = agent.preamble(system);
    }
    if let Some(temperature) = cli.temperature {
        agent = agent.temperature(temperature);
    }
    let answer = agent.build().prompt(Message::user(cli.prompt)).await?;
    println!("{}", answer.output());

    Ok(())
}
