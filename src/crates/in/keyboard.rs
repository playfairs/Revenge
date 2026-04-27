use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct KeyboardHandler {
    bindings: HashMap<KeyBinding, Action>,
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct KeyBinding {
    pub key: String,
    pub modifiers: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum Action {
    OpenFile,
    Save,
    Exit,
    ZoomIn,
    ZoomOut,
    ResetView,
    Search,
    Refresh,
    Custom(String),
}

impl KeyboardHandler {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_binding(&mut self, binding: KeyBinding, action: Action) {
        self.bindings.insert(binding, action);
    }

    pub fn handle_key_press(&self, key: &str, modifiers: &[String]) -> Option<Action> {
        let binding = KeyBinding {
            key: key.to_string(),
            modifiers: modifiers.to_vec(),
        };
        self.bindings.get(&binding).cloned()
    }

    pub fn default_bindings() -> Self {
        let mut handler = Self::new();
        
        handler.add_binding(
            KeyBinding {
                key: "o".to_string(),
                modifiers: vec!["Ctrl".to_string()],
            },
            Action::OpenFile,
        );
        
        handler.add_binding(
            KeyBinding {
                key: "s".to_string(),
                modifiers: vec!["Ctrl".to_string()],
            },
            Action::Save,
        );
        
        handler.add_binding(
            KeyBinding {
                key: "q".to_string(),
                modifiers: vec!["Ctrl".to_string()],
            },
            Action::Exit,
        );
        
        handler.add_binding(
            KeyBinding {
                key: "=".to_string(),
                modifiers: vec!["Ctrl".to_string()],
            },
            Action::ZoomIn,
        );
        
        handler.add_binding(
            KeyBinding {
                key: "-".to_string(),
                modifiers: vec!["Ctrl".to_string()],
            },
            Action::ZoomOut,
        );
        
        handler.add_binding(
            KeyBinding {
                key: "0".to_string(),
                modifiers: vec!["Ctrl".to_string()],
            },
            Action::ResetView,
        );
        
        handler.add_binding(
            KeyBinding {
                key: "f".to_string(),
                modifiers: vec!["Ctrl".to_string()],
            },
            Action::Search,
        );
        
        handler.add_binding(
            KeyBinding {
                key: "r".to_string(),
                modifiers: vec!["Ctrl".to_string()],
            },
            Action::Refresh,
        );
        
        handler
    }
}

impl KeyBinding {
    pub fn new(key: &str) -> Self {
        Self {
            key: key.to_string(),
            modifiers: Vec::new(),
        }
    }

    pub fn with_modifier(mut self, modifier: &str) -> Self {
        self.modifiers.push(modifier.to_string());
        self
    }

    pub fn ctrl(self) -> Self {
        self.with_modifier("Ctrl")
    }

    pub fn alt(self) -> Self {
        self.with_modifier("Alt")
    }

    pub fn shift(self) -> Self {
        self.with_modifier("Shift")
    }
}
