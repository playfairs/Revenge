use iced::{
    widget::{
        button, canvas, column, container, row, scrollable, text,
        horizontal_rule, vertical_rule,
    },
    Element, Command, Length, Theme, Color,
};
use std::collections::VecDeque;

use crate::crates::re::{SymbolInfo, ControlFlowGraph, Instruction, InstructionType};

#[derive(Debug, Clone)]
pub enum GraphMessage {
    LoadFunction(SymbolInfo),
    ZoomIn,
    ZoomOut,
    ResetView,
    NodeClicked(usize),
}

#[derive(Debug, Clone)]
pub enum LogMessage {
    AddEntry(String),
    Clear,
    ScrollToTop,
    ScrollToBottom,
}

#[derive(Debug, Default)]
pub struct GraphWidget {
    cfg: Option<ControlFlowGraph>,
    zoom: f32,
    pan_offset: (f32, f32),
    selected_node: Option<usize>,
    canvas_state: Option<canvas::Cache>,
}

impl GraphWidget {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(&mut self, message: GraphMessage) -> Command<GraphMessage> {
        match message {
            GraphMessage::LoadFunction(symbol) => {

                let instructions = self.create_placeholder_instructions(symbol.value);
                match ControlFlowGraph::from_instructions(instructions, Some(symbol.value)) {
                    Ok(cfg) => {
                        self.cfg = Some(cfg);
                        self.selected_node = None;
                        self.canvas_state = Some(canvas::Cache::default());
                    }
                    Err(e) => {
                        eprintln!("Failed to create CFG: {}", e);
                    }
                }
                Command::none()
            }
            GraphMessage::ZoomIn => {
                self.zoom = (self.zoom * 1.2).min(5.0);
                if let Some(cache) = &mut self.canvas_state {
                    cache.clear();
                }
                Command::none()
            }
            GraphMessage::ZoomOut => {
                self.zoom = (self.zoom / 1.2).max(0.1);
                if let Some(cache) = &mut self.canvas_state {
                    cache.clear();
                }
                Command::none()
            }
            GraphMessage::ResetView => {
                self.zoom = 1.0;
                self.pan_offset = (0.0, 0.0);
                self.selected_node = None;
                if let Some(cache) = &mut self.canvas_state {
                    cache.clear();
                }
                Command::none()
            }
            GraphMessage::NodeClicked(node_id) => {
                self.selected_node = Some(node_id);
                Command::none()
            }
        }
    }

    pub fn view(&self) -> Element<GraphMessage> {
        let controls = row![
            button("Zoom In")
                .on_press(GraphMessage::ZoomIn),
            button("Zoom Out")
                .on_press(GraphMessage::ZoomOut),
            button("Reset View")
                .on_press(GraphMessage::ResetView),
        ]
        .spacing(5);

        let graph_area: Element<Message> = if let Some(cfg) = &self.cfg {
            let canvas = canvas(&GraphCanvas {
                cfg: cfg.clone(),
                zoom: self.zoom,
                pan_offset: self.pan_offset,
                selected_node: self.selected_node,
            })
            .width(Length::Fill)
            .height(Length::Fill);
            
            container(canvas)
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        } else {
            container(
                text("No function selected")
                    .style(iced::theme::Text::Color(Color::from_rgb(0.5, 0.5, 0.5)))
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x()
            .into()
        };

        let info_panel = if let Some(cfg) = &self.cfg {
            let metrics = cfg.calculate_metrics();
            column![
                text(format!("Blocks: {}", metrics.node_count)),
                text(format!("Edges: {}", metrics.edge_count)),
                text(format!("Cyclomatic Complexity: {}", metrics.cyclomatic_complexity)),
                text(format!("Zoom: {:.1}x", self.zoom)),
            ]
            .spacing(2)
            .into()
        } else {
            text("Select a function to view its control flow graph")
                .into()
        };

        column![
            controls.map(|msg| msg),
            horizontal_rule(1),
            row![
                info_panel,
                vertical_rule(1),
                graph_area,
            ]
            .spacing(10),
        ]
        .spacing(5)
        .width(Length::FillPortion(200))
        .padding(10)
        .into()
    }

    fn create_placeholder_instructions(&self, start_addr: u64) -> Vec<Instruction> {
        let mut instructions = Vec::new();
        let mut addr = start_addr;
        
        for i in 0..20 {
            let instr_type = match i {
                0 => InstructionType::Regular,
                1..=5 => InstructionType::Regular,
                6 => InstructionType::ConditionalJump,
                7..=10 => InstructionType::Regular,
                11 => InstructionType::Jump,
                12..=15 => InstructionType::Regular,
                16..=18 => InstructionType::Regular,
                19 => InstructionType::Return,
                _ => InstructionType::Regular,
            };
            
            let target = match instr_type {
                InstructionType::ConditionalJump => Some(start_addr + 0x20),
                InstructionType::Jump => Some(start_addr + 0x30),
                _ => None,
            };
            
            let instruction = Instruction {
                address: addr,
                bytes: vec![i as u8],
                mnemonic: format!("instr_{}", i),
                operands: if target.is_some() {
                    format!("0x{:x}", target.unwrap())
                } else {
                    String::new()
                },
                text: format!("instr_{} {}", i, if target.is_some() { format!("0x{:x}", target.unwrap()) } else { String::new() }),
                instruction_type: instr_type,
                target,
                size: 1,
            };
            
            instructions.push(instruction);
            addr += 1;
        }
        
        instructions
    }
}

struct GraphCanvas {
    cfg: ControlFlowGraph,
    zoom: f32,
    pan_offset: (f32, f32),
    selected_node: Option<usize>,
}

impl canvas::Program<Message> for GraphCanvas {
    type State = ();
    
