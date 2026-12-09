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

/// The string set for one language.
#[derive(Debug, Clone, Copy)]
struct Translations {
    welcome: &'static str,
    help_menu_title: &'static str,
    help_welcome_label: &'static str,
    help_about_label: &'static str,
    about_title: &'static str,
    about_body: &'static str,
}

const ENGLISH: Translations = Translations {
    welcome: "Welcome to Astra Desktop. Use the Help menu to revisit this page or open About.",
    help_menu_title: "Help",
    help_welcome_label: "Welcome",
    help_about_label: "About",
    about_title: "About Astra Desktop",
    about_body: "Astra Desktop {version}\n\
                \n\
                Version: {version}\n\
                Rust: {rust}\n\
                Rune UI revision: {rune}\n\
                Platforms: {platforms}\n\
                License: {license}",
};

const CHINESE: Translations = Translations {
    welcome: "欢迎使用 Astra Desktop。可从“帮助”菜单返回本页或查看“关于”。",
    help_menu_title: "帮助",
    help_welcome_label: "欢迎",
    help_about_label: "关于",
    about_title: "关于 Astra Desktop",
    about_body: "Astra Desktop {version}\n\
                \n\
                版本：{version}\n\
                Rust：{rust}\n\
                Rune UI 修订：{rune}\n\
                支持平台：{platforms}\n\
                许可证：{license}",
};

fn translations_for(locale: &Locale) -> &'static Translations {
    // Match on the language subtag so `zh`, `zh-CN` and `zh-TW` all select
    // Chinese; anything else falls back to English.
    let language = locale.as_str().split('-').next().unwrap_or_default();
    match language {
        "zh" => &CHINESE,
        _ => &ENGLISH,
    }
}

/// Localised UI strings for one locale.
///
/// Look up a locale once and call the accessors for the strings the UI needs;
/// unknown languages fall back to English. Format placeholders in
/// [`about_body`](Messages::about_body) are filled from build metadata.
#[derive(Debug, Clone, Copy)]
pub struct Messages {
    strings: &'static Translations,
}

impl Messages {
    /// Selects the string set for `locale`, falling back to English.
    pub fn for_locale(locale: &Locale) -> Self {
        Self {
            strings: translations_for(locale),
        }
    }

    /// Selects the string set for a locale tag such as `"zh-CN"`.
    ///
    /// Invalid tags fall back to English, so callers never need to parse.
    pub fn for_locale_tag(tag: &str) -> Self {
        match Locale::parse(tag) {
            Ok(locale) => Self::for_locale(&locale),
            Err(_) => Self { strings: &ENGLISH },
        }
    }

    /// Welcome message shown in the workspace.
    pub fn welcome(&self) -> &'static str {
        self.strings.welcome
    }

    /// Title of the Help menu.
    pub fn help_menu_title(&self) -> &'static str {
        self.strings.help_menu_title
    }

    /// Label of the Help > Welcome item.
    pub fn help_welcome_label(&self) -> &'static str {
        self.strings.help_welcome_label
    }

    /// Label of the Help > About item.
    pub fn help_about_label(&self) -> &'static str {
        self.strings.help_about_label
    }

    /// Title of the About dialog.
    pub fn about_title(&self) -> &'static str {
        self.strings.about_title
    }

    /// About dialog body with build details filled in.
    pub fn about_body(
        &self,
        version: &str,
        rust: &str,
        rune: &str,
        platforms: &str,
        license: &str,
    ) -> String {
        self.strings
            .about_body
            .replace("{version}", version)
            .replace("{rust}", rust)
            .replace("{rune}", rune)
            .replace("{platforms}", platforms)
            .replace("{license}", license)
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

    #[test]
    fn english_messages_are_localised() {
        let messages = Messages::for_locale(&Locale::parse("en-US").unwrap());
        assert!(messages.welcome().contains("Welcome to Astra Desktop"));
        assert_eq!(messages.help_menu_title(), "Help");
        assert_eq!(messages.help_welcome_label(), "Welcome");
        assert_eq!(messages.help_about_label(), "About");
        assert_eq!(messages.about_title(), "About Astra Desktop");
    }

    #[test]
    fn chinese_messages_are_localised() {
        let messages = Messages::for_locale(&Locale::parse("zh-CN").unwrap());
        assert!(messages.welcome().contains("欢迎"));
        assert_eq!(messages.help_menu_title(), "帮助");
        assert_eq!(messages.help_welcome_label(), "欢迎");
        assert_eq!(messages.help_about_label(), "关于");
        assert!(messages.about_title().contains("关于"));
    }

    #[test]
    fn unsupported_locale_falls_back_to_english() {
        let messages = Messages::for_locale(&Locale::parse("fr-FR").unwrap());
        assert!(messages.welcome().contains("Welcome to Astra Desktop"));
        assert_eq!(messages.help_menu_title(), "Help");
    }

    #[test]
    fn about_body_reports_passed_build_details() {
        let messages = Messages::for_locale(&Locale::parse("en-US").unwrap());
        let body = messages.about_body(
            "0.1.0",
            "1.99.1",
            "880390d5",
            "Windows, macOS, Linux",
            "MIT",
        );
        assert!(body.contains("0.1.0"));
        assert!(body.contains("1.99.1"));
        assert!(body.contains("880390d5"));
        assert!(body.contains("MIT"));
    }
}
