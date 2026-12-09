//! Opt-in system tray setup for the Rune backend.
//!
//! The tray is never created implicitly: callers must supply an id, a title and
//! at least one item. Validation happens before any OS resource is touched, so
//! tests can exercise bad input without changing the developer's desktop.

use rune::{Tray, TrayError, TrayIcon, TrayItem, TraySpec};

use crate::UiError;

/// A plain description of one tray menu item. No Rune type leaks to callers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayItemSpec {
    /// Stable menu item id delivered in `TrayEvent::Menu`.
    pub id: String,
    /// Human-readable label.
    pub label: String,
}

/// Builds and creates a system tray from the given specification.
///
/// Returns `UiError::Failed` for invalid input and maps a missing platform
/// backend (`TrayError::Unsupported`) to `UiError::Unsupported`.
pub fn create_tray(id: &str, title: &str, items: &[TrayItemSpec]) -> Result<Tray, UiError> {
    if id.trim().is_empty() {
        return Err(UiError::Failed("tray id must be non-empty".to_owned()));
    }
    if items.is_empty() {
        return Err(UiError::Failed(
            "tray must have at least one item".to_owned(),
        ));
    }

    let mut seen = std::collections::HashSet::new();
    let mut menu = Vec::with_capacity(items.len());
    for item in items {
        if item.id.trim().is_empty() {
            return Err(UiError::Failed("tray item id must be non-empty".to_owned()));
        }
        if item.label.trim().is_empty() {
            return Err(UiError::Failed(format!(
                "tray item label must be non-empty: {}",
                item.id
            )));
        }
        if !seen.insert(item.id.as_str()) {
            return Err(UiError::Failed(format!(
                "duplicate tray item id: {}",
                item.id
            )));
        }
        menu.push(TrayItem::action(item.id.clone(), item.label.clone()));
    }

    let icon = TrayIcon::rgba(16, 16, vec![255; 16 * 16 * 4]);
    let spec = TraySpec::new(id, title, icon).tooltip(title).menu(menu);

    Tray::new(spec, |_event| {}).map_err(|error| match error {
        TrayError::Unsupported => UiError::Unsupported("system tray is not supported on this host"),
        TrayError::Backend(message) => UiError::Failed(format!("tray backend failed: {message}")),
        _ => UiError::Failed("tray backend failed".to_owned()),
    })
}
