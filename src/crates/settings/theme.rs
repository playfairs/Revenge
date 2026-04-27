use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub colors: ColorScheme,
    pub fonts: FontConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorScheme {
    pub background: BackgroundColors,
    pub text: TextColors,
    pub ui: UiColors,
    pub graph: GraphColors,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackgroundColors {
    pub primary: String,
    pub secondary: String,
    pub tertiary: String,
    pub panel: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextColors {
    pub primary: String,
    pub secondary: String,
    pub muted: String,
    pub accent: String,
    pub error: String,
    pub warning: String,
    pub success: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiColors {
    pub border: String,
    pub button_bg: String,
    pub button_hover: String,
    pub button_active: String,
    pub input_bg: String,
    pub input_border: String,
    pub selection: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphColors {
    pub node: NodeColors,
    pub edge: EdgeColors,
    pub grid: String,
    pub background: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeColors {
    pub default: String,
    pub selected: String,
    pub hovered: String,
    pub entry: String,
    pub exit: String,
    pub conditional: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EdgeColors {
    pub default: String,
    pub conditional: String,
    pub unconditional: String,
    pub call: String,
    pub return_edge: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FontConfig {
    pub ui_family: String,
    pub code_family: String,
    pub ui_size: u8,
    pub code_size: u8,
    pub small_size: u8,
}

#[derive(Debug)]
pub struct ThemeManager {
    themes: Vec<Theme>,
    current_theme: String,
}

impl ThemeManager {
    pub fn new() -> Self {
        let mut manager = Self {
            themes: Vec::new(),
            current_theme: "dark".to_string(),
        };
        
        manager.add_builtin_themes();
        manager
    }

    fn add_builtin_themes(&mut self) {
        self.themes.push(Theme::dark());
        self.themes.push(Theme::light());
        self.themes.push(Theme::high_contrast());
    }

    pub fn current_theme(&self) -> Option<&Theme> {
        self.themes.iter().find(|t| t.name == self.current_theme)
    }

    pub fn set_current_theme(&mut self, theme_name: &str) -> bool {
        if self.themes.iter().any(|t| t.name == theme_name) {
            self.current_theme = theme_name.to_string();
            true
        } else {
            false
        }
    }

    pub fn themes(&self) -> &[Theme] {
        &self.themes
    }

    pub fn add_theme(&mut self, theme: Theme) {
        self.themes.push(theme);
    }

    pub fn get_theme(&self, name: &str) -> Option<&Theme> {
        self.themes.iter().find(|t| t.name == name)
    }
}

impl Theme {
    pub fn dark() -> Self {
        Self {
            name: "dark".to_string(),
            colors: ColorScheme {
                background: BackgroundColors {
                    primary: "#1e1e1e".to_string(),
                    secondary: "#252526".to_string(),
                    tertiary: "#2d2d2d".to_string(),
                    panel: "#2d2d30".to_string(),
                },
                text: TextColors {
                    primary: "#cccccc".to_string(),
                    secondary: "#969696".to_string(),
                    muted: "#6a6a6a".to_string(),
                    accent: "#007acc".to_string(),
                    error: "#f48771".to_string(),
                    warning: "#cca700".to_string(),
                    success: "#4ec9b0".to_string(),
                },
                ui: UiColors {
                    border: "#3e3e42".to_string(),
                    button_bg: "#0e639c".to_string(),
                    button_hover: "#1177bb".to_string(),
                    button_active: "#094771".to_string(),
                    input_bg: "#3c3c3c".to_string(),
                    input_border: "#3e3e42".to_string(),
                    selection: "#264f78".to_string(),
                },
                graph: GraphColors {
                    node: NodeColors {
                        default: "#4a90e2".to_string(),
                        selected: "#357abd".to_string(),
                        hovered: "#5ba0f2".to_string(),
                        entry: "#4ec9b0".to_string(),
                        exit: "#f48771".to_string(),
                        conditional: "#cca700".to_string(),
                    },
                    edge: EdgeColors {
                        default: "#6a6a6a".to_string(),
                        conditional: "#f48771".to_string(),
                        unconditional: "#4a90e2".to_string(),
                        call: "#4ec9b0".to_string(),
                        ret: "#d16969".to_string(),
                    },
                    grid: "#2d2d30".to_string(),
                    background: "#1e1e1e".to_string(),
                },
            },
            fonts: FontConfig {
                primary: "system-ui".to_string(),
                monospace: "Consolas, Monaco, monospace".to_string(),
                base_size: 12,
                code_size: 11,
                small_size: 10,
            },
        }
    }

    pub fn light() -> Self {
        Self {
            name: "light".to_string(),
            colors: ColorScheme {
                background: BackgroundColors {
                    primary: "#ffffff".to_string(),
                    secondary: "#f3f3f3".to_string(),
                    tertiary: "#e8e8e8".to_string(),
                    panel: "#f8f8f8".to_string(),
                },
                text: TextColors {
                    primary: "#333333".to_string(),
                    secondary: "#666666".to_string(),
                    muted: "#999999".to_string(),
                    accent: "#0066cc".to_string(),
                    error: "#d32f2f".to_string(),
                    warning: "#f57c00".to_string(),
                    success: "#388e3c".to_string(),
                },
                ui: UiColors {
                    border: "#e0e0e0".to_string(),
                    button_bg: "#0078d4".to_string(),
                    button_hover: "#106ebe".to_string(),
                    button_active: "#005a9e".to_string(),
                    input_bg: "#ffffff".to_string(),
                    input_border: "#e0e0e0".to_string(),
                    selection: "#cfe2f3".to_string(),
                },
                graph: GraphColors {
                    node: NodeColors {
                        default: "#2196f3".to_string(),
                        selected: "#1976d2".to_string(),
                        hovered: "#42a5f5".to_string(),
                        entry: "#4caf50".to_string(),
                        exit: "#f44336".to_string(),
                        conditional: "#ff9800".to_string(),
                    },
                    edge: EdgeColors {
                        default: "#757575".to_string(),
                        conditional: "#f44336".to_string(),
                        unconditional: "#2196f3".to_string(),
                        call: "#4caf50".to_string(),
                        ret: "#d32f2f".to_string(),
                    },
                    grid: "#f0f0f0".to_string(),
                    background: "#ffffff".to_string(),
                },
            },
            fonts: FontConfig {
                primary: "system-ui".to_string(),
                monospace: "Consolas, Monaco, monospace".to_string(),
                base_size: 12,
                code_size: 11,
                small_size: 10,
            },
        }
    }

    pub fn high_contrast() -> Self {
        Self {
            name: "high_contrast".to_string(),
            colors: ColorScheme {
                background: BackgroundColors {
                    primary: "#000000".to_string(),
                    secondary: "#1a1a1a".to_string(),
                    tertiary: "#333333".to_string(),
                    panel: "#0d0d0d".to_string(),
                },
                text: TextColors {
                    primary: "#ffffff".to_string(),
                    secondary: "#cccccc".to_string(),
                    muted: "#999999".to_string(),
                    accent: "#ffff00".to_string(),
                    error: "#ff0000".to_string(),
                    warning: "#ffff00".to_string(),
                    success: "#00ff00".to_string(),
                },
                ui: UiColors {
                    border: "#ffffff".to_string(),
                    button_bg: "#333333".to_string(),
                    button_hover: "#555555".to_string(),
                    button_active: "#222222".to_string(),
                    input_bg: "#000000".to_string(),
                    input_border: "#ffffff".to_string(),
                    selection: "#444444".to_string(),
                },
                graph: GraphColors {
                    node: NodeColors {
                        default: "#ffffff".to_string(),
                        selected: "#ffff00".to_string(),
                        hovered: "#cccccc".to_string(),
                        entry: "#00ff00".to_string(),
                        exit: "#ff0000".to_string(),
                        conditional: "#ffff00".to_string(),
                    },
                    edge: EdgeColors {
                        default: "#cccccc".to_string(),
                        conditional: "#ff0000".to_string(),
                        unconditional: "#ffffff".to_string(),
                        call: "#00ff00".to_string(),
                        ret: "#ff0000".to_string(),
                    },
                    grid: "#333333".to_string(),
                    background: "#000000".to_string(),
                },
            },
            fonts: FontConfig {
                primary: "system-ui".to_string(),
                monospace: "Consolas, Monaco, monospace".to_string(),
                base_size: 14,
                code_size: 12,
                small_size: 11,
            },
        }
    }
}
