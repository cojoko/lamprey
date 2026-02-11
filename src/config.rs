use color_eyre::Result;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub context: String,
    #[serde(default)]
    pub contexts: HashMap<String, ContextConfig>,
    #[serde(
        default = "default_refresh_interval",
        with = "humantime_serde"
    )]
    pub refresh_interval: std::time::Duration,
    #[serde(default = "default_scope")]
    pub default_scope: String,
    #[serde(default)]
    pub keybindings: KeybindingsConfig,
    #[serde(default)]
    pub theme: ThemeConfig,
}

fn default_refresh_interval() -> std::time::Duration {
    std::time::Duration::from_secs(5)
}

fn default_scope() -> String {
    "example".to_string()
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct ContextConfig {
    #[serde(flatten)]
    pub values: HashMap<String, serde_yaml::Value>,
}

/// Runtime context passed to ResourceScope::fetch()
#[derive(Debug, Clone)]
pub struct Context {
    pub name: String,
    pub values: HashMap<String, serde_yaml::Value>,
}

impl Context {
    pub fn get_str(&self, key: &str) -> Option<&str> {
        self.values.get(key).and_then(|v| v.as_str())
    }
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct KeybindingsConfig {
    #[serde(default)]
    pub global: HashMap<String, String>,
    #[serde(default)]
    pub table: HashMap<String, String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct ThemeConfig {
    #[serde(default)]
    pub header: StyleDef,
    #[serde(default)]
    pub selected: StyleDef,
    #[serde(default)]
    pub error: StyleDef,
    #[serde(default)]
    pub breadcrumb: StyleDef,
    #[serde(default)]
    pub status_bar: StyleDef,
    #[serde(default)]
    pub filter_highlight: StyleDef,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct StyleDef {
    pub fg: Option<String>,
    pub bg: Option<String>,
    #[serde(default)]
    pub bold: bool,
    #[serde(default)]
    pub italic: bool,
}

impl Config {
    pub fn load(path: Option<&Path>) -> Result<Self> {
        let config_path = match path {
            Some(p) => p.to_path_buf(),
            None => find_config_file()?,
        };

        if config_path.exists() {
            let contents = std::fs::read_to_string(&config_path)?;
            let config: Config = serde_yaml::from_str(&contents)?;
            tracing::info!("Loaded config from {}", config_path.display());
            Ok(config)
        } else {
            tracing::info!("No config file found, using defaults");
            Ok(Config::default())
        }
    }

    pub fn active_context(&self) -> Context {
        let ctx_config = self.contexts.get(&self.context);
        Context {
            name: self.context.clone(),
            values: ctx_config
                .map(|c| c.values.clone())
                .unwrap_or_default(),
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            context: "default".to_string(),
            contexts: HashMap::new(),
            refresh_interval: default_refresh_interval(),
            default_scope: default_scope(),
            keybindings: KeybindingsConfig::default(),
            theme: ThemeConfig::default(),
        }
    }
}

fn find_config_file() -> Result<PathBuf> {
    // Check current directory first
    let local = PathBuf::from("lamprey.yaml");
    if local.exists() {
        return Ok(local);
    }

    // Check XDG config directory
    if let Some(config_dir) = dirs::config_dir() {
        let xdg_path = config_dir.join("lamprey").join("lamprey.yaml");
        if xdg_path.exists() {
            return Ok(xdg_path);
        }
    }

    // Return the local path (will be handled as "not found" by caller)
    Ok(local)
}
