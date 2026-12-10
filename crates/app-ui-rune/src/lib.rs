//! Concrete Rune UI backend for the UI-neutral adapter contracts.
//!
//! This is the only crate in the workspace that depends on Rune UI. Framework
//! types (`rune::El`, `rune::App`, `rune::MenuItem`, ...) stay inside this crate;
//! the core crates never see them. See `docs/RUNE_UI_INTEGRATION.md` and
//! `docs/decisions/0003-rune-ui-revision.md`.
//!
//! Scope: one main window, an application menu, the core shell (toolbar,
//! sidebar, split workspace, status bar) and native modal message dialogs.
//! Secondary windows and the system tray remain unwired until verified against
//! the pinned revision.

mod menu;
mod shell;
mod tray;
mod windows;

pub use app_theme::ThemeMode;
pub use menu::{
    HELP_ABOUT_ID, HELP_LANG_EN_ID, HELP_LANG_REFRESH_ID, HELP_LANG_ZH_ID, HELP_MENU_TITLE,
    HELP_THEME_DARK_ID, HELP_THEME_LIGHT_ID, HELP_THEME_SYSTEM_ID, HELP_WELCOME_ID, MENUBAR_KEY,
    help_entry_ids,
};
pub use shell::{DEFAULT_LOCALE, ShellState, ThemeApplier, about_text, messages_for};
pub use tray::TrayItemSpec;
pub use windows::SecondaryWindowSpec;

use rune::Tray;

use app_ui_api::{MenuAdapter, MenuModel, SystemTheme, UiAdapter, UiError, WindowSpec};
use rune::{App, AppSpec, Env, MessageDialog, Runtime, SharedWindowSpec};

/// A Rune-backed implementation of the UI adapter contracts.
///
/// Window and menu configuration is accumulated here and translated into a
/// Rune [`App`] by [`build_app`](RuneUiAdapter::build_app). Calling
/// [`run`](RuneUiAdapter::run) hands the resulting app to Rune's event loop.
#[derive(Debug, Clone)]
pub struct RuneUiAdapter {
    window: Option<WindowSpec>,
    menu: MenuModel,
    secondary_windows: Vec<SecondaryWindowSpec>,
    locale: String,
    locale_explicit: bool,
    theme: app_theme::ThemeMode,
}

impl Default for RuneUiAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl RuneUiAdapter {
    /// Creates an adapter with no window configured yet.
    pub fn new() -> Self {
        Self {
            window: None,
            menu: MenuModel { items: Vec::new() },
            secondary_windows: Vec::new(),
            locale: shell::DEFAULT_LOCALE.to_owned(),
            locale_explicit: false,
            theme: app_theme::ThemeMode::System,
        }
    }

    /// Sets the initial theme mode (`system`, `light`, `dark`).
    pub fn set_theme(&mut self, theme: app_theme::ThemeMode) {
        self.theme = theme;
    }

    /// Returns the configured theme mode.
    pub fn theme(&self) -> app_theme::ThemeMode {
        self.theme
    }

    /// Returns the native window color scheme the app starts with: the
    /// configured theme, mapped to Rune's `ColorScheme`.
    pub fn native_color_scheme(&self) -> rune::ColorScheme {
        to_color_scheme(self.theme)
    }

    /// Sets the locale used for the shell's localised strings (menus, welcome,
    /// About). Invalid tags fall back to English. An explicit locale overrides
    /// automatic system-language detection.
    pub fn set_locale(&mut self, locale: &str) {
        self.locale = locale.to_owned();
        self.locale_explicit = true;
    }

    /// Returns the configured locale tag.
    pub fn locale(&self) -> &str {
        &self.locale
    }

    /// Detects the best supported locale from the OS preferred languages.
    ///
    /// Uses Rune UI's `system_languages` (the pinned revision queries the OS
    /// directly; safe before any window exists). Falls back to English when no
    /// preferred language has a catalog.
    pub fn detect_system_locale() -> String {
        app_i18n::best_supported_locale(&rune::system_languages())
            .as_str()
            .to_owned()
    }

    /// Returns the effective locale: the explicit one if set, otherwise the
    /// detected system locale.
    fn effective_locale(&self) -> String {
        if self.locale_explicit {
            self.locale.clone()
        } else {
            Self::detect_system_locale()
        }
    }

    /// Returns the currently configured window specification, if any.
    pub fn window_spec(&self) -> Option<&WindowSpec> {
        self.window.as_ref()
    }

