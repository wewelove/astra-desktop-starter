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
    section_welcome: &'static str,
    section_workspace: &'static str,
    section_settings: &'static str,
    status_ready: &'static str,
    toolbar_label: &'static str,
    sidebar_label: &'static str,
    navigator_label: &'static str,
    navigator_title: &'static str,
    workspace_content_label: &'static str,
    status_bar_label: &'static str,
    about_body: &'static str,
    application_menu_title: &'static str,
    no_application_actions: &'static str,
    lang_refresh_label: &'static str,
    theme_system: &'static str,
    theme_light: &'static str,
    theme_dark: &'static str,
}

const ENGLISH: Translations = Translations {
    welcome: "Welcome to Astra Desktop. Use the Help menu to revisit this page or open About.",
    help_menu_title: "Help",
    help_welcome_label: "Welcome",
    help_about_label: "About",
    about_title: "About Astra Desktop",
    section_welcome: "Welcome",
    section_workspace: "Workspace",
    section_settings: "Settings",
    status_ready: "Ready",
    toolbar_label: "Application toolbar",
    sidebar_label: "Navigation sidebar",
    navigator_label: "Workspace navigator",
    navigator_title: "Navigator",
    workspace_content_label: "Workspace content",
    status_bar_label: "Status bar",
    about_body: "Astra Desktop {version}\n\
                \n\
                Version: {version}\n\
                Rust: {rust}\n\
                Rune UI revision: {rune}\n\
                Platforms: {platforms}\n\
                License: {license}",
    application_menu_title: "Application",
    no_application_actions: "No application actions",
    lang_refresh_label: "Refresh language from system",
    theme_system: "System",
    theme_light: "Light",
    theme_dark: "Dark",
};

const CHINESE: Translations = Translations {
    welcome: "欢迎使用 Astra Desktop。可从“帮助”菜单返回本页或查看“关于”。",
    help_menu_title: "帮助",
    help_welcome_label: "欢迎",
    help_about_label: "关于",
    about_title: "关于 Astra Desktop",
    section_welcome: "欢迎",
    section_workspace: "工作区",
    section_settings: "设置",
    status_ready: "就绪",
    toolbar_label: "应用工具栏",
    sidebar_label: "导航侧边栏",
    navigator_label: "工作区导航器",
    navigator_title: "导航器",
    workspace_content_label: "工作区内容",
    status_bar_label: "状态栏",
    about_body: "Astra Desktop {version}\n\
                \n\
                版本：{version}\n\
                Rust：{rust}\n\
                Rune UI 修订：{rune}\n\
                支持平台：{platforms}\n\
                许可证：{license}",
    application_menu_title: "应用",
    no_application_actions: "暂无应用操作",
    lang_refresh_label: "从系统刷新语言",
    theme_system: "跟随系统",
    theme_light: "浅色",
    theme_dark: "深色",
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

    /// Title of the Application menu (dynamic `MenuModel` items).
    pub fn application_menu_title(&self) -> &'static str {
        self.strings.application_menu_title
    }

    /// Placeholder label shown when the Application menu has no items.
    pub fn no_application_actions(&self) -> &'static str {
        self.strings.no_application_actions
    }

    /// Label of the Help > "Refresh language from system" item.
    pub fn lang_refresh_label(&self) -> &'static str {
        self.strings.lang_refresh_label
    }

    /// Label of a theme choice (`"System"`, `"Light"`, `"Dark"`).
    ///
    /// Unknown keys are returned unchanged.
    pub fn theme_label<'a>(&self, key: &'a str) -> &'a str {
        match key {
            "System" => self.strings.theme_system,
            "Light" => self.strings.theme_light,
            "Dark" => self.strings.theme_dark,
            other => other,
        }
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

    /// Display label for a sidebar section key such as `"Welcome"`.
    ///
    /// Unknown keys are returned unchanged so callers can add sections without
    /// a catalog entry.
    pub fn section_label<'a>(&self, key: &'a str) -> &'a str {
        match key {
            "Welcome" => self.strings.section_welcome,
            "Workspace" => self.strings.section_workspace,
            "Settings" => self.strings.section_settings,
            other => other,
        }
    }

    /// Default status-bar text.
    pub fn status_ready(&self) -> &'static str {
        self.strings.status_ready
    }

    /// Accessibility label of the toolbar.
    pub fn toolbar_label(&self) -> &'static str {
        self.strings.toolbar_label
    }

    /// Accessibility label of the navigation sidebar.
    pub fn sidebar_label(&self) -> &'static str {
        self.strings.sidebar_label
    }

    /// Accessibility label of the workspace navigator.
    pub fn navigator_label(&self) -> &'static str {
        self.strings.navigator_label
    }

    /// Heading of the workspace navigator.
    pub fn navigator_title(&self) -> &'static str {
        self.strings.navigator_title
    }

    /// Accessibility label of the workspace content pane.
    pub fn workspace_content_label(&self) -> &'static str {
        self.strings.workspace_content_label
    }

    /// Accessibility label of the status bar.
    pub fn status_bar_label(&self) -> &'static str {
        self.strings.status_bar_label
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

