use std::env;

use app_config::AppConfig;
use app_core::Application;
use app_i18n::Locale;
use app_theme::ThemeMode;
use app_ui_api::{MenuAdapter, MenuModel, UiAdapter, WindowKind, WindowSpec};
use app_ui_rune::RuneUiAdapter;

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().with_env_filter("info").init();

    let config = AppConfig::default();
    let app = Application::new(
        config.application_name.clone(),
        Locale::parse(&config.locale)?,
        ThemeMode::from(config.theme.as_str()),
    );

    tracing::info!(
        app = %app.name(),
        locale = %app.locale(),
        theme = ?app.theme(),
        "Astra Desktop core initialized"
    );

    let mut ui = RuneUiAdapter::new();
    // Only honour an explicitly configured locale; otherwise let the adapter
    // detect the OS preferred language (falling back to English).
    if config.locale != AppConfig::default().locale {
        ui.set_locale(&config.locale);
    }
    // Theme follows the config (`system`, `light`, `dark`); `system` tracks the OS.
    ui.set_theme(ThemeMode::from(config.theme.as_str()));
    ui.create_window(WindowSpec {
        title: app.name().to_owned(),
        kind: WindowKind::Main,
        width: 900,
        height: 640,
    })?;
    ui.set_application_menu(MenuModel { items: Vec::new() })?;

    // Rune's headless agent-tooling flags make App::run render without a
    // display server. Forward them so CI can smoke-test the real render path
    // on every platform without opening a window.
    const HEADLESS_FLAGS: &[&str] = &[
        "--snap",
        "--tree",
        "--list-scenes",
        "--list-windows",
        "--list-stories",
        "--trace",
        "--script",
        "--strip",
        "--video",
        "--desktop",
        "--html",
    ];
    let args: Vec<String> = env::args().collect();
    let should_run = args.iter().any(|arg| {
        arg == "--ui"
            || HEADLESS_FLAGS
                .iter()
                .any(|flag| arg == flag || arg.starts_with(&format!("{flag}=")))
    });

    if should_run {
        ui.run()?;
    } else {
        println!(
            "{} core initialized. Rune UI adapter ready; pass --ui to open the window, or a Rune headless flag (e.g. --tree) to smoke-test rendering.",
            app.name()
        );
    }
    Ok(())
}
