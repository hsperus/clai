pub mod home;
pub mod chat;
pub mod models;
pub mod history;
pub mod settings;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Home,
    Chat,
    Models,
    History,
    Settings,
}
