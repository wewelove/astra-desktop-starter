//! The desktop shell's view tree: toolbar, sidebar, split workspace and status bar.
//!
//! All surfaces are ordinary Rune elements so they can be built and inspected
//! headlessly. No OS handles or framework types leave this module.

use std::sync::Arc;

use app_i18n::Messages;
use app_theme::ThemeMode;
use rune::tok::{self, type_};
use rune::{Cx, El, col, el, row, text};

/// Default locale used when none is configured.
pub const DEFAULT_LOCALE: &str = "en-US";

/// Callback that applies a theme mode to the native window chrome at runtime.
///
/// Kept for callers that only hold the adapter/app handle (for example when the
/// theme comes from configuration rather than a menu action); the in-window
/// menubar actions push the scheme through their `Tx` instead.
pub type ThemeApplier = Arc<dyn Fn(ThemeMode) + Send + Sync>;

/// State owned by the shell view.
///
/// The in-window rune-kit menubar is rebuilt from `menu_model` and the localised
/// strings every frame, so a language change relabels it without extra wiring.
pub struct ShellState {
    pub title: String,
    pub active_section: String,
    pub status: String,
    /// BCP-47 locale tag controlling the shell's localised strings.
    pub locale: String,
    /// Whether the user explicitly picked a language; if set, the shell stops
    /// following OS language changes.
    pub locale_locked: bool,
    /// Message rendered by the workspace when `active_section` is `"Welcome"`.
    pub welcome_message: String,
    /// Dynamic Application-menu items rendered by the in-window menubar.
    pub menu_model: app_ui_api::MenuModel,
    /// Current theme mode (`system`, `light`, `dark`).
    pub theme: ThemeMode,
    /// Applies a theme to the native window chrome; `None` in plain/headless state.
    pub theme_applier: Option<ThemeApplier>,
    /// Key of the rune-kit menubar menu that is open, if any.
    pub open_menu: Option<String>,
}

impl std::fmt::Debug for ShellState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ShellState")
            .field("title", &self.title)
            .field("active_section", &self.active_section)
            .field("status", &self.status)
            .field("locale", &self.locale)
            .field("locale_locked", &self.locale_locked)
            .field("welcome_message", &self.welcome_message)
            .field("menu_items", &self.menu_model.items.len())
            .field("theme", &self.theme)
            .field("theme_applier", &self.theme_applier.is_some())
            .field("open_menu", &self.open_menu)
            .finish()
    }
}

impl Clone for ShellState {
    fn clone(&self) -> Self {
        Self {
            title: self.title.clone(),
            active_section: self.active_section.clone(),
            status: self.status.clone(),
            locale: self.locale.clone(),
            locale_locked: self.locale_locked,
            welcome_message: self.welcome_message.clone(),
            menu_model: self.menu_model.clone(),
            theme: self.theme,
            theme_applier: self.theme_applier.clone(),
            open_menu: self.open_menu.clone(),
        }
    }
}

impl PartialEq for ShellState {
    fn eq(&self, other: &Self) -> bool {
        self.title == other.title
            && self.active_section == other.active_section
            && self.status == other.status
            && self.locale == other.locale
            && self.locale_locked == other.locale_locked
            && self.welcome_message == other.welcome_message
            && self.theme == other.theme
            && self.open_menu == other.open_menu
    }
}

impl Eq for ShellState {}

impl Default for ShellState {
    fn default() -> Self {
        let locale = DEFAULT_LOCALE.to_owned();
        let welcome_message = messages_for(&locale).welcome().to_owned();
        let status = messages_for(&locale).status_ready().to_owned();
        Self {
            title: String::new(),
            active_section: "Welcome".to_owned(),
            status,
            locale,
            locale_locked: false,
            welcome_message,
            menu_model: app_ui_api::MenuModel { items: Vec::new() },
            theme: ThemeMode::System,
            theme_applier: None,
            open_menu: None,
        }
    }
}

/// Returns the [`Messages`] for a locale tag, falling back to English on an
/// invalid tag.
pub fn messages_for(locale: &str) -> Messages {
    Messages::for_locale_tag(locale)
}

impl ShellState {
    /// Switches the workspace to the Welcome section and refreshes its message
    /// for the current locale.
    ///
    /// This is the logic behind the Help > Welcome menu item, separated from
    /// the menu wiring so it is testable without a display server.
    pub fn show_welcome(&mut self) {
        self.active_section = "Welcome".to_owned();
        self.welcome_message = messages_for(&self.locale).welcome().to_owned();
    }

    /// Changes the shell locale and re-localises the welcome and status text.
    ///
    /// `active_section` stays a stable key; only its display label changes.
    /// This does not lock the locale: OS changes may still override it.
    pub fn set_locale(&mut self, locale: &str) {
        self.locale = locale.to_owned();
        self.relocalise();
    }

    fn relocalise(&mut self) {
        let messages = messages_for(&self.locale);
        self.welcome_message = messages.welcome().to_owned();
        self.status = messages.status_ready().to_owned();
    }

    /// Applies a locale the user picked and locks it so OS language changes no
    /// longer override it. The in-window menubar is relabelled on the next frame.
    pub fn apply_user_locale(&mut self, locale: &str) {
        self.locale_locked = true;
        self.set_locale(locale);
    }

