//! Rune-kit component gallery.
//!
//! A standalone executable (never linked into the product app) that draws every
//! component exported by `rune-kit` at the pinned Rune UI revision
//! (`880390d51a5cf8ce905f0339d2d89e6e2c607153`), grouped from global to local:
//! tokens, basics, controls, containers, overlays, feedback, shell, content and
//! headless behaviour.
//!
//! See `docs/RUNE_KIT_GALLERY_PLAN.md` for the staged plan and
//! `docs/RUNE_KIT_COMPONENTS.md` for the component reference.

mod gallery;
mod scene;
mod scenes;

use std::env;

use rune::{App, AppSpec};

use gallery::{BootState, GalleryState, publish_boot_state};
use scene::scene_id_for_display;

/// Command-line options for the gallery.
#[derive(Debug, Clone)]
pub struct Options {
    /// Theme mode; `System` follows the OS.
    pub theme: app_theme::ThemeMode,
    /// BCP-47 locale tag for the gallery's own strings.
    pub locale: String,
    /// Startup scene (`"group/id"`) to show first.
    pub scene: Option<&'static str>,
    /// Whether to run without a window (Rune's tooling flags do this).
    pub headless: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            theme: app_theme::ThemeMode::System,
            locale: "en-US".to_owned(),
            scene: None,
            headless: false,
        }
    }
}

impl Options {
    /// Parses the gallery's arguments.
    ///
    /// Unrecognised flags are Rune's own tooling flags (`--tree`, `--snap`, ...);
    /// they switch the run to headless and are left for Rune to parse.
    pub fn from_args(args: impl IntoIterator<Item = String>) -> anyhow::Result<Self> {
        let mut options = Options::default();
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--theme" => {
                    let value = args
                        .next()
                        .ok_or_else(|| anyhow::anyhow!("--theme needs system|light|dark"))?;
                    options.theme = app_theme::ThemeMode::from(value.as_str());
                }
                "--locale" => {
                    options.locale = args
                        .next()
                        .ok_or_else(|| anyhow::anyhow!("--locale needs a tag"))?;
                }
                "--scene" => {
                    let value = args
                        .next()
                        .ok_or_else(|| anyhow::anyhow!("--scene needs an id"))?;
                    let id = scene_id_for_display(&value)
                        .ok_or_else(|| anyhow::anyhow!("unknown scene: {value}"))?;
                    options.scene = Some(id);
                }
                other if other.starts_with("--") => options.headless = true,
                // Rune's tooling flags take a value (`--tree file.json`).
                _ => {}
            }
        }
        Ok(options)
    }

    /// The native colour scheme to open with.
    pub fn color_scheme(&self) -> rune::ColorScheme {
        match self.theme {
            app_theme::ThemeMode::System => rune::ColorScheme::System,
            app_theme::ThemeMode::Light => rune::ColorScheme::Light,
            app_theme::ThemeMode::Dark => rune::ColorScheme::Dark,
        }
    }
}

/// Builds the gallery's app.
pub fn build_app(options: &Options) -> App<GalleryState> {
    // Rune's own labels follow the requested locale; the view resolves it too.
    rune::labels::set_locale(&options.locale);
    publish_boot_state(BootState {
        theme: options.theme,
        locale: options.locale.clone(),
        scene: options.scene,
    });
    let app = App::new(AppSpec {
        init: init_from_boot,
        ..AppSpec::new(
            "Astra Gallery",
            (1080.0, 760.0),
            GalleryState::default,
            gallery::view,
        )
    });
    app.color_scheme(options.color_scheme())
}

/// `AppSpec::init` is a plain `fn`, so it reads the boot state published above.
fn init_from_boot() -> GalleryState {
    let mut state = GalleryState::default();
    if let Some(boot) = gallery::take_boot_state() {
        state.apply_boot(&boot);
    }
    state
}

fn main() -> anyhow::Result<()> {
    let options = Options::from_args(env::args().skip(1))?;
    // `App::run` also parses Rune's tooling flags; with them it renders
    // headlessly and exits, which is what the CI smoke test uses.
    let _ = options.headless;
    build_app(&options).run();
    Ok(())
}

#[cfg(test)]
mod tests;
