use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowKind {
    Main,
    Tool,
    Dialog,
    Auxiliary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemTheme {
    Light,
    Dark,
    Unknown,
}

#[derive(Debug, Clone)]
pub struct WindowSpec {
    pub title: String,
    pub kind: WindowKind,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Error)]
pub enum UiError {
    #[error("UI adapter operation is unsupported: {0}")]
    Unsupported(&'static str),
    #[error("UI adapter failed: {0}")]
    Failed(String),
}

/// Implement this trait in the concrete UI integration crate.
/// Keep framework-specific view/state types out of this contract.
pub trait UiAdapter: Send + Sync {
    fn create_window(&mut self, spec: WindowSpec) -> Result<(), UiError>;
    fn set_window_title(&mut self, title: &str) -> Result<(), UiError>;
    fn system_theme(&self) -> Result<SystemTheme, UiError>;
}

pub trait MenuAdapter: Send + Sync {
    fn set_application_menu(&mut self, menu: MenuModel) -> Result<(), UiError>;
}

#[derive(Debug, Clone)]
pub struct MenuModel {
    pub items: Vec<MenuItem>,
}

#[derive(Debug, Clone)]
pub struct MenuItem {
    pub id: String,
    pub label: String,
    pub enabled: bool,
}
