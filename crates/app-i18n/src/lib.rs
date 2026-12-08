use std::{fmt, str::FromStr};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Locale(String);

#[derive(Debug, Error)]
#[error("invalid locale identifier: {0}")]
pub struct LocaleError(String);

impl Locale {
    pub fn parse(value: &str) -> Result<Self, LocaleError> {
        value.parse()
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for Locale {
    type Err = LocaleError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let valid = !value.is_empty()
            && value
                .split('-')
                .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric()));
        if valid {
            Ok(Self(value.to_owned()))
        } else {
            Err(LocaleError(value.to_owned()))
        }
    }
}
impl fmt::Display for Locale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_language_region() {
        assert_eq!(Locale::parse("zh-CN").unwrap().as_str(), "zh-CN");
    }
    #[test]
    fn rejects_empty_segments() {
        assert!(Locale::parse("zh--CN").is_err());
    }
}