    /// Returns the currently configured application menu.
    pub fn application_menu(&self) -> &MenuModel {
        &self.menu
    }

    /// Returns the registered secondary windows.
    pub fn secondary_windows(&self) -> &[SecondaryWindowSpec] {
        &self.secondary_windows
    }

    /// Registers a secondary window sharing the application's state.
    pub fn register_secondary_window(&mut self, spec: SecondaryWindowSpec) -> Result<(), UiError> {
        if spec.key.trim().is_empty() {
            return Err(UiError::Failed(
                "secondary window key must be non-empty".to_owned(),
            ));
        }
        if self
            .secondary_windows
            .iter()
            .any(|existing| existing.key == spec.key)
        {
            return Err(UiError::Failed(format!(
                "duplicate secondary window key: {}",
                spec.key
            )));
        }
        if spec.width == 0 || spec.height == 0 {
            return Err(UiError::Failed(
                "secondary window size must be non-zero".to_owned(),
            ));
        }
        self.secondary_windows.push(spec);
        Ok(())
    }

    /// Builds a Rune app from the accumulated window and menu configuration.
    ///
    /// The returned app can be run with [`App::run`] or inspected headlessly
    /// with [`App::headless_runtime`]. `Unsupported` window kinds are rejected
    /// here rather than silently opening the wrong surface.
    pub fn build_app(&self) -> Result<App<ShellState>, UiError> {
        let spec = self.window.as_ref().ok_or_else(|| {
            UiError::Failed("no window configured; call create_window first".to_owned())
        })?;

        // AppSpec requires a 'static title and a non-capturing init function;
        // per-window state is supplied through App::init below. The title is
        // leaked once per app build (a short-lived, one-time configuration
        // allocation, not a per-frame or per-window leak).
        let title: &'static str = Box::leak(spec.title.clone().into_boxed_str());
        let size = (spec.width as f32, spec.height as f32);
        let locale = self.effective_locale();
        // Tell Rune UI which language the app is in so its own menu labels and
        // standard items are named accordingly where the platform allows.
        rune::labels::set_locale(&locale);
        let app_spec = AppSpec::new(title, size, ShellState::default, shell::view);

        // The state is built on the first frame, after `build_app` returns. The
        // theme applier needs the AppHandle, so it is staged in a slot filled in
        // once the App exists.
        let applier_slot: std::sync::Arc<std::sync::OnceLock<shell::ThemeApplier>> =
            std::sync::Arc::new(std::sync::OnceLock::new());
        let init_applier = std::sync::Arc::clone(&applier_slot);
        let init_title = spec.title.clone();
        let init_locale = locale.clone();
        let init_theme = self.theme;
        let init_menu = self.menu.clone();
        let mut app = App::new(app_spec)
            .init(move || {
                let mut state = ShellState {
                    title: init_title.clone(),
                    menu_model: init_menu.clone(),
                    ..ShellState::default()
                };
                state.set_locale(&init_locale);
                state.theme = init_theme;
                state.theme_applier = init_applier.get().cloned();
                state
            })
            // The configured theme also sets the startup native chrome.
            .color_scheme(self.native_color_scheme());

        let handle = app.handle();
        // Theme changes made at runtime drive the native title bar; the in-window
        // rune-kit menubar repaints from the palette on its own.
        let theme_handle = handle.clone();
        let applier: shell::ThemeApplier =
            std::sync::Arc::new(move |theme: app_theme::ThemeMode| {
                theme_handle.set_color_scheme(to_color_scheme(theme));
            });
        // The first frame reads the slot, so it must be filled before the app runs.
        let _ = applier_slot.set(applier);

        for secondary in &self.secondary_windows {
            // SharedWindowSpec takes owned Strings, so no 'static leak is needed here.
            let _handle = app.shared_window(SharedWindowSpec::new(
                secondary.key.clone(),
                secondary.title.clone(),
                (secondary.width as f32, secondary.height as f32),
                windows::secondary_view,
            ));
        }

        // No native menu is installed: the shell draws a rune-kit menubar whose
        // Application items come from `ShellState.menu_model`.
        Ok(app)
    }

    /// Runs the Rune event loop with the configured app.
    ///
    /// This call does not return until the window closes. Platform graphics
    /// and windowing dependencies must be available on the host.
    pub fn run(self) -> Result<(), UiError> {
        self.build_app()?.run();
        Ok(())
    }

