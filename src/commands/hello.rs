use anyhow::Result;
use clap::Args;
use tracing::debug;
use crate::{commands::Command, config::Config};

#[derive(Args)]
pub struct HelloArgs {
    /// Override the name to greet
    #[arg(long)]
    name: Option<String>,
}

impl Command for HelloArgs {
    fn run(&self, cfg: &Config) -> Result<()> {
        let name = self.name.as_deref().unwrap_or(&cfg.app.name);
        debug!(name, "greeting");
        println!("Hello, {name}!");
        Ok(())
    }
}
