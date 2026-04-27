use iced::{
    widget::{
        button, column, container, row, scrollable, text, text_input,
        horizontal_rule, vertical_rule,
    },
    Element, Command, Length, Theme,
};

use crate::crates::re::{BinaryData, SymbolInfo};
use super::widgets::{GraphWidget, LogWidget, GraphMessage, LogMessage};

#[derive(Debug, Clone)]
pub enum Message {
    OpenFileDialog,
    FileSelected(String),
    FunctionSelected(usize),
    SearchQueryChanged(String),
    Graph(GraphMessage),
    Log(LogMessage),
}

#[derive(Debug, Default)]
pub struct MainView {
    selected_function: Option<usize>,
    search_query: String,
    graph_widget: GraphWidget,
    log_widget: LogWidget,
    show_file_dialog: bool,
}

impl MainView {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(
        &mut self,
        message: Message,
        current_binary: &mut Option<BinaryData>,
    ) -> Command<Message> {
        match message {
            Message::OpenFileDialog => {
                self.show_file_dialog = true;
                Command::none()
            }
            Message::FileSelected(path) => {
                self.show_file_dialog = false;
                Command::none()
            }
            Message::FunctionSelected(index) => {
                self.selected_function = Some(index);
                if let Some(binary) = current_binary {
                    if let Some(symbol) = binary.symbols.get(index) {
                        let graph_msg = GraphMessage::LoadFunction(symbol.clone());
                        return self.graph_widget.update(graph_msg).map(Message::Graph);
                    }
                }
                Command::none()
            }
            Message::SearchQueryChanged(query) => {
                self.search_query = query;
                Command::none()
            }
            Message::Graph(msg) => {
                self.graph_widget.update(msg).map(Message::Graph)
            }
            Message::Log(msg) => {
                self.log_widget.update(msg).map(Message::Log)
            }
        }
    }

    pub fn on_binary_loaded(&mut self, binary: &Option<BinaryData>) {
        if let Some(binary) = binary {
            self.selected_function = None;
            self.search_query.clear();
            
            let log_msg = LogMessage::AddEntry(
                format!("Loaded binary: {} ({} symbols)", binary.path, binary.symbols.len())
            );
            let _ = self.log_widget.update(log_msg);
        }
    }

    pub fn view(
        &self,
        current_binary: &Option<BinaryData>,
        logs: &[String],
    ) -> Element<Message> {
        let main_content = row![
            self.left_panel_view(current_binary),
            vertical_rule(1),
            self.main_panel_view(),
        ]
        .spacing(10);

        let full_layout = column![
            self.toolbar_view(current_binary),
            horizontal_rule(1),
            main_content,
            horizontal_rule(1),
            self.bottom_panel_view(logs),
        ]
        .spacing(5);

        container(full_layout)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(10)
            .into()
    }

    fn toolbar_view(&self, current_binary: &Option<BinaryData>) -> Element<Message> {
        let toolbar = row![
            button("Open Binary")
                .on_press(Message::OpenFileDialog),
            text_input("Search functions...", &self.search_query)
                .on_input(Message::SearchQueryChanged)
                .width(Length::FillPortion(200)),
            text(format!(
                "Functions: {}",
                current_binary.as_ref().map_or(0, |b| b.symbols.len())
            ))
            .width(Length::FillPortion(50)),
        ]
        .spacing(10)
        .align_items(iced::Alignment::Center);

        container(toolbar)
            .width(Length::Fill)
            .padding([5, 10])
            .into()
    }

    fn left_panel_view(&self, current_binary: &Option<BinaryData>) -> Element<Message> {
        let panel_content = column![
            container(
                column![
                    text("File Browser")
                        .size(14)
                        .style(iced::theme::Text::Color(iced::Color::from_rgb(0.7, 0.7, 0.7))),
                    horizontal_rule(1),
                    text("Use 'Open Binary' button above")
                        .style(iced::theme::Text::Color(iced::Color::from_rgb(0.5, 0.5, 0.5))),
                ]
            )
            .width(Length::Fill)
            .height(Length::FillPortion(300)),
            horizontal_rule(1),
            container(
                column![
                    text("Functions")
                        .size(14)
                        .style(iced::theme::Text::Color(iced::Color::from_rgb(0.7, 0.7, 0.7))),
                    horizontal_rule(1),
                    self.function_list_view(current_binary),
                ]
            )
            .width(Length::Fill)
            .height(Length::FillPortion(700)),
        ]
        .spacing(10);

        container(panel_content)
            .width(Length::FillPortion(250))
            .height(Length::Fill)
            .into()
    }

    fn function_list_view(&self, current_binary: &Option<BinaryData>) -> Element<Message> {
        if let Some(binary) = current_binary {
            let functions: Vec<_> = binary.symbols
                .iter()
                .enumerate()
                .filter(|(_, symbol)| {
                    symbol.symbol_type == "FUNC" && 
                    (self.search_query.is_empty() || 
                     symbol.name.to_lowercase().contains(&self.search_query.to_lowercase()))
                })
                .collect();

            if functions.is_empty() {
                return container(
                    text("No functions found")
                        .style(iced::theme::Text::Color(iced::Color::from_rgb(0.5, 0.5, 0.5)))
                )
                .width(Length::Fill)
                .height(Length::Fill)
                .center_x()
                .into();
            }

            let list_content: Element<_> = column(
                functions.into_iter().map(|(index, symbol)| {
                    let is_selected = self.selected_function == Some(index);
                    let function_text = format!(
                        "{:x} - {} ({})",
                        symbol.value,
                        symbol.name,
                        symbol.binding
                    );

                    button(text(function_text).size(12))
                        .width(Length::Fill)
                        .on_press(Message::FunctionSelected(index))
                        .style(if is_selected {
                            iced::theme::Button::Primary
                        } else {
                            iced::theme::Button::Secondary
                        })
                        .into()
                })
            )
            .spacing(2)
            .into();

            scrollable(list_content)
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        } else {
            container(
                text("No binary loaded")
                    .style(iced::theme::Text::Color(iced::Color::from_rgb(0.5, 0.5, 0.5)))
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x()
            .into()
        }
    }

    fn main_panel_view(&self) -> Element<Message> {
        container(
            column![
                text("Control Flow Graph")
                    .size(14)
                    .style(iced::theme::Text::Color(iced::Color::from_rgb(0.7, 0.7, 0.7))),
                horizontal_rule(1),
                self.graph_widget
                    .view()
                    .map(Message::Graph),
            ]
        )
        .width(Length::FillPortion(750))
        .height(Length::Fill)
        .into()
    }

    fn bottom_panel_view(&self, logs: &[String]) -> Element<Message> {
        container(
            column![
                text("Console Output")
                    .size(12)
                    .style(iced::theme::Text::Color(iced::Color::from_rgb(0.7, 0.7, 0.7))),
                horizontal_rule(1),
                self.log_widget
                    .view()
                    .map(Message::Log),
            ]
        )
        .width(Length::Fill)
        .height(Length::FillPortion(150))
        .into()
    }
}

