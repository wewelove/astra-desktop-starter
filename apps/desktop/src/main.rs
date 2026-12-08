use app_config::AppConfig;
use app_core::Application;
use app_i18n::Locale;
use app_theme::ThemeMode;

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
    println!(
        "{} core initialized. UI adapter is not connected yet.",
        app.name()
    );
    Ok(())
}
