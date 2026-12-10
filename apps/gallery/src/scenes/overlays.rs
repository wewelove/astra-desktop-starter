//! Scenes for the `Overlays` group: menus, popovers, dialogs, toasts.
//!
//! Overlays return a trigger in place and push their surface into a `layer`
//! that the view mounts at the root with `rune_headless::root`. These scenes
//! share one `layer` through [`GalleryState`], so the gallery view can mount
//! every open surface.

use rune::{El, col, row, text};
use rune_kit::{
    Button, Combobox, ComboboxOption, Dialog, HoverCard, Kit, Menu, MenuItem, Menubar, MenubarMenu,
    PopupItem, PopupList, Select, SelectOption, Toast, ToastRegion,
};

use crate::gallery::GalleryState;
use crate::scene::{GroupId, Scene};

/// `overlays/menu`: a regular dropdown menu with checkbox and danger items.
fn menu(state: &GalleryState, k: &Kit) -> El {
    let mut layer = Vec::new();
    let trigger = Menu::new("gallery-menu")
        .label("Actions")
        .item(MenuItem::new("New").shortcut("cmd+n").key("new"))
        .item(
            MenuItem::new("Sidebar")
                .checked(state.option_a)
                .key("sidebar"),
        )
        .separator()
        .item(MenuItem::new("Delete").danger(true).key("delete"))
        .build(k, &mut layer);
    layer.push(trigger);
    col().gap(4.0).children(layer)
}

/// `overlays/menubar`: a coordinated horizontal menu bar.
fn menubar(state: &GalleryState, k: &Kit) -> El {
    let mut layer = Vec::new();
    let bar = Menubar::new("gallery-scene-menubar")
        .label("Scene menu bar")
        .open(state.open_menu.as_deref())
        .on_open_change(|s: &mut GalleryState, open| s.open_menu = open.map(str::to_owned))
        .menu(MenubarMenu::new(
            "File",
            Menu::new("file")
                .item(MenuItem::new("Open"))
                .item(MenuItem::new("Save")),
        ))
        .menu(MenubarMenu::new(
            "Edit",
            Menu::new("edit")
                .item(MenuItem::new("Undo"))
                .item(MenuItem::new("Redo")),
        ))
        .menu(MenubarMenu::placeholder("help", "Help").help("Coming soon"))
        .build(k, &mut layer);
    col().gap(4.0).child(bar).children(layer)
}

/// `overlays/context-menu`: a right-click menu bound to a target element.
fn context_menu(_state: &GalleryState, k: &Kit) -> El {
    let mut layer = Vec::new();
    let target = el_with_key("context-target", "Right-click this row");
    let menu = rune_kit::context_menu("context-demo", target, None)
        .item(MenuItem::new("Rename"))
        .item(MenuItem::new("Duplicate"))
        .separator()
        .item(MenuItem::new("Delete").danger(true))
        .build(k, &mut layer);
    col().gap(4.0).child(menu).children(layer)
}

/// `overlays/popover`: an anchored surface with a title.
fn popover(state: &GalleryState, k: &Kit) -> El {
    let mut layer = Vec::new();
    let trigger = rune_kit::Popover::new("gallery-popover")
        .trigger(Button::new("Share").build(k))
        .title("Share")
        .description("Copy this link to share the gallery.")
        .child(text("https://example.com/gallery"))
        .open(state.option_a)
        .on_close(|s: &mut GalleryState| s.option_a = false)
        .build(k, &mut layer);
    col().gap(4.0).child(trigger).children(layer)
}

/// `overlays/tooltip`: a hover tip bound to a button.
fn tooltip(state: &GalleryState, k: &Kit) -> El {
    let mut layer = Vec::new();
    let trigger = rune_kit::Tooltip::new("gallery-tooltip")
        .trigger(Button::new("Save").build(k))
        .text(k, "Save changes")
        .open(state.option_a)
        .build(k, &mut layer);
    col().gap(4.0).child(trigger).children(layer)
}

/// `overlays/hover-card`: a rich preview card.
fn hover_card(state: &GalleryState, k: &Kit) -> El {
    let mut layer = Vec::new();
    let trigger = HoverCard::new("gallery-hover")
        .trigger(Button::new("Preview").build(k))
        .gutter(8.0)
        .child(
            col()
                .gap(4.0)
                .child(text("Preview title"))
                .child(text("A short preview body.")),
        )
        .open(state.option_a)
        .on_hover(|s: &mut GalleryState, over| s.option_a = over)
        .build(k, &mut layer);
    col().gap(4.0).child(trigger).children(layer)
}

/// `overlays/popup-list`: an anchored popup listbox.
fn popup_list(state: &GalleryState, k: &Kit) -> El {
    let mut layer = Vec::new();
    let list = PopupList::<GalleryState>::new("gallery-mentions", "mention-trigger")
        .label("Mentions")
        .items([
            PopupItem::new("alice", "@alice"),
            PopupItem::new("bob", "@bob").description("Bob Chen"),
        ])
        .open(state.option_a)
        .on_close(|s: &mut GalleryState| s.option_a = false);
    list.build(k, &mut layer);
    col()
        .gap(4.0)
        .child(el_with_key(
            "mention-trigger",
            "Click to open the popup list",
        ))
        .children(layer)
}

