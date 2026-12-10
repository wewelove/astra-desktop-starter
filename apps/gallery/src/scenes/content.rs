//! Scenes for the `Content` group: rendered documents, code, diffs, trees,
//! charts, diagrams and zooming. All optional `rune-kit` features are enabled
//! for the gallery, so these scenes cover markdown, mermaid and math too.

use rune::{El, col, el, text};
use rune_kit::{
    BarChart, Case, CodeEditor, CodeView, FileNode, Kit, LineChart, LineNumberGutter, Markdown,
    Note, SortableItem, SortableList, Tree, diff::DiffView, markdown, notes,
};

use crate::gallery::GalleryState;
use crate::scene::{GroupId, Scene};

/// `content/markdown`: a document with headings, lists, tables and code.
fn markdown_scene(_state: &GalleryState, k: &Kit) -> El {
    let doc = "# Heading\n\nA **bold** paragraph with a [link](https://example.com).\n\n\
               - one\n- two\n\n| A | B |\n| - | - |\n| 1 | 2 |\n\n\
               ```rust\nfn main() { println!(\"hi\"); }\n```\n";
    Markdown::new(doc).selectable(true).build(k).w(560.0)
}

/// `content/markdown-find`: byte-range highlights from `markdown::find`.
fn markdown_find(_state: &GalleryState, k: &Kit) -> El {
    let src = "Rune UI has a **Rune** runtime and a Rune-kit component set.";
    let matches = markdown::find(src, "Rune", Case::Insensitive);
    Markdown::new(src).highlights(matches).build(k).w(560.0)
}

/// `content/notes`: structured communication blocks over Markdown.
fn notes(_state: &GalleryState, k: &Kit) -> El {
    let src = "```facts\n| Key | Value |\n| --- | --- |\n| Status | green |\n```\n\n\
               > [!note]\n> Remember to save first.\n";
    col()
        .gap(8.0)
        .child(Note::new(src).build(k))
        .child(notes::render_note(
            "note-inline",
            "```steps\n- [x] done\n- [ ] next\n```",
            k,
        ))
}

/// `content/code-editor`: an editable code buffer with a gutter.
fn code_editor(state: &GalleryState, k: &Kit) -> El {
    CodeEditor::new(&state.code)
        .language("rust")
        .line_numbers(true)
        .auto_indent(true)
        .on_edit(|s: &mut GalleryState| &mut s.code)
        .build(k)
        .h(200.0)
        .w(560.0)
}

/// `content/code-view`: a read-only code view with its own gutter.
fn code_view(_state: &GalleryState, k: &Kit) -> El {
    col()
        .gap(8.0)
        .child(
            CodeView::new("fn a() {}\nfn b() {}")
                .language("rust")
                .build(k),
        )
        .child(LineNumberGutter::new("fn a() {}\nfn b() {}").build(k))
}

/// `content/diff`: a virtualised diff of two short files.
fn diff_scene(state: &GalleryState, k: &Kit) -> El {
    DiffView::new(
        |s: &GalleryState| &s.diff_state,
        |s: &mut GalleryState| &mut s.diff_state,
    )
    .scroll_bar(true)
    .build(state, k)
    .h(240.0)
}

/// `content/tree`: a file tree built from paths.
fn tree(state: &GalleryState, k: &Kit) -> El {
    Tree::new(
        |s: &GalleryState| &s.tree_model,
        |s: &mut GalleryState| &mut s.tree_model,
        |node: &FileNode<()>| node.label(),
    )
    .scroll_bar(true)
    .build(state, k)
    .h(200.0)
}

