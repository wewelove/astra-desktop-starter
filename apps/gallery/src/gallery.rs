//! Gallery state, shell layout and scene navigation.
//!
//! The gallery is its own app: a `Menubar` for its own actions, a `Sidebar` of
//! the gallery groups and a scrollable grid of the current group's scenes.
//! Scenes are plain functions `fn(&GalleryState, &Kit) -> El`, so the gallery
//! stays stateless apart from selection.
//!
//! The boot state reaches `AppSpec::init` (a plain `fn`, which cannot capture)
//! through a process-wide cell published before `App::new`.

use std::sync::Mutex;

use app_i18n::Messages;
use rune::{Cx, El, ScrollSpec, TextEdit, Tx, col, row, text};
use rune_kit::shell::{PaneState, Sidebar, SidebarRow, SidebarSection, SplitView, Toolbar};
use rune_kit::{
    ComboboxState, FileNode, FileTree, Kit, Menu, MenuItem, Menubar, MenubarMenu, SheetState,
    TableState, TreeModel, ZoomPan,
    diff::{self, DiffState},
};

use crate::scene::{GROUP_LABELS, GroupId};

/// Startup state published to `AppSpec::init`.
#[derive(Debug, Clone)]
pub struct BootState {
    /// Theme mode to start in.
    pub theme: app_theme::ThemeMode,
    /// Locale tag to start in.
    pub locale: String,
    /// Scene to open first (`"group/id"`).
    pub scene: Option<&'static str>,
}

static BOOT: Mutex<Option<BootState>> = Mutex::new(None);

/// Publishes the boot state for the next `App::new`.
pub fn publish_boot_state(state: BootState) {
    if let Ok(mut slot) = BOOT.lock() {
        *slot = Some(state);
    }
}

/// Consumes the published boot state.
pub fn take_boot_state() -> Option<BootState> {
    BOOT.lock().ok().and_then(|mut slot| slot.take())
}

/// State owned by the gallery.
pub struct GalleryState {
    /// Group shown in the sidebar.
    pub group: GroupId,
    /// Scene opened from the CLI, if any.
    pub scene: Option<&'static str>,
    /// Theme mode in effect (`System` follows the OS).
    pub theme: app_theme::ThemeMode,
    /// Locale tag for the gallery's own strings.
    pub locale: String,
    /// Whether the sidebar is open.
    pub sidebar: PaneState,
    /// Key of the gallery's own menu that is open.
    pub open_menu: Option<String>,
    /// Checkbox/switch demo state.
    pub option_a: bool,
    /// Indeterminate demo checkbox flag (always shown partial).
    pub option_b: bool,
    /// Radio demo selection.
    pub mode: String,
    /// Slider demo value.
    pub size: f32,
    /// Range slider demo handles.
    pub range_low: f32,
    pub range_high: f32,
    /// Text field demo buffers.
    pub name: TextEdit,
    pub password: TextEdit,
    pub notes: TextEdit,
    /// Table demo state (sort, selection, column widths).
    pub table_state: TableState,
    /// Number of sort actions fired by the table demo.
    pub sorts: usize,
    /// Combobox demo state.
    pub combo: ComboboxState,
    /// Bottom-sheet demo state.
    pub sheet: SheetState,
    /// SplitPane demo ratios.
    pub outer: f32,
    pub inner: f32,
    /// TabStrip demo active id.
    pub active_tab: String,
    /// Content demo states.
    pub code: TextEdit,
    pub tree_model: TreeModel<FileNode<()>>,
    pub diff_state: DiffState,
    pub zoom: ZoomPan,
}

impl Default for GalleryState {
    fn default() -> Self {
        Self {
            group: GroupId::Tokens,
            scene: None,
            theme: app_theme::ThemeMode::System,
            locale: "en-US".to_owned(),
            sidebar: PaneState::new(240.0),
            open_menu: None,
            option_a: true,
            option_b: true,
            mode: "dense".to_owned(),
            size: 40.0,
            range_low: 20.0,
            range_high: 80.0,
            name: TextEdit::new("Astra"),
            password: TextEdit::new(""),
            notes: TextEdit::new("Line one\nLine two"),
            table_state: TableState::new(),
            sorts: 0,
            combo: ComboboxState::default(),
            sheet: SheetState::default(),
            outer: 0.4,
            inner: 0.5,
            active_tab: "readme".to_owned(),
            code: TextEdit::new("fn main() {\n    println!(\"hello\");\n}"),
            tree_model: FileTree::new().build([
                ("src/main.rs", ()),
                ("src/lib.rs", ()),
                ("docs/README.md", ()),
            ]),
            diff_state: DiffState::new(diff::parse(
                "diff --git a/a.txt b/a.txt\n--- a/a.txt\n+++ b/a.txt\n@@ -1,3 +1,3 @@\n-old line\n+new line\n context\n",
            )),
            zoom: ZoomPan::new(),
        }
    }
}

impl GalleryState {
    /// Applies the boot state published by the CLI.
    pub fn apply_boot(&mut self, boot: &BootState) {
        self.theme = boot.theme;
        if !boot.locale.trim().is_empty() {
            self.locale = boot.locale.clone();
        }
        if let Some(id) = boot.scene {
            if let Some(group) = crate::scene::group_of(id) {
                self.group = group;
            }
            self.scene = Some(id);
        }
    }

