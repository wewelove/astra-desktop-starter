//! Built-in application menus, drawn as a rune-kit [`Menubar`] inside the window.
//!
//! The shell no longer installs native `App::menu_item` menus: every menu
//! (Application + Help) is a rune-kit `Menubar`/`Menu` built from ordinary Rune
//! elements, so it paints and themes with the rest of the shell on every
//! platform. The `Menubar` is keyed `"app-menubar"`; its triggers are
//! `{menu_key}-trigger` and the open surface `{menu_key}-menu`, and the open
//! menu's key is held in [`ShellState::open_menu`].
//!
//! Menu items mutate [`ShellState`] through the same callbacks as before, and
//! localise through `app-i18n`. Because the bar is rebuilt every frame, a
//! language change relabels it without a native menu rebuild.

use rune::{El, Tx};
use rune_kit::{Kit, Menu, MenuItem, Menubar, MenubarMenu};

use crate::ShellState;
use crate::shell::messages_for;
use app_theme::ThemeMode;

/// Key of the `Menubar` container.
pub const MENUBAR_KEY: &str = "app-menubar";

/// Stock identifier used for the Application menu slot key.
const APPLICATION_MENU_KEY: &str = "application";

/// Stock identifier used for the Help menu slot key.
const HELP_MENU_KEY: &str = "help";

/// Pushes a theme to the native chrome through the running `Tx`.
///
/// The in-window menubar recolours from the palette on the same frame, but the
/// window's native title bar still follows the color scheme: push it in this
/// same turn so it never lags behind a queued `AppHandle` request.
fn apply_window_scheme(tx: &mut Tx, theme: ThemeMode) {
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

/// Builds the window's rune-kit [`Menubar`] for `locale`, appending the layer it
/// needs (dismiss scrim and open menu surface) to `layer`.
///
/// `menu` holds the dynamic Application items. Every menu item mutates
/// `ShellState`; selecting a theme item also pushes the color scheme through
/// `Tx`. The returned element goes above the shell body; `layer` belongs at the
/// window root (`rune_headless::root`).
pub fn build_menubar(
    state: &ShellState,
    dark: bool,
    menu: &app_ui_api::MenuModel,
    locale: &str,
    layer: &mut Vec<El>,
) -> El {
    let messages = messages_for(locale);
    let application = application_menu(menu, locale);
    let help = help_menu(state, locale);

    Menubar::new(MENUBAR_KEY)
        .label(messages.toolbar_label())
        .open(state.open_menu.as_deref())
        .on_open_change_tx(|state: &mut ShellState, open: Option<&str>, tx: &mut Tx| {
            state.open_menu = open.map(str::to_owned);
            tx.instant();
        })
        .menu(MenubarMenu::new("Application", application))
        .menu(MenubarMenu::new(messages.help_menu_title(), help))
        .build(&Kit::neutral(dark), layer)
}

/// The dynamic Application menu from the neutral `MenuModel`.
fn application_menu(menu: &app_ui_api::MenuModel, locale: &str) -> Menu {
    let mut built = Menu::new(APPLICATION_MENU_KEY).label("Application");
    if menu.items.is_empty() {
        let placeholder = messages_for(locale).no_application_actions();
        built = built.item(MenuItem::new(placeholder).key("application-empty"));
        return built;
    }
    for item in &menu.items {
        let label = item.label.clone();
        let id = item.id.clone();
        let enabled = item.enabled;
        let row = MenuItem::new(label).key(id.clone());
        let row = if enabled { row } else { row.disabled(true) };
        built = built.item(
            row.on_select_tx(move |state: &mut ShellState, tx: &mut Tx| {
                if enabled {
                    state.status = id.clone();
                    state.open_menu = None;
                    tx.set_title(id.clone());
                }
            }),
        );
    }
    built
}

/// The built-in Help menu: Welcome / About, Language, and Theme.
fn help_menu(state: &ShellState, locale: &str) -> Menu {
    let messages = messages_for(locale);
    let about_locale = locale.to_owned();

    Menu::new(HELP_MENU_KEY)
        .label(messages.help_menu_title())
        .item(
            MenuItem::new(messages.help_welcome_label())
                .key(HELP_WELCOME_ID)
                .on_select_tx(|state: &mut ShellState, _tx: &mut Tx| {
                    state.show_welcome();
                    state.open_menu = None;
                }),
        )
        .item(
            MenuItem::new(messages.help_about_label())
                .key(HELP_ABOUT_ID)
                .on_select_tx(move |state: &mut ShellState, _tx: &mut Tx| {
                    let title = messages_for(&about_locale).about_title().to_owned();
                    state.open_menu = None;
                    rune::MessageDialog::info(crate::shell::about_text(&about_locale))
                        .title(title)
                        .show();
                }),
        )
        .separator()
        .item(MenuItem::new("English").key(HELP_LANG_EN_ID).on_select_tx(
            |state: &mut ShellState, _tx: &mut Tx| {
                state.apply_user_locale("en-US");
                state.open_menu = None;
            },
        ))
        .item(MenuItem::new("中文").key(HELP_LANG_ZH_ID).on_select_tx(
            |state: &mut ShellState, _tx: &mut Tx| {
                state.apply_user_locale("zh-CN");
                state.open_menu = None;
            },
        ))
        .item(
            MenuItem::new(messages.lang_refresh_label())
                .key(HELP_LANG_REFRESH_ID)
                .on_select_tx(|state: &mut ShellState, _tx: &mut Tx| {
                    state.locale_locked = false;
                    let detected = crate::RuneUiAdapter::detect_system_locale();
                    state.sync_system_locale(&detected);
                    state.open_menu = None;
                }),
        )
        .separator()
        .item(
            MenuItem::new(messages.theme_label("System"))
                .key(HELP_THEME_SYSTEM_ID)
                .checked(state.theme == ThemeMode::System)
                .on_select_tx(|state: &mut ShellState, tx: &mut Tx| {
                    state.apply_theme_silently(ThemeMode::System);
                    apply_window_scheme(tx, ThemeMode::System);
                    state.open_menu = None;
                }),
        )
        .item(
            MenuItem::new(messages.theme_label("Light"))
                .key(HELP_THEME_LIGHT_ID)
                .checked(state.theme == ThemeMode::Light)
                .on_select_tx(|state: &mut ShellState, tx: &mut Tx| {
                    state.apply_theme_silently(ThemeMode::Light);
                    apply_window_scheme(tx, ThemeMode::Light);
                    state.open_menu = None;
                }),
        )
        .item(
            MenuItem::new(messages.theme_label("Dark"))
                .key(HELP_THEME_DARK_ID)
                .checked(state.theme == ThemeMode::Dark)
                .on_select_tx(|state: &mut ShellState, tx: &mut Tx| {
                    state.apply_theme_silently(ThemeMode::Dark);
                    apply_window_scheme(tx, ThemeMode::Dark);
                    state.open_menu = None;
                }),
        )
}