/// `content/charts`: a bar chart and a multi-series line chart.
fn charts(_state: &GalleryState, k: &Kit) -> El {
    col()
        .gap(12.0)
        .items_start()
        .child(
            BarChart::new("gallery-bars")
                .label("Files by language")
                .bar("Rust", 412.0)
                .bar("TypeScript", 180.0)
                .bar("Markdown", 64.0)
                .horizontal()
                .build(k),
        )
        .child(
            LineChart::new("gallery-line")
                .label("CPU and memory")
                .labels(["Mon", "Tue", "Wed", "Thu"])
                .series("CPU", [12.0, 30.0, 22.0, 41.0])
                .series("Memory", [40.0, 42.0, 45.0, 44.0])
                .build(k),
        )
}

/// `content/mermaid`: a diagram rendered inside a Markdown fence.
fn mermaid(_state: &GalleryState, k: &Kit) -> El {
    let doc = "```mermaid\nflowchart TD\n  A[Start] --> B{Ready?}\n  B -->|yes| C[Go]\n  B -->|no| D[Wait]\n```\n";
    Markdown::new(doc).streaming(false).build(k).w(560.0)
}

/// `content/math`: a display equation rendered by the sandboxed worker.
fn math_scene(_state: &GalleryState, k: &Kit) -> El {
    let doc =
        "Euler's identity: $e^{i\\pi} + 1 = 0$.\n\n$$\n\\int_0^1 x^2\\,dx = \\frac{1}{3}\n$$\n";
    Markdown::new(doc).build(k).w(560.0)
}

/// `content/zoom-pan`: a zoomable canvas.
fn zoom_pan(state: &GalleryState, k: &Kit) -> El {
    let _ = k;
    rune_kit::Canvas::scaled(
        |s: &mut GalleryState| &mut s.zoom,
        [400.0, 300.0],
        |_scale| el().size(400.0, 300.0),
    )
    .min_scale(0.35)
    .label("Zoom canvas")
    .build(&state.zoom, [320.0, 220.0])
}

/// `content/sortable`: a keyboard- and pointer-sortable list.
fn sortable(_state: &GalleryState, k: &Kit) -> El {
    SortableList::<GalleryState>::new("gallery-sortable")
        .label("Tasks")
        .item(SortableItem::new("a", "Alpha", text("Alpha")))
        .item(SortableItem::new("b", "Bravo", text("Bravo")))
        .item(SortableItem::new("c", "Charlie", text("Charlie")))
        .build(k)
        .h(180.0)
}

/// The `Content` group's scenes.
pub static SCENES: &[Scene] = &[
    Scene {
        id: "content/markdown",
        title: "Markdown",
        group: GroupId::Content,
        build: markdown_scene,
    },
    Scene {
        id: "content/markdown-find",
        title: "markdown::find highlights",
        group: GroupId::Content,
        build: markdown_find,
    },
    Scene {
        id: "content/notes",
        title: "Note · render_note",
        group: GroupId::Content,
        build: notes,
    },
    Scene {
        id: "content/code-editor",
        title: "CodeEditor",
        group: GroupId::Content,
        build: code_editor,
    },
    Scene {
        id: "content/code-view",
        title: "CodeView · LineNumberGutter",
        group: GroupId::Content,
        build: code_view,
    },
    Scene {
        id: "content/diff",
        title: "DiffView · diff::parse",
        group: GroupId::Content,
        build: diff_scene,
    },
    Scene {
        id: "content/tree",
        title: "Tree · FileTree",
        group: GroupId::Content,
        build: tree,
    },
    Scene {
        id: "content/charts",
        title: "BarChart · LineChart",
        group: GroupId::Content,
        build: charts,
    },
    Scene {
        id: "content/mermaid",
        title: "Mermaid diagrams",
        group: GroupId::Content,
        build: mermaid,
    },
    Scene {
        id: "content/math",
        title: "Math",
        group: GroupId::Content,
        build: math_scene,
    },
    Scene {
        id: "content/zoom-pan",
        title: "ZoomPan · Canvas",
        group: GroupId::Content,
        build: zoom_pan,
    },
    Scene {
        id: "content/sortable",
        title: "SortableList",
        group: GroupId::Content,
        build: sortable,
    },
];