    /// Follows an OS language change when the user has not locked the locale.
    ///
    /// Returns `true` when the locale changed, so the caller can redraw.
    pub fn sync_system_locale(&mut self, detected: &str) -> bool {
        if self.locale_locked || self.locale == detected {
            return false;
        }
        self.set_locale(detected);
        true
    }

    /// Sets the theme mode and applies it to the native chrome.
    pub fn apply_theme(&mut self, theme: ThemeMode) {
        self.theme = theme;
        if let Some(apply) = &self.theme_applier {
            apply(theme);
        }
    }

    /// Sets the theme mode only; the caller pushes the color scheme through its
    /// `Tx` (used by the in-window menubar actions).
    pub fn apply_theme_silently(&mut self, theme: ThemeMode) {
        self.theme = theme;
    }
}

const SECTIONS: &[&str] = &["Welcome", "Workspace", "Settings"];

/// Technical information shown by the About dialog, similar to VS Code's About.
///
/// Reports the crate version, pinned Rust toolchain and pinned Rune UI revision
/// so support can identify the exact build. `locale` selects the localised
/// text (falling back to English).
pub fn about_text(locale: &str) -> String {
    messages_for(locale).about_body(
        env!("CARGO_PKG_VERSION"),
        "1.99.1",
        "880390d5",
        "Windows, macOS, Linux",
        "MIT",
    )
}

/// Builds the shell element tree.
///
/// Every surface has a stable key and an accessibility role so headless tree
/// tests can find it: `"toolbar"`, `"sidebar"`, `"workspace"` (with
/// `"workspace-navigator"` and `"workspace-content"` panes), and `"status-bar"`.
pub fn view(state: &ShellState, cx: &mut Cx<ShellState>) -> El {
    // Resolve the theme: explicit light/dark win, otherwise follow the OS.
    let dark = state.theme.is_dark(cx.system_dark());
    let t = tok::theme(dark);
    // Follow the OS language when the user has not locked one. Rune re-runs the
    // view when the OS language list changes, so this re-detects automatically.
    let locale = if state.locale_locked {
        state.locale.clone()
    } else {
        let detected = app_i18n::best_supported_locale(cx.system_languages());
        detected.as_str().to_owned()
    };
    let messages = messages_for(&locale);

    let toolbar = row()
        .key("toolbar")
        .role("toolbar")
        .label(messages.toolbar_label())
        .h(40.0)
        .px(12.0)
        .gap(12.0)
        .fill(t.card)
        .child(text(state.title.as_str()).font(type_::TITLE).color(t.text));

    // In-window rune-kit menubar replaces the native window menu bar.
    let mut menu_layer = Vec::new();
    let menubar =
        crate::menu::build_menubar(state, dark, &state.menu_model, &locale, &mut menu_layer);
    let menubar_row = row()
        .key("menubar-bar")
        .h(32.0)
        .px(8.0)
        .center_y()
        .fill(t.card)
        .child(menubar);

    let sidebar = col()
        .key("sidebar")
        .role("navigation")
        .label(messages.sidebar_label())
        .w(180.0)
        .py(8.0)
        .gap(4.0)
        .fill(t.card)
        .children(SECTIONS.iter().map(|section| {
            let selected = *section == state.active_section;
            let label = messages.section_label(section);
            el().key(format!("nav-{}", section.to_ascii_lowercase()))
                .role("button")
                .label(label)
                .checked(selected)
                .h(28.0)
                .px(10.0)
                .fill(if selected { t.indicator } else { t.card })
                .on_press(move |s: &mut ShellState| s.active_section = (*section).to_owned())
                .child(text(label).color(t.text))
        }));

    let navigator = col()
        .key("workspace-navigator")
        .role("list")
        .label(messages.navigator_label())
        .w(220.0)
        .fill(t.bg)
        .child(text(messages.navigator_title()).color(t.text));

    let heading = text(messages.section_label(state.active_section.as_str()))
        .font(type_::TITLE)
        .color(t.text);
    let mut content = col()
        .key("workspace-content")
        .role("main")
        .label(messages.workspace_content_label())
        .grow(1.0)
        .min_h(0.0)
        .gap(8.0)
        .fill(t.bg)
        .child(heading);
    if state.active_section == "Welcome" {
        // Derive from the locale so an OS language change updates the text on
        // Rune's re-run even before the state locale is synced.
        content = content.child(
            text(messages.welcome())
                .key("workspace-welcome")
                .color(t.text),
        );
    }

    let workspace = row()
        .key("workspace")
        .h_full()
        .grow(1.0)
        .min_h(0.0)
        .child(navigator)
        .child(content);

    let body = row()
        .key("body")
        .grow(1.0)
        .min_h(0.0)
        .child(sidebar)
        .child(workspace);

    let status_bar = row()
        .key("status-bar")
        .role("status")
        .label(messages.status_bar_label())
        .h(24.0)
        .px(12.0)
        .fill(t.card)
        .child(text(messages.status_ready()).color(t.text));

    let shell = col()
        .key("shell")
        .w_full()
        .h_full()
        .fill(t.bg)
        .child(toolbar)
        .child(menubar_row)
        .child(body)
        .child(status_bar);

    // Mount the menubar's dismiss scrim and open menu surface above the shell.
    rune_headless::root(shell, menu_layer)
}