/// `overlays/dialog`: a modal dialog with a button to open it.
fn dialog(state: &GalleryState, k: &Kit) -> El {
    let mut layer = Vec::new();
    Dialog::new("gallery-dialog", "Settings")
        .open(state.option_a)
        .description("All changes are stored locally.")
        .footer(
            row().gap(8.0).child(
                Button::new("Close")
                    .on_press(|s: &mut GalleryState| s.option_a = false)
                    .build(k),
            ),
        )
        .on_close(|s: &mut GalleryState| s.option_a = false)
        .build(k, &mut layer);
    col()
        .gap(4.0)
        .child(
            Button::new("Open dialog")
                .on_press(|s: &mut GalleryState| s.option_a = true)
                .build(k),
        )
        .children(layer)
}

/// `overlays/sheet`: a bottom sheet in a card (it needs a live `Cx` to build).
fn sheet(_state: &GalleryState, k: &Kit) -> El {
    col()
        .gap(4.0)
        .child(
            text("Sheet (needs a live Cx)")
                .font(k.ty.text_xsmall)
                .color(k.c.text_muted),
        )
        .child(
            Button::new("Sheet")
                .on_press(|s: &mut GalleryState| {
                    let _ = s.sheet.open();
                })
                .disabled(true)
                .build(k),
        )
}

/// `overlays/select`: an inline select trigger.
fn select(state: &GalleryState, k: &Kit) -> El {
    let mut layer = Vec::new();
    let options = [
        SelectOption::new("pool-a", "Fast").detail("Pool A"),
        SelectOption::new("pool-b", "Fast").detail("Pool B"),
    ];
    let trigger = Select::options("gallery-select", &options)
        .label("Storage")
        .current(Some(state.mode.as_str()))
        .open(state.option_a)
        .on_toggle(|s: &mut GalleryState| s.option_a = true)
        .on_close(|s: &mut GalleryState| s.option_a = false)
        .on_choose(|s: &mut GalleryState, id, _| s.mode = id.to_owned())
        .build(k, &mut layer);
    col().gap(4.0).child(trigger).children(layer)
}

/// `overlays/combobox`: a searchable select.
fn combobox(state: &GalleryState, k: &Kit) -> El {
    let mut layer = Vec::new();
    let options = [
        ComboboxOption {
            id: "rust".to_owned(),
            label: "Rust".to_owned(),
            detail: "Systems language".to_owned(),
            disabled: false,
        },
        ComboboxOption {
            id: "typescript".to_owned(),
            label: "TypeScript".to_owned(),
            detail: "Web language".to_owned(),
            disabled: false,
        },
    ];
    let trigger = Combobox::new(
        "gallery-combobox",
        &state.combo,
        &options,
        |s: &mut GalleryState| &mut s.combo,
    )
    .label("Language")
    .placeholder("Choose a language")
    .on_choose(|s: &mut GalleryState, id, _| s.mode = id.to_owned())
    .build(k, &mut layer);
    col().gap(4.0).child(trigger).children(layer)
}

/// `overlays/toast`: a pinned toast region.
fn toast(_state: &GalleryState, k: &Kit) -> El {
    ToastRegion::new()
        .pin(None, None, Some(16.0), Some(16.0))
        .gap(8.0)
        .toast(
            Toast::new("gallery-toast", "Saved")
                .description("All changes are on disk.")
                .closable()
                .build(k),
        )
        .build(k)
}

/// A keyed, non-interactive row used as an overlay anchor in these scenes.
fn el_with_key(key: &str, label: &str) -> El {
    rune::el()
        .key(key)
        .h(28.0)
        .px(8.0)
        .center_y()
        .child(text(label))
}

/// The `Overlays` group's scenes.
pub static SCENES: &[Scene] = &[
    Scene {
        id: "overlays/menu",
        title: "Menu · MenuItem",
        group: GroupId::Overlays,
        build: menu,
    },
    Scene {
        id: "overlays/menubar",
        title: "Menubar",
        group: GroupId::Overlays,
        build: menubar,
    },
    Scene {
        id: "overlays/context-menu",
        title: "context_menu",
        group: GroupId::Overlays,
        build: context_menu,
    },
    Scene {
        id: "overlays/popover",
        title: "Popover",
        group: GroupId::Overlays,
        build: popover,
    },
    Scene {
        id: "overlays/tooltip",
        title: "Tooltip",
        group: GroupId::Overlays,
        build: tooltip,
    },
    Scene {
        id: "overlays/hover-card",
        title: "HoverCard",
        group: GroupId::Overlays,
        build: hover_card,
    },
    Scene {
        id: "overlays/popup-list",
        title: "PopupList",
        group: GroupId::Overlays,
        build: popup_list,
    },
    Scene {
        id: "overlays/dialog",
        title: "Dialog",
        group: GroupId::Overlays,
        build: dialog,
    },
    Scene {
        id: "overlays/sheet",
        title: "Sheet",
        group: GroupId::Overlays,
        build: sheet,
    },
    Scene {
        id: "overlays/select",
        title: "Select",
        group: GroupId::Overlays,
        build: select,
    },
    Scene {
        id: "overlays/combobox",
        title: "Combobox",
        group: GroupId::Overlays,
        build: combobox,
    },
    Scene {
        id: "overlays/toast",
        title: "Toast · ToastRegion",
        group: GroupId::Overlays,
        build: toast,
    },
];
