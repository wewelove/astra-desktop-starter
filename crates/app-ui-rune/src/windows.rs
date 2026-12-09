//! Secondary shared window surface for the Rune backend.
//!
//! The view uses only Rune elements and the same semantic theme tokens as the
//! main shell, so it can be built and inspected headlessly without a display.

use rune::tok;
use rune::{Cx, El, col, text};

use crate::ShellState;

/// Configuration for a secondary window sharing the application's state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecondaryWindowSpec {
    /// Stable key used to open, close and re-open this window.
    pub key: String,
    /// Window title.
    pub title: String,
    /// Initial logical width in points.
    pub width: u32,
    /// Initial logical height in points.
    pub height: u32,
}

/// Renders a secondary window with a stable `"secondary-window"` key.
pub fn secondary_view(state: &ShellState, _: &mut Cx<ShellState>) -> El {
    let t = tok::theme(true);
    col()
        .key("secondary-window")
        .w_full()
        .h_full()
        .fill(t.bg)
        .child(text(state.active_section.as_str()).color(t.text))
}
