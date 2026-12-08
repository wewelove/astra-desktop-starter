//! Concrete Rune UI backend for the UI-neutral adapter contracts.
//!
//! This is the only crate in the workspace that depends on Rune UI. Framework
//! types (`rune::El`, `rune::App`, `rune::MenuItem`, ...) stay inside this crate;
//! the core crates never see them. See `docs/RUNE_UI_INTEGRATION.md` and
//! `docs/decisions/0003-rune-ui-revision.md`.
//!
//! Minimal scope: one main window plus an application menu, translated from
//! [`app_ui_api`] models into Rune's [`AppSpec`] / [`App`] / [`MenuItem`].
//! Dialogs, secondary windows and the system tray are intentionally not wired
//! until they are verified against the pinned revision.

use app_ui_api::{MenuAdapter, MenuModel, SystemTheme, UiAdapter, UiError, WindowSpec};
use rune::{App, AppSpec, Cx, El, Env, MenuItem, Runtime, Tx, col, el, text};

/// State owned by the Rune shell window.
///
/// Kept deliberately small: the application core owns domain state, and this
/// state only carries what the view needs to render.
#[derive(Debug, Clone, Default)]
pub struct ShellState {
    title: String,
}

/// A Rune-backed implementation of the UI adapter contracts.
///
/// Window and menu configuration is accumulated here and translated into a
/// Rune [`App`] by [`build_app`](RuneUiAdapter::build_app). Calling
/// [`run`](RuneUiAdapter::run) hands the resulting app to Rune's event loop.
#[derive(Debug, Clone)]
pub struct RuneUiAdapter {
    window: Option<WindowSpec>,
    menu: MenuModel,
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
        let app_spec = AppSpec::new(title, size, ShellState::default, view);
        let initial = ShellState {
            title: spec.title.clone(),
        };
        let mut app = App::new(app_spec).init(move || initial);

        for item in &self.menu.items {
            let label = item.label.clone();
            let id = item.id.clone();
            let enabled = item.enabled;
            app = app.menu_item(
                MenuItem::with_action(label, move |_: &mut ShellState, tx: &mut Tx| {
                    if enabled {
                        tx.set_title(id.clone());
                    }
                })
                .id(item.id.clone())
                .menu("Application"),
            );
        }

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

fn view(state: &ShellState, _: &mut Cx<ShellState>) -> El {
    col()
        .w_full()
        .h_full()
        .center()
        .gap(8.0)
        .child(text(state.title.as_str()))
        .child(el().key("shell-body").w(240.0).h(120.0))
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
