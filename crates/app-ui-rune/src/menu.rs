//! Built-in application menus.
//!
//! The Help menu is part of the application shell rather than a dynamic
//! `MenuModel` item, so its entries and their actions are defined here against
//! the pinned Rune UI revision (`MenuItem::with_action(...).id(...).menu(...)`).
//! Labels are localised through `app-i18n`.

use rune::{MenuItem, MessageDialog};

use crate::ShellState;
use crate::shell::messages_for;

/// Stable id of the Help > Welcome item.
pub const HELP_WELCOME_ID: &str = "help-welcome";

/// Stable id of the Help > About item.
pub const HELP_ABOUT_ID: &str = "help-about";

/// Default top-level Help menu title (English). Localised at build time.
pub const HELP_MENU_TITLE: &str = "Help";

/// The Help menu entry ids in display order.
///
/// Exposed so tests can assert the menu structure without a display server.
pub fn help_entry_ids() -> &'static [&'static str] {
    &[HELP_WELCOME_ID, HELP_ABOUT_ID]
}

/// Builds the Help menu items for `locale`.
///
/// Help > Welcome switches the workspace to the Welcome section and re-localises
/// its message. Help > About opens a native modal dialog with technical build
/// information; on hosts without native dialogs (including headless runs)
/// `show()` returns `None` and no dialog appears.
pub fn help_menu_items(locale: &str) -> Vec<MenuItem<ShellState>> {
    let messages = messages_for(locale);
    let menu_title = messages.help_menu_title();

    let welcome = MenuItem::with_action(
        messages.help_welcome_label(),
        |state: &mut ShellState, _tx| {
            state.show_welcome();
        },
    )
    .id(HELP_WELCOME_ID)
    .menu(menu_title);

    let about_title = messages.about_title().to_owned();
    let about_locale = locale.to_owned();
    let about = MenuItem::with_action(
        messages.help_about_label(),
        move |_state: &mut ShellState, _tx| {
            MessageDialog::info(crate::shell::about_text(&about_locale))
                .title(about_title.clone())
                .show();
        },
    )
    .id(HELP_ABOUT_ID)
    .menu(menu_title);

    vec![welcome, about]
}
