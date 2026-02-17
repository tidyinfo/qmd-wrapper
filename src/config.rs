use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    pub server: ServerConfig,
    /// Session ID for MCP server (persisted across invocations)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

impl Config {
    pub fn load() -> Result<Self> {
        // Look for config file next to the binary
        let exe_path = std::env::current_exe()
            .context("Failed to get executable path")?;
        let exe_dir = exe_path.parent()
            .context("Executable has no parent directory")?;

        let mut config_paths = vec![
            exe_dir.join("qmd.toml"),
            exe_dir.join("config.toml"),
            PathBuf::from("/etc/qmd/config.toml"),
        ];

        // Also check user home directory
        if let Some(home) = dirs::home_dir() {
            config_paths.push(home.join(".config").join("qmd").join("config.toml"));
            config_paths.push(home.join(".qmd.toml"));
        }

        for path in config_paths {
            if path.exists() {
                let content = std::fs::read_to_string(&path)
                    .with_context(|| format!("Failed to read config file: {}", path.display()))?;
                let config: Config = toml::from_str(&content)
                    .with_context(|| format!("Failed to parse config file: {}", path.display()))?;
                return Ok(config);
            }
        }

        // Return default config if no file found
        Ok(Config {
            server: ServerConfig {
                host: "localhost".to_string(),
                port: 8181,
            },
            session_id: None,
        })
    }

    pub fn server_url(&self) -> String {
        format!("http://{}:{}", self.server.host, self.server.port)
    }

    /// Get the primary config path (first existing or default to binary dir)
    pub fn get_config_path() -> Result<PathBuf> {
        let exe_path = std::env::current_exe()
            .context("Failed to get executable path")?;
        let exe_dir = exe_path.parent()
            .context("Executable has no parent directory")?;

        let config_paths = vec![
            exe_dir.join("qmd.toml"),
            exe_dir.join("config.toml"),
            PathBuf::from("/etc/qmd/config.toml"),
        ];

        // Check existing configs
        for path in &config_paths {
            if path.exists() {
                return Ok(path.clone());
            }
        }

        // Default to binary directory
        Ok(exe_dir.join("qmd.toml"))
    }

    /// Save config to specified path
    pub fn save(&self, path: &PathBuf) -> Result<()> {
        // Ensure parent directory exists
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create directory: {}", parent.display()))?;
        }

        let content = toml::to_string_pretty(self)
            .context("Failed to serialize config to TOML")?;

        std::fs::write(path, content)
            .with_context(|| format!("Failed to write config file: {}", path.display()))?;

        Ok(())
    }

    /// Create a new config with given host and port
    pub fn new(host: String, port: u16) -> Self {
        Self {
            server: ServerConfig { host, port },
            session_id: None,
        }
    }

    /// Update the session ID and save to config file
    pub fn set_session_id(&mut self, session_id: String) {
        self.session_id = Some(session_id);
    }

    /// Get the session ID if available
    pub fn get_session_id(&self) -> Option<&str> {
        self.session_id.as_deref()
    }
}
