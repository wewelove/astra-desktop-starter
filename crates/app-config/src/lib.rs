use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub application_name: String,
    pub locale: String,
    pub theme: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            application_name: "Astra Desktop".into(),
            locale: "en-US".into(),
            theme: "system".into(),
        }
    }
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("invalid configuration: {0}")]
    Parse(#[from] toml::de::Error),
}

impl AppConfig {
    pub fn from_toml(input: &str) -> Result<Self, ConfigError> {
        Ok(toml::from_str(input)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_are_stable() {
        let config = AppConfig::default();
        assert_eq!(config.locale, "en-US");
        assert_eq!(config.theme, "system");
    }
}
