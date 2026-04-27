use anyhow::Result;
use clap::{Parser, Subcommand};
use commands::Command;
use tracing::debug;

mod commands;
mod config;

#[derive(Parser)]
#[command(author, version, about)]
struct Cli {
    /// Path to config file (default: auto-discovered)
    #[arg(long)]
    config: Option<String>,

    /// Log level: error, warn, info, debug, trace
    #[arg(long, default_value = "warn")]
    log_level: String,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Show the resolved configuration
    ShowConfig,
    /// Say hello
    Hello(commands::hello::HelloArgs),
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| cli.log_level.parse().unwrap()),
        )
        .init();

    let cfg = config::Config::parse(cli.config.as_deref())?;
    debug!(?cfg, "resolved config");

    match cli.command {
        Commands::ShowConfig => commands::show_config::ShowConfig.run(&cfg),
        Commands::Hello(args) => args.run(&cfg),
    }
}
