use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub window: WindowConfig,
    pub graph: GraphConfig,
    pub analysis: AnalysisConfig,
    pub ui: UiConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowConfig {
    pub width: u32,
    pub height: u32,
    pub maximized: bool,
    pub position: Option<(i32, i32)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphConfig {
    pub default_zoom: f32,
    pub min_zoom: f32,
    pub max_zoom: f32,
    pub node_size: f32,
    pub edge_width: f32,
    pub animation_speed: f32,
    pub show_grid: bool,
    pub grid_size: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisConfig {
    pub max_instructions: usize,
    pub auto_cfg: bool,
    pub disasm_engine: String,
    pub cache_results: bool,
    pub cache_size_mb: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiConfig {
    pub theme: String,
    pub font_family: String,
    pub font_size: u8,
    pub show_line_numbers: bool,
    pub auto_save_interval: u32,
    pub recent_files_limit: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            window: WindowConfig::default(),
            graph: GraphConfig::default(),
            analysis: AnalysisConfig::default(),
            ui: UiConfig::default(),
        }
    }
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            width: 1200,
            height: 800,
            maximized: false,
            position: None,
        }
    }
}

impl Default for GraphConfig {
    fn default() -> Self {
        Self {
            default_zoom: 1.0,
            min_zoom: 0.1,
            max_zoom: 5.0,
            node_size: 20.0,
            edge_width: 1.0,
            animation_speed: 1.0,
            show_grid: true,
            grid_size: 20.0,
        }
    }
}

impl Default for AnalysisConfig {
    fn default() -> Self {
        Self {
            max_instructions: 10000,
            auto_cfg: true,
            disasm_engine: "placeholder".to_string(),
            cache_results: true,
            cache_size_mb: 100,
        }
    }
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            font_family: "system".to_string(),
            font_size: 12,
            show_line_numbers: true,
            auto_save_interval: 300,
            recent_files_limit: 10,
        }
    }
}

#[derive(Debug)]
pub struct ConfigManager {
    config: Config,
    config_path: PathBuf,
}

impl ConfigManager {
    pub fn new() -> Self {
        let config_dir = Self::config_dir();
        let config_path = config_dir.join("revenge.toml");
        
        Self {
            config: Self::load_or_default(&config_path),
            config_path,
        }
    }

    fn config_dir() -> PathBuf {
        if let Some(home) = dirs::home_dir() {
            home.join(".config").join("revenge")
        } else {
            PathBuf::from(".revenge")
        }
    }

    fn load_or_default(path: &PathBuf) -> Config {
        if path.exists() {
            match std::fs::read_to_string(path) {
                Ok(content) => match toml::from_str(&content) {
                    Ok(config) => config,
                    Err(e) => {
                        eprintln!("Failed to parse config file: {}", e);
                        Config::default()
                    }
                },
                Err(e) => {
                    eprintln!("Failed to read config file: {}", e);
                    Config::default()
                }
            }
        } else {
            Config::default()
        }
    }

    pub fn save(&self) -> Result<()> {
        if let Some(parent) = self.config_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let content = toml::to_string_pretty(&self.config)?;
        std::fs::write(&self.config_path, content)?;
        Ok(())
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn config_mut(&mut self) -> &mut Config {
        &mut self.config
    }

    pub fn update<F>(&mut self, updater: F) -> Result<()>
    where
        F: FnOnce(&mut Config),
    {
        updater(&mut self.config);
        self.save()
    }

    pub fn reset_to_default(&mut self) -> Result<()> {
        self.config = Config::default();
        self.save()
    }

    pub fn config_path(&self) -> &PathBuf {
        &self.config_path
    }
}