    /// The kit for the current theme; `System` asks the OS appearance.
    pub fn kit(&self, cx: &Cx<GalleryState>) -> Kit {
        Kit::neutral(self.theme.is_dark(cx.system_dark()))
    }

    /// The scenes of the current group.
    pub fn scenes(&self) -> impl Iterator<Item = &'static crate::scene::Scene> {
        crate::scene::in_group(self.group)
    }
}

/// Builds the gallery view tree.
///
/// Keys are stable so headless tests can find every surface: `"gallery"`,
/// `"gallery-menubar"`, `"gallery-sidebar"`, `"gallery-nav-{group}"`,
/// `"gallery-heading"` and `"scene-{id}"`.
pub fn view(state: &GalleryState, cx: &mut Cx<GalleryState>) -> El {
    let k = state.kit(cx);
    let messages = Messages::for_locale_tag(&state.locale);

    let mut layer = Vec::new();
    let menubar = build_menubar(state, &k, &messages, &mut layer);

    let sidebar = Sidebar::new()
        .label(messages.sidebar_label())
        .header(text("Groups").font(k.ty.ui_medium).color(k.c.text_strong))
        .section(
            SidebarSection::new("Groups")
                .key("groups")
                .rows(GROUP_LABELS.iter().map(|(group, label)| {
                    let selected = *group == state.group;
                    SidebarRow::new(*label)
                        .selected(selected)
                        .on_select({
                            let group = *group;
                            move |s: &mut GalleryState, _: &mut Tx| {
                                s.group = group;
                                s.scene = None;
                            }
                        })
                        .build(&k)
                        .key(format!("gallery-nav-{}", group.as_str()))
                })),
        )
        .build(&k);

    let heading = text(format!(
        "{}  ·  {} scenes",
        state.group.as_str(),
        state.scenes().count()
    ))
    .key("gallery-heading")
    .font(k.ty.body_medium)
    .color(k.c.text_strong);

    let grid = col()
        .key("gallery-grid")
        .w_full()
        .gap(16.0)
        .padding(16.0)
        .children(state.scenes().map(|scene| {
            let body = (scene.build)(state, &k);
            scene_card(&k, scene, body)
        }));

    let content = col()
        .key("gallery-content")
        .role("main")
        .grow(1.0)
        .min_h(0.0)
        .gap(8.0)
        .child(heading)
        .child(
            col()
                .key("gallery-scroll")
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .child(grid),
        );

    let toolbar = Toolbar::new().title("Astra Gallery").trailing(
        text(match state.theme {
            app_theme::ThemeMode::System => "system",
            app_theme::ThemeMode::Light => "light",
            app_theme::ThemeMode::Dark => "dark",
        })
        .font(k.ty.small)
        .color(k.c.text_muted),
    );

    let shell = SplitView::new(content)
        .sidebar(
            &state.sidebar,
            |s: &mut GalleryState| &mut s.sidebar,
            sidebar,
        )
        .toolbar(toolbar)
        .build(&k);

    let root = col()
        .key("gallery")
        .w_full()
        .h_full()
        .fill(k.c.bg_base)
        .child(
            row()
                .key("gallery-menubar-row")
                .h(32.0)
                .px(8.0)
                .center_y()
                .fill(k.c.surface_base)
                .child(menubar),
        )
        .child(shell);

    rune_headless::root(root, layer)
}

/// One scene: a titled card holding the component's element.
fn scene_card(k: &Kit, scene: &crate::scene::Scene, body: El) -> El {
    col()
        .key(format!("scene-{}", scene.id))
        .role("group")
        .label(scene.title)
        .w_full()
        .gap(8.0)
        .padding(12.0)
        .radius(k.radius.md)
        .fill(k.c.surface_base)
        .border(1.0, k.c.border_weak)
        .child(
            text(scene.title)
                .font(k.ty.small_medium)
                .color(k.c.text_muted),
        )
        .child(body)
}

/// Builds the gallery's own menu bar (Theme and Language).
fn build_menubar(state: &GalleryState, k: &Kit, messages: &Messages, layer: &mut Vec<El>) -> El {
    let theme = ["System", "Light", "Dark"].into_iter().fold(
        Menu::new("theme").label(messages.theme_label("Theme")),
        |m, key| {
            let mode = app_theme::ThemeMode::from(key);
            m.item(
                MenuItem::new(messages.theme_label(key))
                    .key(format!("gallery-theme-{}", key.to_ascii_lowercase()))
                    .checked(state.theme == mode)
                    .on_select(move |s: &mut GalleryState| s.theme = mode),
            )
        },
    );
    let language =
        ["en-US", "zh-CN"]
            .into_iter()
            .fold(Menu::new("language").label("Language"), |m, tag| {
                m.item(
                    MenuItem::new(tag)
                        .key(format!("gallery-lang-{tag}"))
                        .checked(state.locale == tag)
                        .on_select(move |s: &mut GalleryState| s.locale = tag.to_owned()),
                )
            });

    Menubar::new("gallery-menubar")
        .label(messages.toolbar_label())
        .open(state.open_menu.as_deref())
        .on_open_change(|s: &mut GalleryState, open| s.open_menu = open.map(str::to_owned))
        .menu(MenubarMenu::new(messages.theme_label("Theme"), theme))
        .menu(MenubarMenu::new("Language", language))
        .build(k, layer)
}
