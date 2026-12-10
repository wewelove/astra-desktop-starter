//! Scenes for the `Shell` group: app frame, panes, sidebars and tabs.

use rune::{El, el, text};
use rune_kit::Kit;
use rune_kit::shell::{
    Dock, DockAxis, DockLayout, DockNode, NavigationStackState, Page, Reorder, ReorderLanding,
    Sidebar, SidebarRow, SidebarSection, SidebarToggle, SplitAxis, SplitPane, SplitView, TabItem,
    TabOrientation, TabStrip, Toolbar, WindowTitlebar,
};

use crate::gallery::GalleryState;
use crate::scene::{GroupId, Scene};

/// `shell/split-pane`: a nestable two-pane split.
fn split_pane(state: &GalleryState, k: &Kit) -> El {
    let right = SplitPane::vertical(state.inner, el().key("b"), el().key("c"))
        .key("gallery-right-split")
        .min_sizes(60.0, 60.0)
        .label("Resize top and bottom panes")
        .on_change(|s: &mut GalleryState, r| s.inner = r)
        .build(k);
    SplitPane::new(SplitAxis::Horizontal, state.outer, el().key("a"), right)
        .key("gallery-root-split")
        .min_sizes(120.0, 160.0)
        .tab_stop(true)
        .label("Resize left and right panes")
        .on_change(|s: &mut GalleryState, r| s.outer = r)
        .build(k)
        .h(260.0)
}

/// `shell/sidebar`: a source-list sidebar with rows and status.
fn sidebar(_state: &GalleryState, k: &Kit) -> El {
    Sidebar::new()
        .label("Workspace")
        .header(
            text("Workspace")
                .font(k.ty.ui_medium)
                .color(k.c.text_strong),
        )
        .section(
            SidebarSection::new("Today")
                .collapsed(false)
                .row(SidebarRow::new("Inbox").selected(true).badge("3").build(k))
                .row(SidebarRow::new("Drafts").detail("12").build(k)),
        )
        .section(
            SidebarSection::new("Archive")
                .collapsed(true)
                .row(SidebarRow::new("Older").build(k)),
        )
        .build(k)
        .w(220.0)
}

/// `shell/reorder`: a `Reorder` config shown as text (gesture needs a live list).
fn reorder(_state: &GalleryState, k: &Kit) -> El {
    let _r = Reorder::new().gap(2.0).landing(ReorderLanding::HalfRow);
    col_text(
        k,
        &[
            "Reorder: gap 2 pt, HalfRow landing",
            "Dragging a sidebar row reorders it with live accessibility announcements.",
        ],
    )
}

/// `shell/tab-strip`: horizontal tabs with close buttons.
fn tab_strip(state: &GalleryState, k: &Kit) -> El {
    TabStrip::new("gallery-tabs", TabOrientation::Horizontal)
        .tabs([
            TabItem::new("readme", "README.md"),
            TabItem::new("lib", "lib.rs").closable(true),
            TabItem::new("docs", "Architecture").closable(true),
        ])
        .active(Some(state.active_tab.as_str()))
        .on_select(|s: &mut GalleryState, id, _| s.active_tab = id.to_owned())
        .on_close(|_s: &mut GalleryState, _id, _| {})
        .build(k)
}

/// `shell/titlebar`: a titlebar band with a leading button.
fn titlebar(_state: &GalleryState, k: &Kit) -> El {
    WindowTitlebar::from_insets(rune::ChromeInsets::default())
        .title("Astra Gallery")
        .leading(
            rune_kit::IconButton::new(k.glyph.chevron_down)
                .label("Menu")
                .build(k),
        )
        .build(k)
}

/// `shell/toolbar`: leading / title / trailing slots.
fn toolbar(_state: &GalleryState, k: &Kit) -> El {
    Toolbar::new()
        .title("Documents")
        .trailing(rune_kit::Button::new("New").build(k))
        .build(k)
}

/// `shell/split-view`: the whole app frame with a sidebar.
fn split_view(state: &GalleryState, k: &Kit) -> El {
    let sidebar = Sidebar::new()
        .section(
            SidebarSection::new("Files").row(SidebarRow::new("README.md").selected(true).build(k)),
        )
        .build(k);
    SplitView::new(text("Main content"))
        .sidebar(
            &state.sidebar,
            |s: &mut GalleryState| &mut s.sidebar,
            sidebar,
        )
        .toolbar(Toolbar::new().title("Gallery shell"))
        .sidebar_toggle(SidebarToggle::new())
        .build(k)
        .h(300.0)
}

/// `shell/page`: a full-window settings-style page.
fn page(_state: &GalleryState, k: &Kit) -> El {
    Page::new(text("Preferences"))
        .title("Settings")
        .trailing(rune_kit::Button::new("Done").build(k))
        .build(k)
}

/// `shell/dock`: a `DockLayout` rendered with the dock component.
fn dock(_state: &GalleryState, k: &Kit) -> El {
    let layout = DockLayout::from_root(Some(DockNode::Split {
        axis: DockAxis::Horizontal,
        ratio: 0.4,
        first: Box::new(DockNode::Leaf("left")),
        second: Box::new(DockNode::Leaf("right")),
    }));
    Dock::new(&layout, |id: &&str| text(*id))
        .key("gallery-dock")
        .build(k)
        .h(220.0)
}

/// `shell/navigation-stack`: a page stack (state shown as text; gestures need a runtime).
fn navigation_stack(_state: &GalleryState, k: &Kit) -> El {
    let stack = NavigationStackState::new("root");
    col_text(
        k,
        &[
            &format!("Navigation stack depth = {}", stack.depth()),
            "Push/pop with NavigationStackState; NavigationStack draws the bar and swipe transitions.",
        ],
    )
}

/// A short column of muted text lines.
fn col_text(k: &Kit, lines: &[&str]) -> El {
    rune::col().gap(4.0).children(
        lines
            .iter()
            .map(|line| text(*line).font(k.ty.text_xsmall).color(k.c.text_muted)),
    )
}

/// The `Shell` group's scenes.
pub static SCENES: &[Scene] = &[
    Scene {
        id: "shell/split-pane",
        title: "SplitPane",
        group: GroupId::Shell,
        build: split_pane,
    },
    Scene {
        id: "shell/sidebar",
        title: "Sidebar · SidebarRow",
        group: GroupId::Shell,
        build: sidebar,
    },
    Scene {
        id: "shell/reorder",
        title: "Reorder",
        group: GroupId::Shell,
        build: reorder,
    },
    Scene {
        id: "shell/tab-strip",
        title: "TabStrip · TabItem",
        group: GroupId::Shell,
        build: tab_strip,
    },
    Scene {
        id: "shell/titlebar",
        title: "WindowTitlebar",
        group: GroupId::Shell,
        build: titlebar,
    },
    Scene {
        id: "shell/toolbar",
        title: "Toolbar",
        group: GroupId::Shell,
        build: toolbar,
    },
    Scene {
        id: "shell/split-view",
        title: "SplitView",
        group: GroupId::Shell,
        build: split_view,
    },
    Scene {
        id: "shell/page",
        title: "Page",
        group: GroupId::Shell,
        build: page,
    },
    Scene {
        id: "shell/dock",
        title: "Dock · DockLayout",
        group: GroupId::Shell,
        build: dock,
    },
    Scene {
        id: "shell/navigation-stack",
        title: "NavigationStack",
        group: GroupId::Shell,
        build: navigation_stack,
    },
];