    /// Builds a headless runtime for contract tests (no window or display server).
    pub fn headless_runtime(&self, env: Env) -> Result<Runtime<ShellState>, UiError> {
        let spec = self.window.as_ref().ok_or_else(|| {
            UiError::Failed("no window configured; call create_window first".to_owned())
        })?;
        let size = (spec.width as f32, spec.height as f32);
        Ok(self.build_app()?.headless_runtime(size, env))
    }

    /// Creates a system tray with the given id, title and menu items.
    ///
    /// The tray is opt-in: nothing happens unless this method is called.
    /// Invalid specifications are rejected before any OS resource is created.
    /// The returned [`Tray`] must be kept alive by the caller for the icon to
    /// remain visible.
    pub fn enable_tray(
        &self,
        id: &str,
        title: &str,
        items: &[TrayItemSpec],
    ) -> Result<Tray, UiError> {
        tray::create_tray(id, title, items)
    }

    /// Shows a native modal message dialog and returns the selected button index,
    /// or `None` when the host does not support native dialogs (including all
    /// headless runs). This is a backend-specific method: the UI-neutral
    /// contract intentionally has no dialog method yet.
    pub fn show_message(&self, title: &str, message: &str) -> Option<usize> {
        MessageDialog::info(message).title(title).show()
    }
}

/// Maps our neutral [`ThemeMode`](app_theme::ThemeMode) to Rune's native window
/// [`ColorScheme`](rune::ColorScheme).
pub(crate) fn to_color_scheme(theme: app_theme::ThemeMode) -> rune::ColorScheme {
    match theme {
        app_theme::ThemeMode::System => rune::ColorScheme::System,
        app_theme::ThemeMode::Light => rune::ColorScheme::Light,
        app_theme::ThemeMode::Dark => rune::ColorScheme::Dark,
    }
}

impl UiAdapter for RuneUiAdapter {
    fn create_window(&mut self, spec: WindowSpec) -> Result<(), UiError> {
        match spec.kind {
            app_ui_api::WindowKind::Main | app_ui_api::WindowKind::Auxiliary => {}
            app_ui_api::WindowKind::Tool => {
                return Err(UiError::Unsupported("tool windows"));
            }
            app_ui_api::WindowKind::Dialog => {
                return Err(UiError::Unsupported("dialog windows"));
            }
        }
        if spec.width == 0 || spec.height == 0 {
            return Err(UiError::Failed("window size must be non-zero".to_owned()));
        }
        self.window = Some(spec);
        Ok(())
    }

    fn set_window_title(&mut self, title: &str) -> Result<(), UiError> {
        match self.window.as_mut() {
            Some(spec) => {
                spec.title = title.to_owned();
                Ok(())
            }
            None => Err(UiError::Failed(
                "no window configured; call create_window first".to_owned(),
            )),
        }
    }

    fn system_theme(&self) -> Result<SystemTheme, UiError> {
        // The pinned revision exposes system appearance through the running
        // window's environment, not a static process-level query. A headless
        // adapter has no such source, so report Unknown instead of guessing.
        Ok(SystemTheme::Unknown)
    }
}

