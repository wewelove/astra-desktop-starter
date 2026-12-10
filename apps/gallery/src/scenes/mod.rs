//! Component gallery scenes, grouped from global to local.
//!
//! Each module owns one gallery group and exposes `SCENES`; `all()` concatenates
//! them in group order so the registry, the sidebar and the documentation stay
//! in one sequence.

pub mod basics;
pub mod containers;
pub mod content;
pub mod controls;
pub mod feedback;
pub mod headless;
pub mod overlays;
pub mod shell;
pub mod tokens;

use crate::scene::Scene;

/// Every group's scenes, in group order.
pub fn all() -> Vec<Scene> {
    let groups: &[&[Scene]] = &[
        tokens::SCENES,
        basics::SCENES,
        controls::SCENES,
        containers::SCENES,
        overlays::SCENES,
        feedback::SCENES,
        shell::SCENES,
        content::SCENES,
        headless::SCENES,
    ];
    groups.concat()
}

/// Every group's `SCENES`, keyed by the module's group id.
///
/// The smoke tests use this to assert that every scene is filed under the group
/// its module declares.
#[allow(dead_code)]
pub const MODULES: &[(&str, crate::scene::GroupId, &[Scene])] = &[
    ("tokens", crate::scene::GroupId::Tokens, tokens::SCENES),
    ("basics", crate::scene::GroupId::Basics, basics::SCENES),
    (
        "controls",
        crate::scene::GroupId::Controls,
        controls::SCENES,
    ),
    (
        "containers",
        crate::scene::GroupId::Containers,
        containers::SCENES,
    ),
    (
        "overlays",
        crate::scene::GroupId::Overlays,
        overlays::SCENES,
    ),
    (
        "feedback",
        crate::scene::GroupId::Feedback,
        feedback::SCENES,
    ),
    ("shell", crate::scene::GroupId::Shell, shell::SCENES),
    ("content", crate::scene::GroupId::Content, content::SCENES),
    (
        "headless",
        crate::scene::GroupId::Headless,
        headless::SCENES,
    ),
];
