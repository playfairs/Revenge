use iced::{Application, Command, Element, Theme};
use std::path::PathBuf;

use crate::crates::re::{BinaryLoader, BinaryData};
use super::{views::MainView};

#[derive(Debug, Default)]
pub struct RevengeApp {
    loader: BinaryLoader,
    current_binary: Option<BinaryData>,
    main_view: MainView,
    logs: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Ui(super::views::Message),
    LoadBinary(PathBuf),
    BinaryLoaded(BinaryData),
    Error(String),
    Log(String),
}

impl Application for RevengeApp {
    type Message = Message;
    type Theme = Theme;
    type Executor = iced::executor::Default;
    type Flags = ();

    fn new(_flags: ()) -> (Self, Command<Message>) {
        let app = RevengeApp::default();
        (app, Command::none())
    }

    fn title(&self) -> String {
        "Revenge - Reverse Engineering & Visualization Engine".to_string()
    }

    fn update(&mut self, message: Message) -> Command<Message> {
        match message {
            Message::Ui(ui_msg) => {
                match ui_msg {
                    super::views::Message::OpenFileDialog => {
                        self.add_log("File dialog requested".to_string());
                        Command::none()
                    }
                    super::views::Message::FileSelected(path) => {
                        let path_buf = PathBuf::from(path);
                        Command::perform(async move { path_buf }, Message::LoadBinary)
                    }
                    super::views::Message::FunctionSelected(index) => {
                        self.main_view.update(ui_msg, &mut self.current_binary)
                            .map(Message::Ui)
                    }
                    super::views::Message::SearchQueryChanged(_) => {
                        self.main_view.update(ui_msg, &mut self.current_binary)
                            .map(Message::Ui)
                    }
                    super::views::Message::Graph(ref msg) => {
                        self.main_view.update(ui_msg, &mut self.current_binary)
                            .map(Message::Ui)
                    }
                    super::views::Message::Log(ref msg) => {
                        self.main_view.update(ui_msg, &mut self.current_binary)
                            .map(Message::Ui)
                    }
                }
            }
            Message::LoadBinary(path) => {
                self.add_log(format!("Loading binary: {:?}", path));
                match self.loader.load_binary(&path) {
                    Ok(binary) => {
                        self.add_log(format!("Successfully loaded: {}", path.display()));
                        self.current_binary = Some(binary.clone());
                        self.main_view.on_binary_loaded(&self.current_binary);
                        Command::perform(async { binary }, Message::BinaryLoaded)
                    }
                    Err(e) => {
                        let error = format!("Failed to load binary: {}", e);
                        self.add_log(error.clone());
                        Command::perform(async {}, move |_| Message::Error(error))
                    }
                }
            }
            Message::BinaryLoaded(binary) => {
                self.current_binary = Some(binary);
                Command::none()
            }
            Message::Error(error) => {
                self.add_log(format!("Error: {}", error));
                Command::none()
            }
            Message::Log(message) => {
                self.add_log(message);
                Command::none()
            }
        }
    }

    fn view(&self) -> Element<Message> {
        self.main_view
            .view(&self.current_binary, &self.logs)
            .map(Message::Ui)
    }

    fn theme(&self) -> Theme {
        Theme::Dark
    }
}

impl RevengeApp {
    fn add_log(&mut self, message: String) {
        self.logs.push(message);
        if self.logs.len() > 100 {
            self.logs.remove(0);
        }
    }
}
