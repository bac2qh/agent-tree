use anyhow::{Context, Result};
use clap::Parser;
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "agent-tree", about = "TUI for orchestrating multiple agent sessions")]
pub struct Cli {
    /// Path to config file
    #[arg(short, long, default_value = "orchestrator.toml")]
    pub config: PathBuf,

    /// Run in inner mode (inside tmux session). Not intended for direct use.
    #[arg(long)]
    pub inner: bool,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    #[serde(default = "default_hook_port")]
    pub hook_port: u16,
    #[serde(default)]
    pub sessions: Vec<SessionConfig>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct SessionConfig {
    pub name: String,
    pub project_dir: String,
    pub prompt: String,
    #[serde(default)]
    pub allowed_tools: Vec<String>,
    #[serde(default = "default_group")]
    pub group: String,
    #[serde(default)]
    pub auto_start: bool,
    /// Override the command (default: "claude"). Use for mock testing.
    #[serde(default)]
    pub command: Option<String>,
}

fn default_hook_port() -> u16 {
    19280
}

fn default_group() -> String {
    "default".to_string()
}

impl Config {
    pub fn load(path: &PathBuf) -> Result<Self> {
        if !path.exists() {
            return Ok(Config {
                hook_port: default_hook_port(),
                sessions: vec![],
            });
        }
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read config: {}", path.display()))?;
        let config: Config =
            toml::from_str(&content).with_context(|| "Failed to parse config TOML")?;
        Ok(config)
    }
}
