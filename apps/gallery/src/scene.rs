//! Scene registry.
//!
//! Every rune-kit component gets a scene; scenes are grouped from global to
//! local so the gallery mirrors `docs/RUNE_KIT_COMPONENTS.md`:
//!
//! 1. `Tokens` — the `Kit` every component reads.
//! 2. `Basics` — `rune`'s own elements the kit builds on.
//! 3. `Controls` — inputs and buttons.
//! 4. `Containers` — presentation and data surfaces.
//! 5. `Overlays` — menus, popovers, dialogs and toasts.
//! 6. `Feedback` — spinners, loaders and progress.
//! 7. `Shell` — app frame, panes, sidebars and tabs.
//! 8. `Content` — markdown, code, diffs, trees, charts and zooming.
//! 9. `Headless` — the state machines behind the components.

use rune::El;
use rune_kit::Kit;

use crate::gallery::GalleryState;

/// The gallery's groups, in display order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GroupId {
    /// Theme tokens (`Kit`).
    #[default]
    Tokens,
    /// Raw `rune` elements.
    Basics,
    /// Inputs and buttons.
    Controls,
    /// Presentation and data surfaces.
    Containers,
    /// Menus, popovers and dialogs.
    Overlays,
    /// Loading and progress.
    Feedback,
    /// App frame, panes and tabs.
    Shell,
    /// Rendered documents, code, diffs, trees and charts.
    Content,
    /// Headless state machines.
    Headless,
}

impl GroupId {
    /// The stable identifier used in scene ids and element keys.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Tokens => "tokens",
            Self::Basics => "basics",
            Self::Controls => "controls",
            Self::Containers => "containers",
            Self::Overlays => "overlays",
            Self::Feedback => "feedback",
            Self::Shell => "shell",
            Self::Content => "content",
            Self::Headless => "headless",
        }
    }
}

/// Every group with its display label, in order.
pub const GROUP_LABELS: &[(GroupId, &str)] = &[
    (GroupId::Tokens, "Tokens"),
    (GroupId::Basics, "Basics"),
    (GroupId::Controls, "Controls"),
    (GroupId::Containers, "Containers"),
    (GroupId::Overlays, "Overlays"),
    (GroupId::Feedback, "Feedback"),
    (GroupId::Shell, "Shell"),
    (GroupId::Content, "Content"),
    (GroupId::Headless, "Headless"),
];

/// One gallery scene.
#[derive(Debug, Clone, Copy)]
pub struct Scene {
    /// Stable id, `"group/name"`.
    pub id: &'static str,
    /// Human-readable title.
    pub title: &'static str,
    /// Group it belongs to.
    pub group: GroupId,
    /// Builds the scene's element.
    pub build: fn(&GalleryState, &Kit) -> El,
}

/// The group a scene id belongs to.
pub fn group_of(id: &str) -> Option<GroupId> {
    let (group, _) = id.split_once('/')?;
    GROUP_LABELS
        .iter()
        .map(|(group, _)| *group)
        .find(|candidate| candidate.as_str() == group)
}

/// The scenes of every group, built on first use.
pub fn all() -> &'static [Scene] {
    use std::sync::OnceLock;
    static ALL: OnceLock<Vec<Scene>> = OnceLock::new();
    ALL.get_or_init(crate::scenes::all)
}

/// The scenes of one group, in registry order.
pub fn in_group(group: GroupId) -> impl Iterator<Item = &'static Scene> {
    all().iter().filter(move |scene| scene.group == group)
}

/// Resolves a scene id the way the CLI accepts it (`"group/name"`).
pub fn scene_id_for_display(value: &str) -> Option<&'static str> {
    all()
        .iter()
        .find(|scene| scene.id == value)
        .map(|scene| scene.id)
}
