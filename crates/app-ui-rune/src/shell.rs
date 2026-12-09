//! The desktop shell's view tree: toolbar, sidebar, split workspace and status bar.
//!
//! All surfaces are ordinary Rune elements so they can be built and inspected
//! headlessly. No OS handles or framework types leave this module.

use rune::tok::{self, type_};
use rune::{Cx, El, col, el, row, text};

/// Welcome message shown in the workspace when the Welcome section is active.
///
/// Kept here so the Help > Welcome menu action and the workspace view agree on
/// the text. It is not translatable yet; locale handling is separate work.
pub const WELCOME_TEXT: &str =
    "Welcome to Astra Desktop. Use the Help menu to revisit this page or open About.";

/// State owned by the shell view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellState {
    pub title: String,
    pub active_section: String,
    pub status: String,
    /// Message rendered by the workspace when `active_section` is `"Welcome"`.
    pub welcome_message: String,
}

impl Default for ShellState {
    fn default() -> Self {
        Self {
            title: String::new(),
            active_section: "Welcome".to_owned(),
            status: "Ready".to_owned(),
            welcome_message: WELCOME_TEXT.to_owned(),
        }
    }
}

impl ShellState {
    /// Switches the workspace to the Welcome section and restores its message.
    ///
    /// This is the logic behind the Help > Welcome menu item, separated from
    /// the menu wiring so it is testable without a display server.
    pub fn show_welcome(&mut self) {
        self.active_section = "Welcome".to_owned();
        self.welcome_message = WELCOME_TEXT.to_owned();
    }
}

const SECTIONS: &[&str] = &["Welcome", "Workspace", "Settings"];

/// Technical information shown by the About dialog, similar to VS Code's About.
///
/// Reports the crate version, pinned Rust toolchain and pinned Rune UI revision
/// so support can identify the exact build.
pub fn about_text() -> String {
    format!(
        "Astra Desktop {version}\n\
         \n\
         Version: {version}\n\
         Rust: {rust}\n\
         Rune UI revision: {rune}\n\
         Platforms: Windows, macOS, Linux\n\
         License: MIT",
        version = env!("CARGO_PKG_VERSION"),
        rust = "1.99.1",
        rune = "880390d5",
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
