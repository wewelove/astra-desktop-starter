#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl From<&str> for ThemeMode {
    fn from(value: &str) -> Self {
        match value.to_ascii_lowercase().as_str() {
            "light" => Self::Light,
            "dark" => Self::Dark,
            _ => Self::System,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorToken {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub alpha: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spacing(pub u8);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_theme_falls_back_to_system() {
        assert_eq!(ThemeMode::from("unexpected"), ThemeMode::System);
    }
}