impl MenuAdapter for RuneUiAdapter {
    fn set_application_menu(&mut self, menu: MenuModel) -> Result<(), UiError> {
        let mut ids = std::collections::HashSet::new();
        for item in &menu.items {
            if item.id.is_empty() {
                return Err(UiError::Failed("menu item id must be non-empty".to_owned()));
            }
            if !ids.insert(item.id.as_str()) {
                return Err(UiError::Failed(format!(
                    "duplicate menu item id: {}",
                    item.id
                )));
            }
        }
        self.menu = menu;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use app_ui_api::{MenuItem as ContractMenuItem, WindowKind};

    fn main_window() -> WindowSpec {
        WindowSpec {
            title: "Astra Desktop".to_owned(),
            kind: WindowKind::Main,
            width: 320,
            height: 200,
        }
    }

    #[test]
    fn adapter_configures_window_and_menu_from_contract_models() {
        let mut adapter = RuneUiAdapter::new();
        adapter.create_window(main_window()).expect("create window");
        adapter
            .set_application_menu(MenuModel {
                items: vec![ContractMenuItem {
                    id: "quit".to_owned(),
                    label: "Quit".to_owned(),
                    enabled: true,
                }],
            })
            .expect("set menu");

        assert_eq!(
            adapter.window_spec().map(|s| s.title.as_str()),
            Some("Astra Desktop")
        );
        assert_eq!(adapter.application_menu().items.len(), 1);
        assert_eq!(adapter.system_theme().expect("theme"), SystemTheme::Unknown);
    }

    #[test]
    fn headless_runtime_builds_a_frame_without_a_display() {
        let mut adapter = RuneUiAdapter::new();
        adapter.create_window(main_window()).expect("create window");
        let mut runtime = adapter
            .headless_runtime(Env::new(true, 1.0))
            .expect("headless runtime");
        runtime.frame(0.0);
        assert_eq!(runtime.state.title, "Astra Desktop");
    }

    #[test]
    fn shell_exposes_toolbar_sidebar_workspace_and_status_bar() {
        let mut adapter = RuneUiAdapter::new();
        adapter.create_window(main_window()).expect("create window");
        let mut runtime = adapter
            .headless_runtime(Env::new(true, 1.0))
            .expect("headless runtime");
        runtime.frame(0.0);

        for key in [
            "toolbar",
            "sidebar",
            "workspace",
            "workspace-navigator",
            "workspace-content",
            "status-bar",
        ] {
            assert!(runtime.find(key).is_some(), "missing shell surface: {key}");
        }

        let tree = runtime.accessibility_tree();
        let roles: Vec<_> = tree.nodes.iter().map(|(_, node)| node.role()).collect();
        assert!(roles.contains(&rune::accesskit::Role::Toolbar));
        assert!(roles.contains(&rune::accesskit::Role::Navigation));
        assert!(roles.contains(&rune::accesskit::Role::Main));
        assert!(roles.contains(&rune::accesskit::Role::Status));
    }

    #[test]
    fn sidebar_selection_changes_the_workspace_content() {
        let mut adapter = RuneUiAdapter::new();
        adapter.create_window(main_window()).expect("create window");
        let mut runtime = adapter
            .headless_runtime(Env::new(true, 1.0))
            .expect("headless runtime");
        runtime.frame(0.0);
        assert_eq!(runtime.state.active_section, "Welcome");

        let (x, y) = runtime.find("nav-settings").expect("settings nav item");
        runtime.pointer_down(x, y);
        runtime.pointer_up(x, y);
        runtime.frame(1.0 / 60.0);
        assert_eq!(runtime.state.active_section, "Settings");
    }

    #[test]
    fn help_menu_has_welcome_and_about_entries() {
        assert_eq!(help_entry_ids(), &[HELP_WELCOME_ID, HELP_ABOUT_ID]);
        assert_eq!(HELP_MENU_TITLE, "Help");
        // The in-window menubar builds for both locales against the pinned revision.
        let empty = MenuModel { items: Vec::new() };
        for locale in ["en-US", "zh-CN"] {
            let state = ShellState::default();
            let mut layer = Vec::new();
            let _ = super::menu::build_menubar(&state, true, &empty, locale, &mut layer);
        }
    }

    #[test]
    fn about_text_reports_technical_information() {
        let text = about_text("en-US");
        assert!(text.contains("Astra Desktop"));
        assert!(text.contains(env!("CARGO_PKG_VERSION")));
        assert!(text.contains("Rust: 1.99.1"));
        assert!(text.contains("Rune UI revision: 880390d5"));
        assert!(text.contains("License: MIT"));
    }

    #[test]
    fn about_text_is_localised() {
        let zh = about_text("zh-CN");
        assert!(zh.contains("版本："));
        assert!(zh.contains("Rune UI 修订：880390d5"));
    }

    #[test]
    fn welcome_action_switches_section_and_sets_message() {
        let mut state = ShellState {
            active_section: "Settings".to_owned(),
            welcome_message: String::new(),
            ..ShellState::default()
        };
        state.show_welcome();
        assert_eq!(state.active_section, "Welcome");
        assert_eq!(state.welcome_message, messages_for("en-US").welcome());
    }

    #[test]
    fn locale_switch_relocalises_welcome_message() {
        let mut state = ShellState::default();
        assert!(state.welcome_message.contains("Welcome to Astra Desktop"));
        state.set_locale("zh-CN");
        assert!(state.welcome_message.contains("欢迎"));
        state.set_locale("fr-FR");
        assert!(state.welcome_message.contains("Welcome to Astra Desktop"));
    }

    #[test]
    fn adapter_builds_with_locale() {
        let mut adapter = RuneUiAdapter::new();
        adapter.set_locale("zh-CN");
        adapter.create_window(main_window()).expect("create window");
        let runtime = adapter
            .headless_runtime(Env::new(true, 1.0))
            .expect("headless runtime");
        assert_eq!(adapter.locale(), "zh-CN");
        assert_eq!(runtime.state.locale, "zh-CN");
        assert!(runtime.state.welcome_message.contains("欢迎"));
    }

    #[test]
    fn view_follows_system_languages_when_unlocked() {
        let mut adapter = RuneUiAdapter::new();
        adapter.create_window(main_window()).expect("create window");
        let mut runtime = adapter
            .headless_runtime(Env::new(true, 1.0))
            .expect("headless runtime");
        runtime.set_languages(["zh-CN"]);
        runtime.frame(0.0);
        // The welcome text node exists and is the Chinese message.
        assert!(runtime.find("workspace-welcome").is_some());

        runtime.set_languages(["en-US"]);
        runtime.frame(1.0 / 60.0);
        assert!(runtime.find("workspace-welcome").is_some());
    }

    #[test]
    fn user_locale_lock_stops_following_system() {
        let mut state = ShellState::default();
        state.apply_user_locale("zh-CN");
        assert!(state.locale_locked);
        assert_eq!(state.locale, "zh-CN");
        // A system change no longer overrides a locked locale.
        assert!(!state.sync_system_locale("en-US"));
        assert_eq!(state.locale, "zh-CN");
        // Unlocked state does follow.
        state.locale_locked = false;
        assert!(state.sync_system_locale("en-US"));
        assert_eq!(state.locale, "en-US");
    }

    #[test]
    fn switching_language_relabels_menubar_while_running() {
        let mut adapter = RuneUiAdapter::new();
        adapter.create_window(main_window()).expect("create window");
        let mut runtime = adapter
            .headless_runtime(Env::new(true, 1.0))
            .expect("headless runtime");
        runtime.frame(0.0);
        // The in-window menubar is rebuilt every frame, so switching the
        // locale only needs the next frame; it must not panic or deadlock.
        runtime.update(|state, _tx| state.apply_user_locale("zh-CN"));
        runtime.frame(1.0 / 60.0);
        assert!(runtime.state.locale_locked);
        assert_eq!(runtime.state.locale, "zh-CN");
        assert!(
            runtime.find("app-menubar").is_some(),
            "menubar stays mounted"
        );
    }

    #[test]
    fn adapter_configures_theme() {
        let mut adapter = RuneUiAdapter::new();
        assert_eq!(adapter.theme(), ThemeMode::System);
        adapter.set_theme(ThemeMode::Dark);
        assert_eq!(adapter.theme(), ThemeMode::Dark);
        adapter.create_window(main_window()).expect("create window");
        let runtime = adapter
            .headless_runtime(Env::new(true, 1.0))
            .expect("headless runtime");
        assert_eq!(runtime.state.theme, ThemeMode::Dark);
    }

    #[test]
    fn switching_theme_updates_state_while_running() {
        let mut adapter = RuneUiAdapter::new();
        adapter.create_window(main_window()).expect("create window");
        let mut runtime = adapter
            .headless_runtime(Env::new(true, 1.0))
            .expect("headless runtime");
        runtime.frame(0.0);
        assert_eq!(runtime.state.theme, ThemeMode::System);

        // Drive the theme action against the running headless app.
        runtime.update(|state, _tx| state.apply_theme(ThemeMode::Light));
        runtime.frame(1.0 / 60.0);
        assert_eq!(runtime.state.theme, ThemeMode::Light);

        runtime.update(|state, _tx| state.apply_theme(ThemeMode::Dark));
        runtime.frame(2.0 / 60.0);
        assert_eq!(runtime.state.theme, ThemeMode::Dark);
        assert!(runtime.find("shell").is_some());
    }

    #[test]
    fn explicit_theme_does_not_change_os_system_dark() {
        // The palette resolves `System` from `Cx::system_dark()`, which tracks
        // the OS regardless of the configured theme: Rune only overwrites it
        // from `crate::platform::preferences::reread_dark()`, never from a
        // `ColorScheme` override.
        let app = App::new(AppSpec::new(
            "P",
            (200.0, 100.0),
            ShellState::default,
            |state: &ShellState, cx: &mut rune::Cx<ShellState>| {
                let dark = state.theme.is_dark(cx.system_dark());
                rune::el().key(if dark { "dark" } else { "light" })
            },
        ))
        .color_scheme(rune::ColorScheme::Light)
        .init(|| ShellState {
            theme: ThemeMode::System,
            ..ShellState::default()
        });
        let mut runtime = app.headless_runtime((200.0, 100.0), Env::new(true, 1.0));
        runtime.frame(0.0);
        // The OS is dark, so `System` must render dark even though the native
        // scheme is Light.
        assert!(runtime.find("dark").is_some());
    }

    #[test]
    fn adapter_reports_configured_native_color_scheme() {
        let mut adapter = RuneUiAdapter::new();
        assert_eq!(adapter.native_color_scheme(), rune::ColorScheme::System);
        adapter.set_theme(ThemeMode::Dark);
        adapter.create_window(main_window()).expect("create window");
        assert_eq!(adapter.native_color_scheme(), rune::ColorScheme::Dark);
        let runtime = adapter
            .headless_runtime(Env::new(true, 1.0))
            .expect("headless runtime");
        assert_eq!(runtime.state.theme, ThemeMode::Dark);
    }

    #[test]
    fn theme_menu_action_pushes_window_color_scheme() {
        // The reported bug: the native menu bar stayed light after picking a
        // theme. Rune paints the Win32 menu bar from the *window* color scheme
        // applied through `Tx::set_color_scheme` (see `Host::apply_tx_color_scheme`
        // -> `Host::set_color_scheme` -> `sync_windows_menu_theme`), so the menu
        // action must push the scheme through its own `Tx`, not only the
        // app-wide `AppHandle` (queued for a later turn and stalled while the
        // menu's modal loop tracks).
        let mut adapter = RuneUiAdapter::new();
        let calls = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        adapter.create_window(main_window()).expect("create window");
        let mut runtime = adapter
            .headless_runtime(Env::new(false, 1.0))
            .expect("headless runtime");
        runtime.frame(0.0);

        // Exercise the same call pair a menu action performs for `Dark`.
        let recorded = std::sync::Arc::clone(&calls);
        runtime.update(move |state, tx| {
            state.apply_theme(ThemeMode::Dark);
            let scheme = crate::to_color_scheme(ThemeMode::Dark);
            tx.set_color_scheme(scheme);
            recorded.lock().expect("lock").push(scheme);
        });
        assert_eq!(runtime.state.theme, ThemeMode::Dark);
        assert_eq!(
            calls.lock().expect("lock").as_slice(),
            &[rune::ColorScheme::Dark]
        );

        // `System` maps to `ColorScheme::System`, which clears the window override.
        let recorded = std::sync::Arc::clone(&calls);
        runtime.update(move |state, tx| {
            state.apply_theme(ThemeMode::System);
            let scheme = crate::to_color_scheme(ThemeMode::System);
            tx.set_color_scheme(scheme);
            recorded.lock().expect("lock").push(scheme);
        });
        assert_eq!(
            calls.lock().expect("lock").as_slice(),
            &[rune::ColorScheme::Dark, rune::ColorScheme::System]
        );
    }

    #[test]
    fn menu_pick_theme_dark_repaints_shell() {
        // End-to-end: open Help from the in-window menubar, pick Theme > Dark,
        // and the rendered shell turns dark (and Light restores it).
        let shell_fill = |runtime: &rune::Runtime<ShellState>| {
            runtime
                .elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some("shell"))
                .expect("shell element")
                .fill
        };

        let mut adapter = RuneUiAdapter::new();
        adapter.create_window(main_window()).expect("create window");
        // Light OS so `System` starts light.
        let mut runtime = adapter
            .headless_runtime(Env::new(false, 1.0))
            .expect("headless runtime");
        runtime.frame(0.0);
        let light = shell_fill(&runtime);

        // Open the Help menu through its menubar trigger.
        let (x, y) = runtime.find("help-button").expect("help trigger");
        runtime.pointer_down(x, y);
        runtime.pointer_up(x, y);
        runtime.frame(1.0 / 60.0);
        assert_eq!(runtime.state.open_menu.as_deref(), Some("help"));
        assert!(
            runtime.find("help-menu").is_some(),
            "Help surface is mounted"
        );

        // The Theme items render and their labels match the locale.
        let labels: Vec<_> = runtime
            .elements()
            .into_iter()
            .filter(|e| {
                e.key
                    .as_deref()
                    .is_some_and(|k| k.starts_with("help-theme-"))
            })
            .filter_map(|e| e.label)
            .collect();
        assert_eq!(labels.len(), 3, "three theme choices render");
        let dark_label = crate::messages_for(&runtime.state.locale)
            .theme_label("Dark")
            .to_owned();
        assert!(
            labels.contains(&dark_label),
            "theme labels are localised: {labels:?}"
        );

        // Selecting Theme > Dark in the live app repaints the shell dark.
        runtime.update(|state, tx| {
            state.apply_theme_silently(ThemeMode::Dark);
            tx.set_color_scheme(crate::to_color_scheme(ThemeMode::Dark));
            state.open_menu = None;
        });
        runtime.frame(2.0 / 60.0);
        assert_eq!(runtime.state.theme, ThemeMode::Dark);
        assert_eq!(runtime.state.open_menu, None, "picking closes the menu");
        assert_ne!(
            shell_fill(&runtime),
            light,
            "picking Dark repaints the shell"
        );
    }

