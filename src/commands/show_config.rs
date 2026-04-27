use anyhow::Result;
use crate::{commands::Command, config::Config};

pub struct ShowConfig;

impl Command for ShowConfig {
    fn run(&self, cfg: &Config) -> Result<()> {
        println!("{cfg:#?}");
        Ok(())
    }
}
