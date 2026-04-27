use revenge::crates::out::RevengeApp;

fn main() -> iced::Result {
    iced::run("Revenge", RevengeApp::default(), iced::Settings::default())
}