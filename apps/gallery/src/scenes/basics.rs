//! Scenes for the `Basics` group: the `rune` elements rune-kit builds on.
//!
//! Everything here is `rune`'s own API rather than `rune-kit`'s, shown next to
//! the kit so it is clear which layer a drawing decision belongs to.

use rune::{El, col, color, el, icon, rich, row, text};
use rune_kit::{ControlSize, Kit, glyphs};

use crate::gallery::GalleryState;
use crate::scene::{GroupId, Scene};

/// `basics/containers`: `col`, `row`, `el`, `spacer`, padding and gaps.
fn containers(_state: &GalleryState, k: &Kit) -> El {
    let cell = |label: &str| {
        el().h(28.0)
            .w(72.0)
            .radius(k.radius.sm)
            .fill(k.c.surface_hover)
            .center()
            .child(text(label).font(k.ty.text_xsmall).color(k.c.text_base))
    };
    col()
        .gap(8.0)
        .w_full()
        .child(
            row()
                .gap(6.0)
                .child(cell("col"))
                .child(cell("row"))
                .child(cell("el"))
                .child(rune::spacer().grow(1.0))
                .child(cell("spacer")),
        )
        .child(
            text("padding 12 · gap 6 · radius sm")
                .font(k.ty.text_xsmall)
                .color(k.c.text_faint),
        )
}

/// `basics/text`: `text` and `rich` with style spans.
fn text_elements(_state: &GalleryState, k: &Kit) -> El {
    let spans = vec![
        rune::Span::new(0, 5).color(k.c.text_accent).bold(),
        rune::Span::new(6, 11)
            .color(k.c.success.fg)
            .underline(k.c.success.fg),
    ];
    col()
        .gap(4.0)
        .child(text("plain text").font(k.ty.body).color(k.c.text_base))
        .child(
            rich("strong link tail", spans)
                .font(k.ty.body)
                .color(k.c.text_muted),
        )
        .child(
            text("muted caption")
                .font(k.ty.text_xsmall)
                .color(k.c.text_faint),
        )
}

/// `basics/icons`: kit glyphs and a theme icon, all drawn by `icon()`.
fn icons(_state: &GalleryState, k: &Kit) -> El {
    row().gap(10.0).center_y().children([
        icon(&glyphs::CHECK, 16.0),
        icon(&glyphs::CHEVRON_DOWN, 16.0),
        icon(&glyphs::CLOSE, 16.0),
        icon(&glyphs::COPY, 16.0),
        icon(&glyphs::SEARCH, 16.0),
        icon(k.glyph.check, 16.0),
        icon(k.glyph.close, 16.0),
    ])
}

/// `basics/rules`: `hairline` and `rule` separators.
fn rules(_state: &GalleryState, k: &Kit) -> El {
    col()
        .gap(12.0)
        .w_full()
        .child(text("above").font(k.ty.text_xsmall).color(k.c.text_muted))
        .child(rune::hairline(k.c.border_base))
        .child(
            text("hairline")
                .font(k.ty.text_xsmall)
                .color(k.c.text_faint),
        )
        .child(rune::rule(2.0, k.c.border_strong))
        .child(
            text("rule(2.0)")
                .font(k.ty.text_xsmall)
                .color(k.c.text_faint),
        )
}

/// `basics/canvas`: a shape drawn with `canvas`.
fn canvas(_state: &GalleryState, k: &Kit) -> El {
    let shape = rune::Shape::new().rounded_rect([0.0, 0.0, 120.0, 40.0], 8.0, k.c.text_accent);
    col()
        .gap(6.0)
        .child(rune::canvas(shape).size(120.0, 40.0))
        .child(
            text("canvas(Shape::rounded_rect)")
                .font(k.ty.text_xsmall)
                .color(k.c.text_faint),
        )
}

/// `basics/control-size`: the five `ControlSize` steps side by side.
fn control_size(_state: &GalleryState, k: &Kit) -> El {
    let sizes = [
        ("mini", ControlSize::Mini),
        ("small", ControlSize::Small),
        ("regular", ControlSize::Regular),
        ("large", ControlSize::Large),
        ("xlarge", ControlSize::ExtraLarge),
    ];
    col()
        .gap(6.0)
        .items_start()
        .children(sizes.into_iter().map(|(name, size)| {
            row()
                .gap(8.0)
                .center_y()
                .child(
                    text(name)
                        .w(64.0)
                        .font(k.ty.text_xsmall)
                        .color(k.c.text_muted),
                )
                .child(rune_kit::Button::new(name).control_size(size).build(k))
                .child(rune_kit::Switch::new(true).control_size(size).build(k))
        }))
}

/// `basics/colors`: `Color` construction helpers.
fn colors(_state: &GalleryState, k: &Kit) -> El {
    let hex = color::hex("#3b82f6").unwrap_or(k.c.text_accent);
    let rgb = k.c.text_accent.mix(k.c.danger.fg, 0.5);
    col().gap(4.0).children(
        [
            ("hex(#3b82f6)", hex),
            ("mix(accent, danger, .5)", rgb),
            ("k.c.text_accent", k.c.text_accent),
        ]
        .into_iter()
        .map(|(label, value)| {
            row()
                .gap(8.0)
                .center_y()
                .child(el().size(28.0, 16.0).radius(k.radius.xs).fill(value))
                .child(text(label).font(k.ty.text_xsmall).color(k.c.text_muted))
        }),
    )
}

/// The `Basics` group's scenes.
pub static SCENES: &[Scene] = &[
    Scene {
        id: "basics/containers",
        title: "col · row · el · spacer",
        group: GroupId::Basics,
        build: containers,
    },
    Scene {
        id: "basics/text",
        title: "text · rich",
        group: GroupId::Basics,
        build: text_elements,
    },
    Scene {
        id: "basics/icons",
        title: "icon · kit glyphs",
        group: GroupId::Basics,
        build: icons,
    },
    Scene {
        id: "basics/rules",
        title: "hairline · rule",
        group: GroupId::Basics,
        build: rules,
    },
    Scene {
        id: "basics/canvas",
        title: "canvas",
        group: GroupId::Basics,
        build: canvas,
    },
    Scene {
        id: "basics/control-size",
        title: "ControlSize",
        group: GroupId::Basics,
        build: control_size,
    },
    Scene {
        id: "basics/colors",
        title: "Color",
        group: GroupId::Basics,
        build: colors,
    },
];