/// Picks the best locale from the OS's preferred language list.
///
/// Languages are assumed to be ordered most-preferred first. The first entry
/// whose language has a catalog is chosen (e.g. `zh-TW` selects the Chinese
/// catalog, returning `zh-CN`). If none match, returns English (`en-US`), so the
/// result is always a supported locale.
pub fn best_supported_locale(system_languages: &[String]) -> Locale {
    for tag in system_languages {
        let language = tag.split('-').next().unwrap_or_default();
        match language {
            "zh" => return Locale::parse("zh-CN").unwrap_or_else(|_| english_locale()),
            "en" => return Locale::parse("en-US").unwrap_or_else(|_| english_locale()),
            _ => {}
        }
    }
    english_locale()
}

fn english_locale() -> Locale {
    // These tags are constants known valid at compile time; the match keeps the
    // infallible signature without an `unwrap()`.
    match Locale::parse("en-US") {
        Ok(locale) => locale,
        Err(_) => Locale("en-US".to_owned()),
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

    #[test]
    fn shell_strings_are_localised_english() {
        let m = Messages::for_locale(&Locale::parse("en-US").unwrap());
        assert_eq!(m.section_label("Welcome"), "Welcome");
        assert_eq!(m.section_label("Workspace"), "Workspace");
        assert_eq!(m.section_label("Settings"), "Settings");
        assert_eq!(m.status_ready(), "Ready");
        assert_eq!(m.toolbar_label(), "Application toolbar");
        assert_eq!(m.sidebar_label(), "Navigation sidebar");
        assert_eq!(m.navigator_label(), "Workspace navigator");
        assert_eq!(m.navigator_title(), "Navigator");
        assert_eq!(m.workspace_content_label(), "Workspace content");
        assert_eq!(m.status_bar_label(), "Status bar");
    }

    #[test]
    fn shell_strings_are_localised_chinese() {
        let m = Messages::for_locale(&Locale::parse("zh-CN").unwrap());
        assert_eq!(m.section_label("Welcome"), "欢迎");
        assert_eq!(m.section_label("Workspace"), "工作区");
        assert_eq!(m.section_label("Settings"), "设置");
        assert_eq!(m.status_ready(), "就绪");
        assert_eq!(m.status_bar_label(), "状态栏");
    }

    #[test]
    fn unknown_section_falls_back_to_key() {
        let m = Messages::for_locale(&Locale::parse("en-US").unwrap());
        assert_eq!(m.section_label("Unknown"), "Unknown");
    }

    #[test]
    fn best_supported_locale_picks_first_supported() {
        let langs = vec!["fr-FR".to_owned(), "zh-CN".to_owned(), "en-GB".to_owned()];
        assert_eq!(best_supported_locale(&langs).as_str(), "zh-CN");
    }

    #[test]
    fn best_supported_locale_maps_language_variants() {
        // zh-TW is not a catalog entry, but the zh language is supported.
        let langs = vec!["zh-TW".to_owned()];
        assert_eq!(best_supported_locale(&langs).as_str(), "zh-CN");
    }

    #[test]
    fn best_supported_locale_defaults_to_english() {
        let langs = vec!["fr-FR".to_owned(), "de-DE".to_owned()];
        assert_eq!(best_supported_locale(&langs).as_str(), "en-US");
        assert_eq!(best_supported_locale(&[]).as_str(), "en-US");
    }
}
