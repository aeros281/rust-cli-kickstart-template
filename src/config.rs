use anyhow::Result;
use figment::{
    Figment,
    providers::{Format, Json, Toml, Yaml, Env},
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    /// Application-specific settings go here.
    pub app: AppConfig,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AppConfig {
    pub name: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            app: AppConfig {
                name: "world".to_string(),
            },
        }
    }
}

impl Config {
    /// Resolves config from (lowest → highest priority):
    ///   1. Compiled-in defaults
    ///   2. `$HOME/.config/{{ project_name }}/config.{toml,yaml,json}`
    ///   3. `./{{ project_name }}.{toml,yaml,json}` in the working directory
    ///   4. `APP_` environment variables  (e.g. `APP_APP__NAME=foo`)
    ///   5. Explicit `--config` path
    pub fn parse(explicit: Option<&str>) -> Result<Self> {
        let mut fig = Figment::from(figment::providers::Serialized::defaults(Config::default()));

        if let Some(home) = dirs::home_dir() {
            let base = home.join(".config").join("{{ project_name }}");
            fig = fig
                .admerge(Toml::file(base.join("config.toml")))
                .admerge(Yaml::file(base.join("config.yaml")))
                .admerge(Json::file(base.join("config.json")));
        }

        fig = fig
            .admerge(Toml::file("{{ project_name }}.toml"))
            .admerge(Yaml::file("{{ project_name }}.yaml"))
            .admerge(Json::file("{{ project_name }}.json"))
            .admerge(Env::prefixed("APP_").split("__"));

        if let Some(path) = explicit {
            let p = PathBuf::from(path);
            fig = match p.extension().and_then(|e| e.to_str()) {
                Some("toml") => fig.admerge(Toml::file(p)),
                Some("yaml") | Some("yml") => fig.admerge(Yaml::file(p)),
                Some("json") => fig.admerge(Json::file(p)),
                _ => fig.admerge(Toml::file(p)),
            };
        }

        Ok(fig.extract()?)
    }
}
