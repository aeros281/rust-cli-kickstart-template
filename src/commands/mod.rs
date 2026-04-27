use anyhow::Result;
use crate::config::Config;

pub mod hello;
pub mod show_config;

pub trait Command {
    fn run(&self, cfg: &Config) -> Result<()>;
}
