use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preferences {
    pub recent_files: Vec<String>,
    pub bookmarked_functions: HashMap<String, Vec<String>>,
    pub window_states: HashMap<String, WindowState>,
    pub analysis: AnalysisPreferences,
    pub display: DisplayPreferences,
    pub shortcuts: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowState {
    pub width: u32,
    pub height: u32,
    pub x: i32,
    pub y: i32,
    pub maximized: bool,
    pub panel_sizes: HashMap<String, f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisPreferences {
    pub auto_analyze: bool,
    pub show_disassembly: bool,
    pub show_cfg: bool,
    pub show_cfg: bool,
    pub analysis_timeout: u32,
    pub disasm_syntax: DisasmSyntax,
    pub symbol_resolution: SymbolResolution,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DisasmSyntax {
    Intel,
    Att,
    Custom(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SymbolResolution {
    pub resolve_external: bool,
    pub use_debug_symbols: bool,
    pub demangle_names: bool,
    pub show_addresses: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplayPreferences {
    pub graph_layout: GraphLayout,
    pub node_display: NodeDisplay,
    pub edge_display: EdgeDisplay,
    pub fonts: FontPreferences,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GraphLayout {
    Hierarchical,
    ForceDirected,
    Circular,
    Grid,
    Custom(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeDisplay {
    pub show_addresses: bool,
    pub show_instruction_count: bool,
    pub show_type_colors: bool,
    pub compact: bool,
    pub max_label_length: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EdgeDisplay {
    pub show_labels: bool,
    pub curved: bool,
    pub arrow_style: ArrowStyle,
    pub thickness: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ArrowStyle {
    None,
    Simple,
    Filled,
    Custom(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FontPreferences {
    pub ui_font: String,
    pub code_font: String,
    pub ui_size: u8,
    pub code_size: u8,
    pub min_size: u8,
    pub max_size: u8,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            recent_files: Vec::new(),
            bookmarked_functions: HashMap::new(),
            window_states: HashMap::new(),
            analysis: AnalysisPreferences::default(),
            display: DisplayPreferences::default(),
            shortcuts: Self::default_shortcuts(),
        }
    }
}

impl Default for AnalysisPreferences {
    fn default() -> Self {
        Self {
            auto_analyze: true,
            show_disassembly: true,
            show_cfg: true,
            analysis_timeout: 30,
            disasm_syntax: DisasmSyntax::Intel,
            symbol_resolution: SymbolResolution::default(),
        }
    }
}

impl Default for SymbolResolution {
    fn default() -> Self {
        Self {
            resolve_external: true,
            use_debug_symbols: true,
            demangle_names: true,
            show_addresses: false,
        }
    }
}

impl Default for DisplayPreferences {
    fn default() -> Self {
        Self {
            graph_layout: GraphLayout::Hierarchical,
            node_display: NodeDisplay::default(),
            edge_display: EdgeDisplay::default(),
            fonts: FontPreferences::default(),
        }
    }
}

impl Default for NodeDisplay {
    fn default() -> Self {
        Self {
            show_addresses: true,
            show_instruction_count: true,
            show_type_colors: true,
            compact: false,
            max_label_length: 50,
        }
    }
}

impl Default for EdgeDisplay {
    fn default() -> Self {
        Self {
            show_labels: false,
            curved: true,
            arrow_style: ArrowStyle::Filled,
            thickness: 1.0,
        }
    }
}

impl Default for FontPreferences {
    fn default() -> Self {
        Self {
            ui_font: "system-ui".to_string(),
            code_font: "Consolas, Monaco, monospace".to_string(),
            ui_size: 12,
            code_size: 11,
            min_size: 8,
            max_size: 24,
        }
    }
}

#[derive(Debug)]
pub struct PreferenceManager {
    preferences: Preferences,
    preferences_path: PathBuf,
}

impl PreferenceManager {
    pub fn new() -> Self {
        let config_dir = Self::config_dir();
        let preferences_path = config_dir.join("preferences.json");
        
        Self {
            preferences: Self::load_or_default(&preferences_path),
            preferences_path,
        }
    }

    fn config_dir() -> PathBuf {
        if let Some(home) = dirs::home_dir() {
            home.join(".config").join("revenge")
        } else {
            PathBuf::from(".revenge")
        }
    }

    fn load_or_default(path: &PathBuf) -> Preferences {
        if path.exists() {
            match std::fs::read_to_string(path) {
                Ok(content) => match serde_json::from_str(&content) {
                    Ok(preferences) => preferences,
                    Err(e) => {
                        eprintln!("Failed to parse preferences file: {}", e);
                        Preferences::default()
                    }
                },
                Err(e) => {
                    eprintln!("Failed to read preferences file: {}", e);
                    Preferences::default()
                }
            }
        } else {
            Preferences::default()
        }
    }

    pub fn save(&self) -> Result<()> {
        if let Some(parent) = self.preferences_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let content = serde_json::to_string_pretty(&self.preferences)?;
        std::fs::write(&self.preferences_path, content)?;
        Ok(())
    }

    pub fn preferences(&self) -> &Preferences {
        &self.preferences
    }

    pub fn preferences_mut(&mut self) -> &mut Preferences {
        &mut self.preferences
    }

    pub fn add_recent_file(&mut self, path: &str) -> Result<()> {
        let recent_files = &mut self.preferences.recent_files;
        
        recent_files.retain(|f| f != path);
        
        recent_files.insert(0, path.to_string());
        
        recent_files.truncate(10);
        
        self.save()
    }

    pub fn remove_recent_file(&mut self, path: &str) -> Result<()> {
        self.preferences.recent_files.retain(|f| f != path);
        self.save()
    }

    pub fn clear_recent_files(&mut self) -> Result<()> {
        self.preferences.recent_files.clear();
        self.save()
    }

    pub fn add_bookmark(&mut self, binary: &str, function: &str) -> Result<()> {
        let bookmarks = self.preferences.bookmarked_functions
            .entry(binary.to_string())
            .or_insert_with(Vec::new);
        
        if !bookmarks.contains(&function.to_string()) {
            bookmarks.push(function.to_string());
        }
        
        self.save()
    }

    pub fn remove_bookmark(&mut self, binary: &str, function: &str) -> Result<()> {
        if let Some(bookmarks) = self.preferences.bookmarked_functions.get_mut(binary) {
            bookmarks.retain(|f| f != function);
        }
        self.save()
    }

    pub fn save_window_state(&mut self, window_id: &str, state: WindowState) -> Result<()> {
        self.preferences.window_states.insert(window_id.to_string(), state);
        self.save()
    }

    pub fn get_window_state(&self, window_id: &str) -> Option<&WindowState> {
        self.preferences.window_states.get(window_id)
    }

    fn default_shortcuts() -> HashMap<String, String> {
        let mut shortcuts = HashMap::new();
        
        shortcuts.insert("file.open".to_string(), "Ctrl+O".to_string());
        shortcuts.insert("file.save".to_string(), "Ctrl+S".to_string());
        shortcuts.insert("file.exit".to_string(), "Ctrl+Q".to_string());
        
        shortcuts.insert("edit.copy".to_string(), "Ctrl+C".to_string());
        shortcuts.insert("edit.paste".to_string(), "Ctrl+V".to_string());
        shortcuts.insert("edit.search".to_string(), "Ctrl+F".to_string());
        
        shortcuts.insert("view.zoom_in".to_string(), "Ctrl+=".to_string());
        shortcuts.insert("view.zoom_out".to_string(), "Ctrl+-".to_string());
        shortcuts.insert("view.reset".to_string(), "Ctrl+0".to_string());
        
        shortcuts.insert("analysis.analyze".to_string(), "Ctrl+A".to_string());
        shortcuts.insert("analysis.cfg".to_string(), "Ctrl+G".to_string());
        
        shortcuts
    }

    pub fn update_shortcut(&mut self, action: &str, keybinding: &str) -> Result<()> {
        self.preferences.shortcuts.insert(action.to_string(), keybinding.to_string());
        self.save()
    }

    pub fn get_shortcut(&self, action: &str) -> Option<&String> {
        self.preferences.shortcuts.get(action)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_preferences_default() {
        let prefs = Preferences::default();
        assert!(prefs.recent_files.is_empty());
        assert!(prefs.bookmarked_functions.is_empty());
    }

    #[test]
    fn test_preference_manager() {
        let manager = PreferenceManager::new();
        let prefs = manager.preferences();
        assert!(prefs.recent_files.is_empty());
    }
}
