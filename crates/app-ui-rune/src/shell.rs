//! The desktop shell's view tree: toolbar, sidebar, split workspace and status bar.
//!
//! All surfaces are ordinary Rune elements so they can be built and inspected
//! headlessly. No OS handles or framework types leave this module.

use app_i18n::Messages;
use rune::tok::{self, type_};
use rune::{Cx, El, col, el, row, text};

/// Default locale used when none is configured.
pub const DEFAULT_LOCALE: &str = "en-US";

/// State owned by the shell view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellState {
    pub title: String,
    pub active_section: String,
    pub status: String,
    /// BCP-47 locale tag controlling the shell's localised strings.
    pub locale: String,
    /// Message rendered by the workspace when `active_section` is `"Welcome"`.
    pub welcome_message: String,
}

impl Default for ShellState {
    fn default() -> Self {
        let locale = DEFAULT_LOCALE.to_owned();
        let welcome_message = messages_for(&locale).welcome().to_owned();
        Self {
            title: String::new(),
            active_section: "Welcome".to_owned(),
            status: "Ready".to_owned(),
            locale,
            welcome_message,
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

    /// Changes the shell locale and re-localises the welcome message.
    pub fn set_locale(&mut self, locale: &str) {
        self.locale = locale.to_owned();
        self.welcome_message = messages_for(&self.locale).welcome().to_owned();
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
pub fn view(state: &ShellState, _: &mut Cx<ShellState>) -> El {
    let t = tok::theme(true);

    let toolbar = row()
        .key("toolbar")
        .role("toolbar")
        .label("Application toolbar")
        .h(40.0)
        .px(12.0)
        .gap(12.0)
        .fill(t.card)
        .child(text(state.title.as_str()).font(type_::TITLE).color(t.text));

    let sidebar = col()
        .key("sidebar")
        .role("navigation")
        .label("Navigation sidebar")
        .w(180.0)
        .py(8.0)
        .gap(4.0)
        .fill(t.card)
        .children(SECTIONS.iter().map(|section| {
            let selected = *section == state.active_section;
            el().key(format!("nav-{}", section.to_ascii_lowercase()))
                .role("button")
                .label(*section)
                .checked(selected)
                .h(28.0)
                .px(10.0)
                .fill(if selected { t.indicator } else { t.card })
                .on_press(move |s: &mut ShellState| s.active_section = (*section).to_owned())
                .child(text(*section).color(t.text))
        }));

    let navigator = col()
        .key("workspace-navigator")
        .role("list")
        .label("Workspace navigator")
        .w(220.0)
        .fill(t.bg)
        .child(text("Navigator").color(t.text));

    let heading = text(state.active_section.as_str())
        .font(type_::TITLE)
        .color(t.text);
    let mut content = col()
        .key("workspace-content")
        .role("main")
        .label("Workspace content")
        .grow(1.0)
        .min_h(0.0)
        .gap(8.0)
        .fill(t.bg)
        .child(heading);
    if state.active_section == "Welcome" {
        content = content.child(
            text(state.welcome_message.as_str())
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
        .label("Status bar")
        .h(24.0)
        .px(12.0)
        .fill(t.card)
        .child(text(state.status.as_str()).color(t.text));

    col()
        .key("shell")
        .w_full()
        .h_full()
        .fill(t.bg)
        .child(toolbar)
        .child(body)
        .child(status_bar)
}
