//! Scenes for the `Containers` group: presentation and data surfaces.

use std::borrow::Cow;

use rune::{Align, El, col, row, text};
use rune_kit::{
    Accordion, AccordionItem, Badge, BadgeVariant, Callout, CalloutVariant, Card, Cell,
    Collapsible, DescriptionList, Divider, Keybind, Kit, List, ListItem, ListRow, RollingText,
    SortDir, Switch, Table, TableColumn,
};

use crate::gallery::GalleryState;
use crate::scene::{GroupId, Scene};

/// `containers/card`: accent rule, title, description and action.
fn card(_state: &GalleryState, k: &Kit) -> El {
    Card::new()
        .accent(k.c.info.icon)
        .title("Build finished", Some(k.glyph.check))
        .description("3 artifacts in 12 s.")
        .action(rune_kit::Button::new("Open").build(k))
        .build(k)
}

/// `containers/badge`: variants and divider.
fn badge(_state: &GalleryState, k: &Kit) -> El {
    col()
        .gap(8.0)
        .child(
            row()
                .gap(8.0)
                .child(Badge::new("Default").build(k))
                .child(Badge::new("Info").variant(BadgeVariant::Accent).build(k))
                .child(
                    Badge::new("Success")
                        .variant(BadgeVariant::Success)
                        .build(k),
                )
                .child(
                    Badge::new("Warning")
                        .variant(BadgeVariant::Warning)
                        .build(k),
                )
                .child(Badge::new("Danger").variant(BadgeVariant::Danger).build(k)),
        )
        .child(Divider::horizontal().build(k))
        .child(Badge::new("Standard").standard().build(k))
        .child(Divider::vertical().build(k).h(32.0))
}

/// `containers/callout`: all five semantic banners.
fn callout(_state: &GalleryState, k: &Kit) -> El {
    let variants = [
        ("Info", CalloutVariant::Info),
        ("Success", CalloutVariant::Success),
        ("Warning", CalloutVariant::Warning),
        ("Danger", CalloutVariant::Danger),
        ("Neutral", CalloutVariant::Neutral),
    ];
    col()
        .gap(8.0)
        .children(variants.into_iter().map(|(name, v)| {
            Callout::new()
                .variant(v)
                .title(name)
                .description("A short supporting sentence.")
                .closable()
                .build(k)
        }))
}

/// `containers/accordion`: stacked disclosures.
fn accordion(_state: &GalleryState, k: &Kit) -> El {
    Accordion::new()
        .width(520.0)
        .item(
            AccordionItem::new("General")
                .expanded(true)
                .child(text("General settings.")),
        )
        .item(AccordionItem::new("Advanced").child(text("Advanced settings.")))
        .item(AccordionItem::new("Experimental").child(text("May be unstable.")))
        .build(k)
}

/// `containers/collapsible`: a single disclosure with an arrow.
fn collapsible(state: &GalleryState, k: &Kit) -> El {
    Collapsible::new("Details", state.option_a)
        .arrow_always()
        .on_toggle(|s: &mut GalleryState| s.option_a = !s.option_a)
        .child(text("src/main.rs · docs/README.md"))
        .build(k)
}

/// `containers/list`: grouped rows and search.
fn list(_state: &GalleryState, k: &Kit) -> El {
    List::new()
        .item(ListItem::new("Alpha").group("Group A").selected(true))
        .item(ListItem::new("Bravo").group("Group A"))
        .item(ListItem::new("Delta").group("Group B"))
        .divider()
        .empty_message("Nothing here")
        .build(k)
}

/// `containers/list-row`: composite rows with a trailing control.
fn list_row(state: &GalleryState, k: &Kit) -> El {
    col()
        .gap(6.0)
        .child(
            ListRow::new("Notifications")
                .description("Send alerts when someone mentions you.")
                .trailing(
                    Switch::new(state.option_a)
                        .label("Enable notifications")
                        .hide_label()
                        .build(k),
                )
                .build(k),
        )
        .child(
            ListRow::new("Keyboard shortcuts")
                .description("Review and customise bindings")
                .chevron()
                .build(k),
        )
}

