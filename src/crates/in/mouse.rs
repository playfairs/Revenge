use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct MouseHandler {
    state: MouseState,
    handlers: HashMap<MouseEvent, MouseAction>,
}

#[derive(Debug, Default, Clone)]
pub struct MouseState {
    pub position: (f32, f32),
    pub buttons: HashMap<String, bool>,
    pub scroll: (f32, f32),
    pub drag_start: Option<(f32, f32)>,
    pub is_dragging: bool,
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub enum MouseEvent {
    Press { button: String },
    Release { button: String },
    Move,
    Scroll { direction: String },
    Drag { button: String },
    Click { button: String },
    DoubleClick { button: String },
}

#[derive(Debug, Clone)]
pub enum MouseAction {
    Pan,
    Zoom,
    SelectNode,
    SelectMultiple,
    StartConnection,
    EndConnection,
    ContextMenu,
    Custom(String),
}

impl MouseHandler {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_handler(&mut self, event: MouseEvent, action: MouseAction) {
        self.handlers.insert(event, action);
    }

    pub fn handle_press(&mut self, button: &str, x: f32, y: f32) -> Option<MouseAction> {
        self.state.position = (x, y);
        self.state.buttons.insert(button.to_string(), true);
        self.state.drag_start = Some((x, y));
        self.state.is_dragging = true;

        let event = MouseEvent::Press { button: button.to_string() };
        self.handlers.get(&event).cloned()
    }

    pub fn handle_release(&mut self, button: &str, x: f32, y: f32) -> Option<MouseAction> {
        self.state.position = (x, y);
        self.state.buttons.insert(button.to_string(), false);
        self.state.is_dragging = false;
        self.state.drag_start = None;

        let event = MouseEvent::Release { button: button.to_string() };
        self.handlers.get(&event).cloned()
    }

    pub fn handle_move(&mut self, x: f32, y: f32) -> Option<MouseAction> {
        self.state.position = (x, y);

        if self.state.is_dragging {
            for (button, &pressed) in &self.state.buttons {
                if pressed {
                    let event = MouseEvent::Drag { button: button.clone() };
                    if let Some(action) = self.handlers.get(&event) {
                        return Some(action.clone());
                    }
                }
            }
        }

        let event = MouseEvent::Move;
        self.handlers.get(&event).cloned()
    }

    pub fn handle_scroll(&mut self, dx: f32, dy: f32) -> Option<MouseAction> {
        self.state.scroll = (dx, dy);

        let direction = if dy > 0.0 { "up".to_string() } else { "down".to_string() };
        let event = MouseEvent::Scroll { direction };
        self.handlers.get(&event).cloned()
    }

    pub fn state(&self) -> &MouseState {
        &self.state
    }

    pub fn drag_delta(&self) -> Option<(f32, f32)> {
        if let (Some((start_x, start_y)), true) = (self.state.drag_start, self.state.is_dragging) {
            let (current_x, current_y) = self.state.position;
            Some((current_x - start_x, current_y - start_y))
        } else {
            None
        }
    }

    pub fn default_handlers() -> Self {
        let mut handler = Self::new();

        handler.add_handler(
            MouseEvent::Click { button: "left".to_string() },
            MouseAction::SelectNode,
        );

        handler.add_handler(
            MouseEvent::Click { button: "right".to_string() },
            MouseAction::ContextMenu,
        );

        handler.add_handler(
            MouseEvent::Drag { button: "middle".to_string() },
            MouseAction::Pan,
        );

        handler.add_handler(
            MouseEvent::Drag { button: "left".to_string() },
            MouseAction::SelectMultiple,
        );

        handler.add_handler(
            MouseEvent::Scroll { direction: "up".to_string() },
            MouseAction::Zoom,
        );
        handler.add_handler(
            MouseEvent::Scroll { direction: "down".to_string() },
            MouseAction::Zoom,
        );

        handler
    }
}

impl MouseState {
    pub fn is_button_pressed(&self, button: &str) -> bool {
        self.buttons.get(button).copied().unwrap_or(false)
    }

    pub fn position(&self) -> (f32, f32) {
        self.position
    }
}