    fn update(
        &self,
        _state: &mut Self::State,
        _event: canvas::Event,
        _bounds: iced::Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> (canvas::event::Status, Option<Message>) {
        (canvas::event::Status::Ignored, None)
    }

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &Theme,
        bounds: iced::Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        
        let center = bounds.center();
        let node_radius = 20.0 * self.zoom;
        
        for (i, _node) in self.cfg.graph().node_indices().enumerate() {
            let x = center.x + (i as f32 - 5.0) * 60.0 * self.zoom + self.pan_offset.0;
            let y = center.y + (i as f32 % 3.0 - 1.0) * 40.0 * self.zoom + self.pan_offset.1;
            
            let color = if self.selected_node == Some(i) {
                Color::from_rgb(0.2, 0.6, 1.0)
            } else {
                Color::from_rgb(0.3, 0.3, 0.3)
            };
            
            frame.fill_rectangle(
                iced::Point::new(x - node_radius, y - node_radius),
                iced::Size::new(node_radius * 2.0, node_radius * 2.0),
                color,
            );
            
            frame.fill_text(
                canvas::Text {
                    content: format!("F{}", i),
                    position: iced::Point::new(x, y),
                    color: Color::WHITE,
                    size: 12.0.into(),
                    line_height: Default::default(),
                    font: iced::Font::default(),
                    horizontal_alignment: iced::alignment::Horizontal::Center,
                    vertical_alignment: iced::alignment::Vertical::Center,
                    shaping: Default::default(),
                },
            );
        }
        
        if self.cfg.graph().node_count() > 1 {
            for i in 0..self.cfg.graph().node_count() - 1 {
                let x1 = center.x + (i as f32 - 5.0) * 60.0 * self.zoom + self.pan_offset.0;
                let y1 = center.y + (i as f32 % 3.0 - 1.0) * 40.0 * self.zoom + self.pan_offset.1;
                let x2 = center.x + ((i + 1) as f32 - 5.0) * 60.0 * self.zoom + self.pan_offset.0;
                let y2 = center.y + (((i + 1) as f32) % 3.0 - 1.0) * 40.0 * self.zoom + self.pan_offset.1;
                
                frame.fill_rectangle(
                    iced::Point::new(x1, y1),
                    iced::Size::new(x2 - x1, y2 - y1),
                    Color::from_rgb(0.6, 0.6, 0.6),
                );
            }
        }
        
        vec![frame.into_geometry()]
    }
}

#[derive(Debug, Default, Clone)]
pub struct LogWidget {
    entries: VecDeque<String>,
    max_entries: usize,
}

impl LogWidget {
    pub fn new() -> Self {
        Self {
            entries: VecDeque::new(),
            max_entries: 1000,
        }
    }

    pub fn update(&mut self, message: LogMessage) -> Command<LogMessage> {
        match message {
            LogMessage::AddEntry(entry) => {
                self.entries.push_back(entry);
                while self.entries.len() > self.max_entries {
                    self.entries.pop_front();
                }
                Command::none()
            }
            LogMessage::Clear => {
                self.entries.clear();
                Command::none()
            }
            LogMessage::ScrollToTop => {
                Command::none()
            }
            LogMessage::ScrollToBottom => {
                Command::none()
            }
        }
    }

    pub fn view(&self) -> Element<LogMessage> {
        let controls = row![
            button("Clear")
                .on_press(LogMessage::Clear),
            button("Scroll to Top")
                .on_press(LogMessage::ScrollToTop),
            button("Scroll to Bottom")
                .on_press(LogMessage::ScrollToBottom),
        ]
        .spacing(5);

        let log_content: Element<LogMessage> = if self.entries.is_empty() {
            text("No log entries")
                .style(iced::theme::Text::Color(Color::from_rgb(0.5, 0.5, 0.5)))
                .into()
        } else {
            column(
                self.entries.iter().rev().take(100).map(|entry| {
                    text(entry)
                        .size(11)
                        .style(iced::theme::Text::Color(Color::from_rgb(0.8, 0.8, 0.8)))
                        .into()
                })
            ).into()
        };

        column![
            controls,
            horizontal_rule(1),
            scrollable(log_content)
                .width(Length::Fill)
                .height(Length::Fill),
        ]
        .spacing(5)
        .into()
    }
}

impl From<GraphMessage> for Message {
    fn from(msg: GraphMessage) -> Self {
        Message::Graph(msg)
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Graph(GraphMessage),
}