/// `containers/description-list`: aligned label/value pairs.
fn description_list(_state: &GalleryState, k: &Kit) -> El {
    DescriptionList::new()
        .label("Package details")
        .item("Version", "1.4.2")
        .item("Size", "3.1 MB")
        .item_mono("License", "MIT")
        .dividers(true)
        .build(k)
}

/// `containers/keybind`: small keycaps.
fn keybind(_state: &GalleryState, k: &Kit) -> El {
    row()
        .gap(8.0)
        .child(Keybind::new(&["⌘", "K"]).build(k))
        .child(Keybind::new(&["Ctrl", "Shift", "P"]).build(k))
        .child(Keybind::new(&["g"]).keep_case().build(k))
}

/// `containers/rolling-text`: digits rolling on change.
fn rolling(state: &GalleryState, k: &Kit) -> El {
    col()
        .gap(8.0)
        .child(
            RollingText::new(
                "gallery-count",
                format!("Used {} tools", state.option_a as usize + 11),
            )
            .font(k.ty.ui_medium)
            .build(k),
        )
        .child(
            RollingText::new("gallery-seconds", format!("{:.0}s", state.size))
                .duration(0.36)
                .build(k),
        )
}

/// `containers/table`: a virtualised, sortable table.
fn table(state: &GalleryState, k: &Kit) -> El {
    let _ = state;
    Table::new(
        |s: &GalleryState| &s.table_state,
        |s: &mut GalleryState| &mut s.table_state,
        |_s: &GalleryState| ROWS.len(),
        |_s: &GalleryState, i| Cow::Borrowed(ROWS[i].0),
    )
    .column(
        TableColumn::new("name", "Name")
            .flex(2.0)
            .min(140.0)
            .sortable(),
    )
    .column(TableColumn::new("kind", "Kind").width(100.0).sortable())
    .column(
        TableColumn::new("size", "Size")
            .width(80.0)
            .align(Align::End)
            .sortable(),
    )
    .cell(|_s: &GalleryState, i, col| match col {
        "name" => Cell::text(ROWS[i].0),
        "kind" => Cell::text(ROWS[i].1),
        _ => Cell::text(format!("{}", ROWS[i].2)).mono(),
    })
    .zebra(true)
    .scroll_bar(true)
    .on_sort(|s: &mut GalleryState, _col, _dir: SortDir, _| s.sorts += 1)
    .build(state, k)
    .h(240.0)
}

/// Demo rows for the table.
const ROWS: &[(&str, &str, usize)] = &[
    ("README.md", "doc", 1240),
    ("Cargo.toml", "manifest", 820),
    ("main.rs", "rust", 4510),
    ("lib.rs", "rust", 9800),
    ("menu.rs", "rust", 5320),
    ("shell.rs", "rust", 9140),
];

/// The `Containers` group's scenes.
pub static SCENES: &[Scene] = &[
    Scene {
        id: "containers/card",
        title: "Card",
        group: GroupId::Containers,
        build: card,
    },
    Scene {
        id: "containers/badge",
        title: "Badge · Divider",
        group: GroupId::Containers,
        build: badge,
    },
    Scene {
        id: "containers/callout",
        title: "Callout",
        group: GroupId::Containers,
        build: callout,
    },
    Scene {
        id: "containers/accordion",
        title: "Accordion",
        group: GroupId::Containers,
        build: accordion,
    },
    Scene {
        id: "containers/collapsible",
        title: "Collapsible",
        group: GroupId::Containers,
        build: collapsible,
    },
    Scene {
        id: "containers/list",
        title: "List · ListItem",
        group: GroupId::Containers,
        build: list,
    },
    Scene {
        id: "containers/list-row",
        title: "ListRow",
        group: GroupId::Containers,
        build: list_row,
    },
    Scene {
        id: "containers/description-list",
        title: "DescriptionList",
        group: GroupId::Containers,
        build: description_list,
    },
    Scene {
        id: "containers/keybind",
        title: "Keybind",
        group: GroupId::Containers,
        build: keybind,
    },
    Scene {
        id: "containers/rolling-text",
        title: "RollingText",
        group: GroupId::Containers,
        build: rolling,
    },
    Scene {
        id: "containers/table",
        title: "Table",
        group: GroupId::Containers,
        build: table,
    },
];
