//! Scenes for the `Tokens` group: the `Kit` every rune-kit component reads.
//!
//! These come first (and are the default group) because nothing else in the
//! gallery can render without them; the scenes here also prove the tokens flow
//! into real components instead of only being displayed.

use rune::{Color, El, col, row, text};
use rune_kit::{
    Button, ButtonMetrics, BySize, Checkbox, IconButton, IconButtonMetrics, Kit, PaletteSeed,
    Progress, ProgressMetrics, State, Switch, TextRole,
};

use crate::gallery::GalleryState;
use crate::scene::{GroupId, Scene};

/// Colour roles shown in the palette grid, with the token each reads.
#[allow(clippy::type_complexity)]
const SWATCHES: &[(&str, fn(&Kit) -> Color)] = &[
    ("bg_base", |k| k.c.bg_base),
    ("bg_deep", |k| k.c.bg_deep),
    ("surface_base", |k| k.c.surface_base),
    ("surface_raised", |k| k.c.surface_raised),
    ("surface_hover", |k| k.c.surface_hover),
    ("border_weak", |k| k.c.border_weak),
    ("border_base", |k| k.c.border_base),
    ("border_strong", |k| k.c.border_strong),
    ("border_focus", |k| k.c.border_focus),
    ("text_strong", |k| k.c.text_strong),
    ("text_base", |k| k.c.text_base),
    ("text_muted", |k| k.c.text_muted),
    ("text_faint", |k| k.c.text_faint),
    ("text_accent", |k| k.c.text_accent),
    ("icon_base", |k| k.c.icon_base),
    ("success", |k| k.c.success.fg),
    ("warning", |k| k.c.warning.fg),
    ("danger", |k| k.c.danger.fg),
    ("info", |k| k.c.info.fg),
];

/// A labelled colour chip.
fn swatch(k: &Kit, label: &str, color: Color) -> El {
    row()
        .gap(8.0)
        .center_y()
        .child(
            rune::el()
                .w(28.0)
                .h(18.0)
                .radius(k.radius.sm)
                .fill(color)
                .border(1.0, k.c.border_base),
        )
        .child(text(label).font(k.ty.text_xsmall).color(k.c.text_muted))
}

/// `tokens/kit`: the palette, type scale and radius scale a theme supplies.
fn kit(_state: &GalleryState, k: &Kit) -> El {
    let swatches = col()
        .gap(4.0)
        .w_full()
        .children(SWATCHES.iter().map(|(label, get)| swatch(k, label, get(k))));

    let type_scale = col().gap(2.0).children([
        text("ui_medium")
            .font(k.ty.ui_medium)
            .color(k.c.text_strong),
        text("body").font(k.ty.body).color(k.c.text_base),
        text("small").font(k.ty.small).color(k.c.text_muted),
        text("text_xsmall")
            .font(k.ty.text_xsmall)
            .color(k.c.text_faint),
        text("mono 0123").font(k.ty.mono).color(k.c.text_base),
    ]);

    let radii = row().gap(8.0).children(
        [
            ("xs", k.radius.xs),
            ("sm", k.radius.sm),
            ("md", k.radius.md),
            ("lg", k.radius.lg),
        ]
        .into_iter()
        .map(|(name, r)| {
            col()
                .gap(4.0)
                .items_center()
                .child(
                    rune::el()
                        .size(36.0, 24.0)
                        .radius(r)
                        .fill(k.c.surface_raised)
                        .border(1.0, k.c.border_base),
                )
                .child(
                    text(format!("{name}: {r:.0}"))
                        .font(k.ty.text_xsmall)
                        .color(k.c.text_muted),
                )
        }),
    );

    col()
        .gap(12.0)
        .w_full()
        .child(swatches)
        .child(type_scale)
        .child(radii)
}

/// `tokens/seed`: `Kit::from_palette(PaletteSeed)` derives the whole palette.
fn seed(_state: &GalleryState, k: &Kit) -> El {
    let derived = Kit::from_palette(PaletteSeed {
        bg: k.c.bg_base,
        fg: k.c.text_base,
        accent: k.c.text_accent,
    });
    let rows = [
        ("accent", derived.c.bg_accent),
        ("text_accent", derived.c.text_accent),
        ("surface_raised", derived.c.surface_raised),
        ("border_focus", derived.c.border_focus),
        ("danger", derived.c.danger.fg),
        ("success", derived.c.success.fg),
    ];
    col()
        .gap(6.0)
        .w_full()
        .items_start()
        .children(
            rows.into_iter()
                .map(|(label, color)| swatch(&derived, label, color)),
        )
        .child(
            text(format!(
                "from_palette(bg, fg, accent) · dark = {}",
                derived.dark
            ))
            .font(k.ty.text_xsmall)
            .color(k.c.text_faint),
        )
        .child(Button::new("Derived button").build(&derived))
        .child(
            Checkbox::new(true)
                .label("Derived checkbox")
                .build(&derived),
        )
}

