//! Built-in application menus and runtime menu rebuilding.
//!
//! The Help menu (Welcome / About / Language) is part of the application shell
//! rather than a dynamic `MenuModel` item. It is defined here against the pinned
//! Rune UI revision (`MenuItem::with_action(...).id(...).menu(...)`) and
//! localised through `app-i18n`.
//!
//! Menus are built at startup; [`rebuild_menu`] replaces the whole snapshot at
//! runtime (via `AppHandle::set_menu`) so labels follow a language change. The
//! shell state holds the rebuild callback and invokes it from its locale methods.

use rune::{AppHandle, MenuItem, MessageDialog};

use crate::ShellState;
use crate::shell::{MenuRebuilder, messages_for};
use app_theme::ThemeMode;

/// Pushes a theme to the window's native chrome through the running `Tx`.
///
/// This is the path Rune paints the title bar and the Win32 menu bar from, and
/// it runs in the same turn that mutated the shell state, so the menu follows
/// the pick immediately. `AppHandle::set_color_scheme` alone is only queued for
/// a later turn and can stall while a native menu's modal loop tracks.
fn apply_window_scheme(tx: &mut rune::Tx, theme: ThemeMode) {
    tx.set_color_scheme(crate::to_color_scheme(theme));
}

/// Stable id of the Help > Welcome item.
pub const HELP_WELCOME_ID: &str = "help-welcome";

/// Stable id of the Help > About item.
pub const HELP_ABOUT_ID: &str = "help-about";

/// Stable id of the Help > Language > English item.
pub const HELP_LANG_EN_ID: &str = "help-lang-en";

/// Stable id of the Help > Language > 中文 item.
pub const HELP_LANG_ZH_ID: &str = "help-lang-zh";

/// Stable id of the Help > "Refresh language from system" item.
pub const HELP_LANG_REFRESH_ID: &str = "help-lang-refresh";

/// Stable id of the Help > Theme > System item.
pub const HELP_THEME_SYSTEM_ID: &str = "help-theme-system";

/// Stable id of the Help > Theme > Light item.
pub const HELP_THEME_LIGHT_ID: &str = "help-theme-light";

/// Stable id of the Help > Theme > Dark item.
pub const HELP_THEME_DARK_ID: &str = "help-theme-dark";

/// Default top-level Help menu title (English). Localised at build time.
pub const HELP_MENU_TITLE: &str = "Help";

/// The Help menu entry ids in display order.
///
/// Exposed so tests can assert the menu structure without a display server.
pub fn help_entry_ids() -> &'static [&'static str] {
    &[HELP_WELCOME_ID, HELP_ABOUT_ID]
}

/// Builds the full menu snapshot for `locale`.
///
/// `menu` is the dynamic application menu. Language actions mutate shell state,
/// whose locale methods invoke the rebuild callback to refresh labels.
pub fn build_menu_items(menu: &app_ui_api::MenuModel, locale: &str) -> Vec<MenuItem<ShellState>> {
    let messages = messages_for(locale);
    let menu_title = messages.help_menu_title();

    let mut items = Vec::new();

    // Dynamic application items from the neutral MenuModel.
    for item in &menu.items {
        let label = item.label.clone();
        let id = item.id.clone();
        let enabled = item.enabled;
        items.push(
            MenuItem::with_action(label, move |_: &mut ShellState, tx: &mut rune::Tx| {
                if enabled {
                    tx.set_title(id.clone());
                }
            })
            .id(item.id.clone())
            .menu("Application"),
        );
    }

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

    let en = MenuItem::with_action("English", |state: &mut ShellState, _tx| {
        state.apply_user_locale("en-US");
    })
    .id(HELP_LANG_EN_ID)
    .menu(menu_title);

    let zh = MenuItem::with_action("中文", |state: &mut ShellState, _tx| {
        state.apply_user_locale("zh-CN");
    })
    .id(HELP_LANG_ZH_ID)
    .menu(menu_title);

    let refresh = MenuItem::with_action(
        "Refresh language from system",
        |state: &mut ShellState, _tx| {
            // Explicitly follow the OS again, clearing any user lock.
            state.locale_locked = false;
            let detected = crate::RuneUiAdapter::detect_system_locale();
            state.sync_system_locale(&detected);
        },
    )
    .id(HELP_LANG_REFRESH_ID)
    .menu(menu_title);

    let theme = MenuItem::submenu(
        "Theme",
        [
            MenuItem::with_action("System", |state: &mut ShellState, tx: &mut rune::Tx| {
                state.apply_theme(ThemeMode::System);
                apply_window_scheme(tx, ThemeMode::System);
            })
            .id(HELP_THEME_SYSTEM_ID),
            MenuItem::with_action("Light", |state: &mut ShellState, tx: &mut rune::Tx| {
                state.apply_theme(ThemeMode::Light);
                apply_window_scheme(tx, ThemeMode::Light);
            })
            .id(HELP_THEME_LIGHT_ID),
            MenuItem::with_action("Dark", |state: &mut ShellState, tx: &mut rune::Tx| {
                state.apply_theme(ThemeMode::Dark);
                apply_window_scheme(tx, ThemeMode::Dark);
            })
            .id(HELP_THEME_DARK_ID),
        ],
    )
    .id("help-theme")
    .menu(menu_title);

    items.push(welcome);
    items.push(about);
    items.push(en);
    items.push(zh);
    items.push(refresh);
    items.push(theme);
    items
}

/// Replaces the running app's menus with a `locale`-localised snapshot.
///
/// Returns the backend error string when the platform rejects the snapshot
/// (for example on Linux, which does not support native menus).
pub fn rebuild_menu(
    handle: &AppHandle<ShellState>,
    menu: &app_ui_api::MenuModel,
    locale: &str,
) -> Result<(), String> {
    rune::labels::set_locale(locale);
    let items = build_menu_items(menu, locale);
    handle.set_menu(items).map_err(|error| error.to_string())
}

/// Builds the callback the shell stores in [`ShellState::menu`].
pub fn make_rebuilder(handle: AppHandle<ShellState>, menu: app_ui_api::MenuModel) -> MenuRebuilder {
    std::sync::Arc::new(move |locale: &str| {
        let _ = rebuild_menu(&handle, &menu, locale);
    })
}
