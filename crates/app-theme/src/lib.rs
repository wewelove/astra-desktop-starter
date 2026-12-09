#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl ThemeMode {
    /// Returns the stable lowercase wire/config string (`"system"`, `"light"`, `"dark"`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    /// Resolves whether the UI should render dark, given whether the OS is
    /// currently dark. `Light`/`Dark` ignore the OS; `System` follows it.
    pub fn is_dark(self, system_dark: bool) -> bool {
        match self {
            Self::System => system_dark,
            Self::Light => false,
            Self::Dark => true,
        }
    }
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

    #[test]
    fn theme_mode_round_trips_through_str() {
        for mode in [ThemeMode::System, ThemeMode::Light, ThemeMode::Dark] {
            assert_eq!(ThemeMode::from(mode.as_str()), mode);
        }
    }

    #[test]
    fn theme_mode_resolves_dark() {
        assert!(!ThemeMode::Light.is_dark(true));
        assert!(ThemeMode::Dark.is_dark(false));
        assert!(ThemeMode::System.is_dark(true));
        assert!(!ThemeMode::System.is_dark(false));
    }
}