/// `tokens/metrics`: `Kit::metrics` overrides component geometry.
fn metrics(_state: &GalleryState, k: &Kit) -> El {
    let mut dense = k.clone();
    let m = |height, padding_x, radius| ButtonMetrics {
        height,
        padding_x,
        radius,
        icon: 16.0,
    };
    dense.metrics.button = Some(BySize {
        mini: m(22.0, 6.0, 5.0),
        small: m(26.0, 8.0, 6.0),
        regular: m(30.0, 10.0, 8.0),
        large: m(34.0, 12.0, 8.0),
        extra_large: m(38.0, 14.0, 10.0),
    });
    let ib = |size, radius| IconButtonMetrics {
        size,
        radius,
        icon: 14.0,
    };
    dense.metrics.icon_button = Some(BySize {
        mini: ib(22.0, 5.0),
        small: ib(26.0, 6.0),
        regular: ib(30.0, 8.0),
        large: ib(34.0, 8.0),
        extra_large: ib(38.0, 10.0),
    });
    dense.metrics.progress = Some(ProgressMetrics {
        height: 4.0,
        border_width: 0.0,
        ..ProgressMetrics::kit(k)
    });

    col()
        .gap(8.0)
        .items_start()
        .child(
            text("button + icon_button + progress overridden")
                .font(k.ty.text_xsmall)
                .color(k.c.text_muted),
        )
        .child(Button::new("Dense button").build(&dense))
        .child(
            IconButton::new(k.glyph.search)
                .label("Search")
                .build(&dense),
        )
        .child(Progress::new(Some(0.42)).build(&dense).w(220.0))
}

/// `tokens/motion`: the springs components animate with.
fn motion(_state: &GalleryState, k: &Kit) -> El {
    let springs = [
        ("control", k.motion.control),
        ("overlay", k.motion.overlay),
        ("disclosure", k.motion.disclosure),
    ];
    col()
        .gap(4.0)
        .children(springs.into_iter().map(|(name, spring)| {
            text(format!(
                "{name}: response {:.2}s · bounce {:.2}",
                spring.duration, spring.bounce
            ))
            .font(k.ty.text_xsmall)
            .color(k.c.text_muted)
        }))
        .child(
            text(format!(
                "hover calibrated: {} · press calibrated: {}",
                k.motion.hover.is_some(),
                k.motion.press.is_some()
            ))
            .font(k.ty.text_xsmall)
            .color(k.c.text_faint),
        )
}

/// `tokens/state`: the forced visual states a component can be pinned to.
fn state(_state: &GalleryState, k: &Kit) -> El {
    let states = [
        ("rest", State::Rest),
        ("hover", State::Hover),
        ("pressed", State::Pressed),
        ("focus", State::Focus),
        ("disabled", State::Disabled),
    ];
    col()
        .gap(6.0)
        .items_start()
        .children(states.into_iter().map(|(name, st)| {
            row()
                .gap(8.0)
                .center_y()
                .child(
                    text(name)
                        .w(64.0)
                        .font(k.ty.text_xsmall)
                        .color(k.c.text_muted),
                )
                .child(
                    Button::new("Button")
                        .state(st)
                        .disabled(st == State::Disabled)
                        .build(k),
                )
                .child(
                    Switch::new(true)
                        .state(st)
                        .disabled(st == State::Disabled)
                        .build(k),
                )
        }))
}

/// `tokens/roles`: `TextRoles` overrides a role's colour.
fn roles(_state: &GalleryState, k: &Kit) -> El {
    col().gap(4.0).children(
        TextRole::ALL
            .into_iter()
            .map(|role| swatch(k, &format!("{role:?}"), k.role_color(role))),
    )
}

/// The `Tokens` group's scenes.
pub static SCENES: &[Scene] = &[
    Scene {
        id: "tokens/kit",
        title: "Kit · palette, type and radius",
        group: GroupId::Tokens,
        build: kit,
    },
    Scene {
        id: "tokens/seed",
        title: "Kit::from_palette",
        group: GroupId::Tokens,
        build: seed,
    },
    Scene {
        id: "tokens/metrics",
        title: "Kit::metrics overrides",
        group: GroupId::Tokens,
        build: metrics,
    },
    Scene {
        id: "tokens/motion",
        title: "Kit::motion springs",
        group: GroupId::Tokens,
        build: motion,
    },
    Scene {
        id: "tokens/state",
        title: "State (forced visual states)",
        group: GroupId::Tokens,
        build: state,
    },
    Scene {
        id: "tokens/roles",
        title: "TextRole colours",
        group: GroupId::Tokens,
        build: roles,
    },
];
