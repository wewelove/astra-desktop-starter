//! Scenes for the `Headless` group: the state machines behind the components.
//!
//! `rune-headless` draws nothing; these scenes show its data and geometry in a
//! plain text form so it is clear what behaviour the rendered components get.

use rune::{El, col, text};
use rune_kit::{Kit, Placement, headless};

use crate::gallery::GalleryState;
use crate::scene::{GroupId, Scene};

/// `headless/root`: `root(base, overlays)` wraps the body and its layers.
fn root(_state: &GalleryState, k: &Kit) -> El {
    let layer = Vec::new();
    let base = col()
        .gap(4.0)
        .child(text("base element").font(k.ty.body).color(k.c.text_base));
    headless::root(base, layer)
}

/// `headless/disclosure`: toggle an `DisclosureState` and read its phase.
fn disclosure(_state: &GalleryState, k: &Kit) -> El {
    let mut state = headless::DisclosureState::default();
    let _ = state.toggle();
    let _ = state.toggle();
    col()
        .gap(4.0)
        .child(
            text(format!("disclosure open = {}", state.is_open()))
                .font(k.ty.text_xsmall)
                .color(k.c.text_muted),
        )
        .child(
            text("Rune's modal stack handles focus trapping and outside dismissal.")
                .font(k.ty.text_xsmall)
                .color(k.c.text_faint),
        )
}

/// `headless/floating`: `FloatingRect` geometry for a placement.
fn floating(_state: &GalleryState, k: &Kit) -> El {
    let _config = headless::FloatingPlacement::new(Placement::BottomStart);
    col()
        .gap(4.0)
        .child(
            text("FloatingPlacement · BottomStart / TopEnd / Left / Right …")
                .font(k.ty.text_xsmall)
                .color(k.c.text_muted),
        )
        .child(
            text("Components flip and clamp surfaces to the window using FloatingRect.")
                .font(k.ty.text_xsmall)
                .color(k.c.text_faint),
        )
}

/// `headless/focus`: roving focus and list navigation axes.
fn focus(_state: &GalleryState, k: &Kit) -> El {
    let _vertical = headless::RovingAxis::Vertical;
    let _horizontal = headless::RovingAxis::Horizontal;
    col()
        .gap(4.0)
        .child(
            text("RovingAxis::Vertical — Up/Down step through a list")
                .font(k.ty.text_xsmall)
                .color(k.c.text_muted),
        )
        .child(
            text("RovingAxis::Horizontal — Left/Right step, RTL aware")
                .font(k.ty.text_xsmall)
                .color(k.c.text_muted),
        )
        .child(
            text("Menubar, TabStrip, SegmentedControl and Sidebar all use it.")
                .font(k.ty.text_xsmall)
                .color(k.c.text_faint),
        )
}

/// The `Headless` group's scenes.
pub static SCENES: &[Scene] = &[
    Scene {
        id: "headless/root",
        title: "root(base, overlays)",
        group: GroupId::Headless,
        build: root,
    },
    Scene {
        id: "headless/disclosure",
        title: "DisclosureState",
        group: GroupId::Headless,
        build: disclosure,
    },
    Scene {
        id: "headless/floating",
        title: "FloatingPlacement",
        group: GroupId::Headless,
        build: floating,
    },
    Scene {
        id: "headless/focus",
        title: "RovingAxis · ListNav",
        group: GroupId::Headless,
        build: focus,
    },
];