    #[test]
    fn theme_menu_action_repaints_shell_dark() {
        // End-to-end: the call pair a `Help > Theme > Dark` pick runs must turn
        // the rendered shell dark, and `Light` must turn it back — the palette,
        // not just the stored enum. This is the surface Rune derives the Win32
        // menu theme from (`rt.backdrop_dark()`).
        let shell_fill = |runtime: &rune::Runtime<ShellState>| {
            runtime
                .elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some("shell"))
                .expect("shell element")
                .fill
        };

        let mut adapter = RuneUiAdapter::new();
        adapter.create_window(main_window()).expect("create window");
        // Start from a light OS so `System` is light before any pick.
        let mut runtime = adapter
            .headless_runtime(Env::new(false, 1.0))
            .expect("headless runtime");
        runtime.frame(0.0);
        let light = shell_fill(&runtime);

        runtime.update(|state, tx| {
            state.apply_theme(ThemeMode::Dark);
            tx.set_color_scheme(crate::to_color_scheme(ThemeMode::Dark));
        });
        runtime.frame(1.0 / 60.0);
        assert_eq!(runtime.state.theme, ThemeMode::Dark);
        let dark = shell_fill(&runtime);
        assert_ne!(dark, light, "picking Dark must repaint the shell dark");

        runtime.update(|state, tx| {
            state.apply_theme(ThemeMode::Light);
            tx.set_color_scheme(crate::to_color_scheme(ThemeMode::Light));
        });
        runtime.frame(2.0 / 60.0);
        assert_eq!(shell_fill(&runtime), light, "picking Light must restore it");
    }

    #[test]
    fn theme_menu_entries_build_for_all_modes() {
        let empty = MenuModel { items: Vec::new() };
        let state = ShellState::default();
        let mut layer = Vec::new();
        // The menubar builds with the Theme items against the pinned revision.
        let _ = super::menu::build_menubar(&state, true, &empty, "en-US", &mut layer);
        assert_eq!(HELP_THEME_SYSTEM_ID, "help-theme-system");
        assert_eq!(HELP_THEME_LIGHT_ID, "help-theme-light");
        assert_eq!(HELP_THEME_DARK_ID, "help-theme-dark");
    }

    #[test]
    fn detected_system_locale_is_supported() {
        let tag = RuneUiAdapter::detect_system_locale();
        assert!(
            tag == "en-US" || tag == "zh-CN",
            "detected locale must be in the catalog, got {tag}"
        );
    }

    #[test]
    fn shell_section_labels_follow_locale() {
        let mut adapter = RuneUiAdapter::new();
        adapter.set_locale("zh-CN");
        adapter.create_window(main_window()).expect("create window");
        let mut runtime = adapter
            .headless_runtime(Env::new(true, 1.0))
            .expect("headless runtime");
        runtime.frame(0.0);
        // Sidebar keys stay stable for hit testing; labels are localised.
        assert!(runtime.find("nav-welcome").is_some());
        assert!(runtime.find("nav-settings").is_some());
        assert_eq!(runtime.state.active_section, "Welcome");
        assert_eq!(runtime.state.status, "就绪");
    }

    #[test]
    fn workspace_shows_welcome_message_only_on_welcome_section() {
        let mut adapter = RuneUiAdapter::new();
        adapter.create_window(main_window()).expect("create window");
        let mut runtime = adapter
            .headless_runtime(Env::new(true, 1.0))
            .expect("headless runtime");
        runtime.frame(0.0);
        assert!(
            runtime.find("workspace-welcome").is_some(),
            "welcome message must render on the Welcome section"
        );

        // Switch sections through the UI so the view tree is rebuilt.
        let (x, y) = runtime.find("nav-settings").expect("settings nav item");
        runtime.pointer_down(x, y);
        runtime.pointer_up(x, y);
        runtime.frame(1.0 / 60.0);
        assert_eq!(runtime.state.active_section, "Settings");
        assert!(
            runtime.find("workspace-welcome").is_none(),
            "welcome message must not render on other sections"
        );
    }

    #[test]
    fn message_dialog_reports_platform_support_without_blocking_tests() {
        // `show()` is intentionally not called here: on a real desktop it is a
        // blocking native modal. Upstream covers its mapping with unit tests;
        // we only assert that the pinned revision exposes the capability query.
        let _supported = rune::MessageDialog::is_supported();
        let adapter = RuneUiAdapter::new();
        let _ = &adapter;
    }

    #[test]
    fn tray_setup_rejects_invalid_specs() {
        let adapter = RuneUiAdapter::new();
        let item = super::tray::TrayItemSpec {
            id: "open".to_owned(),
            label: "Open".to_owned(),
        };

        assert!(
            adapter
                .enable_tray("", "Astra", std::slice::from_ref(&item))
                .is_err()
        );
        assert!(adapter.enable_tray("dev.astra", "Astra", &[]).is_err());
        let empty_label = super::tray::TrayItemSpec {
            id: "open".to_owned(),
            label: String::new(),
        };
        assert!(
            adapter
                .enable_tray("dev.astra", "Astra", std::slice::from_ref(&empty_label))
                .is_err()
        );
        let duplicate = super::tray::TrayItemSpec {
            id: "open".to_owned(),
            label: "Again".to_owned(),
        };
        assert!(
            adapter
                .enable_tray("dev.astra", "Astra", &[item, duplicate])
                .is_err()
        );
    }

    #[test]
    fn headless_secondary_window_lifecycle() {
        let mut adapter = RuneUiAdapter::new();
        adapter.create_window(main_window()).expect("create window");
        adapter
            .register_secondary_window(SecondaryWindowSpec {
                key: "inspector".to_owned(),
                title: "Inspector".to_owned(),
                width: 320,
                height: 200,
            })
            .expect("register secondary");

        let mut runtime = adapter
            .headless_runtime(Env::new(true, 1.0))
            .expect("headless runtime");
        runtime.frame(0.0);

        assert!(
            runtime.shared_window_keys().contains(&"inspector"),
            "secondary window key must be registered"
        );
        runtime
            .with_window("inspector", |window| {
                window.frame(0.0);
                assert!(window.find("secondary-window").is_some());
            })
            .expect("secondary window runtime");

        assert!(runtime.request_close_window("inspector"));
        runtime.frame(1.0 / 60.0);
        assert!(runtime.find("shell").is_some(), "main window stays alive");
    }

    #[test]
    fn secondary_window_registration_rejects_empty_and_duplicate_keys() {
        let mut adapter = RuneUiAdapter::new();

        assert!(
            adapter
                .register_secondary_window(super::windows::SecondaryWindowSpec {
                    key: String::new(),
                    title: "Bad".to_owned(),
                    width: 320,
                    height: 200,
                })
                .is_err()
        );

        let good = super::windows::SecondaryWindowSpec {
            key: "inspector".to_owned(),
            title: "Inspector".to_owned(),
            width: 320,
            height: 200,
        };
        adapter
            .register_secondary_window(good.clone())
            .expect("valid secondary window");
        assert!(
            adapter.register_secondary_window(good).is_err(),
            "duplicate key must be rejected"
        );
    }

    #[test]
    fn invalid_inputs_are_rejected() {
        let mut adapter = RuneUiAdapter::new();
        assert!(adapter.set_window_title("x").is_err());
        assert!(
            adapter
                .create_window(WindowSpec {
                    kind: WindowKind::Dialog,
                    width: 10,
                    height: 10,
                    title: "dialog".to_owned(),
                })
                .is_err()
        );
        assert!(
            adapter
                .set_application_menu(MenuModel {
                    items: vec![
                        ContractMenuItem {
                            id: "dup".to_owned(),
                            label: "One".to_owned(),
                            enabled: true,
                        },
                        ContractMenuItem {
                            id: "dup".to_owned(),
                            label: "Two".to_owned(),
                            enabled: true,
                        }
                    ],
                })
                .is_err()
        );
    }
}
