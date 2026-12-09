//! Built-in application menus.
//!
//! The Help menu is part of the application shell rather than a dynamic
//! `MenuModel` item, so its entries and their actions are defined here against
//! the pinned Rune UI revision (`MenuItem::with_action(...).id(...).menu(...)`).

use rune::{MenuItem, MessageDialog};

use crate::ShellState;

/// Title of the top-level Help menu.
pub const HELP_MENU_TITLE: &str = "Help";

/// Stable id of the Help > Welcome item.
pub const HELP_WELCOME_ID: &str = "help-welcome";

/// Stable id of the Help > About item.
pub const HELP_ABOUT_ID: &str = "help-about";

/// The Help menu entries as `(id, label)` pairs, in display order.
///
/// Exposed so tests can assert the menu structure without a display server.
pub fn help_entries() -> &'static [(&'static str, &'static str)] {
    &[(HELP_WELCOME_ID, "Welcome"), (HELP_ABOUT_ID, "About")]
}

/// Builds the Help menu items.
///
/// Help > Welcome switches the workspace to the Welcome section. Help > About
/// opens a native modal dialog with technical build information; on hosts
/// without native dialogs (including headless runs) `show()` returns `None`
/// and no dialog appears.
pub fn help_menu_items() -> Vec<MenuItem<ShellState>> {
    let welcome = MenuItem::with_action("Welcome", |state: &mut ShellState, _tx| {
        state.show_welcome();
    })
    .id(HELP_WELCOME_ID)
    .menu(HELP_MENU_TITLE);

    let about = MenuItem::with_action("About", |_state: &mut ShellState, _tx| {
        MessageDialog::info(crate::shell::about_text())
            .title("About Astra Desktop")
            .show();
    })
    .id(HELP_ABOUT_ID)
    .menu(HELP_MENU_TITLE);

    vec![welcome, about]
}
