//! Scenes for the `Controls` group: buttons, inputs and pickers.
//!
//! Every scene keeps its state in [`GalleryState`] so picking a value in one
//! scene (and moving between groups) keeps what the user chose.

use rune::{El, col, row};
use rune_kit::{
    Button, ButtonVariant, Checkbox, ControlSize, Field, IconButton, IconButtonVariant, Kit, Link,
    RadioGroup, RadioItem, RangeHandle, RangeSlider, SegmentedControl, Slider, Switch, TextArea,
    TextInput, glyphs,
};

use crate::gallery::GalleryState;
use crate::scene::{GroupId, Scene};

/// `controls/button`: every `ButtonVariant` and `ControlSize`.
fn button(_state: &GalleryState, k: &Kit) -> El {
    let variants = [
        ("Neutral", ButtonVariant::Neutral),
        ("Outline", ButtonVariant::Outline),
        ("Contrast", ButtonVariant::Contrast),
        ("Submit", ButtonVariant::Submit),
        ("Danger", ButtonVariant::Danger),
        ("Warning", ButtonVariant::Warning),
        ("Ghost", ButtonVariant::Ghost),
        ("Muted", ButtonVariant::GhostMuted),
        ("Faint", ButtonVariant::GhostFaint),
        ("Loading", ButtonVariant::Loading),
    ];
    let sizes = [
        ("Mini", ControlSize::Mini),
        ("Small", ControlSize::Small),
        ("Regular", ControlSize::Regular),
        ("Large", ControlSize::Large),
        ("XL", ControlSize::ExtraLarge),
    ];
    col()
        .gap(10.0)
        .items_start()
        .child(
            row().gap(8.0).flex_wrap().children(
                variants
                    .into_iter()
                    .map(|(label, v)| Button::new(label).variant(v).build(k)),
            ),
        )
        .child(
            row().gap(8.0).flex_wrap().children(
                sizes
                    .into_iter()
                    .map(|(label, s)| Button::new(label).control_size(s).build(k)),
            ),
        )
        .child(
            row()
                .gap(8.0)
                .flex_wrap()
                .child(
                    Button::new("Save")
                        .icon(&glyphs::CHECK)
                        .shortcut("cmd+s")
                        .show_shortcut()
                        .build(k),
                )
                .child(Button::new("Disabled").disabled(true).build(k))
                .child(Button::new("Rolling").rolling("demo-rolling").build(k)),
        )
}

/// `controls/icon-button`: variants and custom icons.
fn icon_button(_state: &GalleryState, k: &Kit) -> El {
    row()
        .gap(8.0)
        .center_y()
        .child(
            IconButton::new(&glyphs::PLUS)
                .label("Add")
                .help("Add an item")
                .build(k),
        )
        .child(
            IconButton::new(k.glyph.close)
                .variant(IconButtonVariant::Danger)
                .label("Close")
                .build(k),
        )
        .child(
            IconButton::new(k.glyph.copy)
                .variant(IconButtonVariant::Ghost)
                .label("Copy")
                .build(k),
        )
        .child(
            IconButton::new(k.glyph.search)
                .control_size(ControlSize::Large)
                .label("Search")
                .build(k),
        )
}

/// `controls/checkbox`: two-state, indeterminate and described checkboxes.
fn checkbox(state: &GalleryState, k: &Kit) -> El {
    col()
        .gap(6.0)
        .child(
            Checkbox::new(state.option_a)
                .label("Enabled")
                .description("A described checkbox")
                .on_toggle(|s: &mut GalleryState| s.option_a = !s.option_a)
                .build(k),
        )
        .child(
            Checkbox::new(state.option_b)
                .label("Partial")
                .indeterminate(true)
                .build(k),
        )
        .child(
            Checkbox::new(false)
                .label("Disabled")
                .disabled(true)
                .build(k),
        )
}

/// `controls/switch`: compact, web, standard and flat looks.
fn switch(state: &GalleryState, k: &Kit) -> El {
    col()
        .gap(6.0)
        .child(
            Switch::new(state.option_a)
                .label("Compact")
                .on_toggle(|s: &mut GalleryState| s.option_a = !s.option_a)
                .build(k),
        )
        .child(Switch::new(true).label("Web").web().build(k))
        .child(Switch::new(true).label("Standard").standard().build(k))
        .child(Switch::new(false).label("Flat").flat().build(k))
}

/// `controls/radio`: a `RadioGroup` of `RadioItem`s.
fn radio(state: &GalleryState, k: &Kit) -> El {
    RadioGroup::new()
        .label("Density")
        .item(
            RadioItem::new("Dense", state.mode == "dense")
                .on_select(|s: &mut GalleryState| s.mode = "dense".to_owned()),
        )
        .item(
            RadioItem::new("Comfortable", state.mode == "comfortable")
                .description("More space between rows")
                .on_select(|s: &mut GalleryState| s.mode = "comfortable".to_owned()),
        )
        .build(k)
}

/// `controls/segmented`: labels, icons, badges and tab semantics.
fn segmented(_state: &GalleryState, k: &Kit) -> El {
    col()
        .gap(8.0)
        .items_start()
        .child(
            SegmentedControl::new(&["List", "Code"], Some(0))
                .label("View mode")
                .icon(0, &glyphs::CHECK)
                .build(k),
        )
        .child(
            SegmentedControl::new(&["Comments", "Checks"], Some(0))
                .trailing(0, rune_kit::Badge::new("3").build(k))
                .help(0, "Review comments")
                .build(k),
        )
        .child(
            SegmentedControl::new(&["General", "Network"], Some(1))
                .as_tabs()
                .fit()
                .build(k),
        )
}

/// `controls/slider`: single value, knobless and mixed.
fn slider(state: &GalleryState, k: &Kit) -> El {
    col()
        .gap(8.0)
        .items_start()
        .child(
            Slider::new("gallery-size", state.size)
                .range(0.0..=100.0)
                .step(1.0)
                .label("Size")
                .value_text(format!("{:.0}", state.size))
                .on_change(|s: &mut GalleryState, v, _| s.size = v)
                .width(260.0)
                .build(k),
        )
        .child(
            Slider::new("gallery-scrub", state.size)
                .range(0.0..=100.0)
                .knobless()
                .label("Scrub")
                .on_change(|s: &mut GalleryState, v, _| s.size = v)
                .width(260.0)
                .build(k),
        )
        .child(
            Slider::new("gallery-mixed", 0.5)
                .mixed(true)
                .label("Mixed selection")
                .width(260.0)
                .build(k),
        )
}

/// `controls/range-slider`: a two-handle range.
fn range_slider(state: &GalleryState, k: &Kit) -> El {
    RangeSlider::new("gallery-clip", state.range_low, state.range_high)
        .range(0.0..=100.0)
        .step(1.0)
        .min_gap(1.0)
        .label("Clip")
        .low_label("Low clip")
        .high_label("High clip")
        .low_value_text(format!("{:.0}%", state.range_low))
        .high_value_text(format!("{:.0}%", state.range_high))
        .on_change(|s: &mut GalleryState, handle, v, _| match handle {
            RangeHandle::Low => s.range_low = v,
            RangeHandle::High => s.range_high = v,
        })
        .width(260.0)
        .build(k)
}

/// `controls/text-input`: placeholder, clear button, validation and read-only.
fn text_input(state: &GalleryState, k: &Kit) -> El {
    col()
        .gap(8.0)
        .items_start()
        .child(
            TextInput::new(&state.name)
                .label("Name")
                .placeholder("Type a name")
                .width(Some(280.0))
                .on_edit(|s: &mut GalleryState| &mut s.name)
                .build(k),
        )
        .child(
            TextInput::new(&state.name)
                .label("Invalid")
                .invalid(true)
                .clear_button()
                .width(Some(280.0))
                .on_edit(|s: &mut GalleryState| &mut s.name)
                .build(k),
        )
        .child(
            TextInput::new(&state.name)
                .label("Read only")
                .read_only(true)
                .width(Some(280.0))
                .build(k),
        )
}

/// `controls/text-area`: a multi-line field.
fn text_area(state: &GalleryState, k: &Kit) -> El {
    TextArea::new(&state.notes)
        .label("Notes")
        .placeholder("Notes")
        .rows(4)
        .scroll_bar(true)
        .on_edit(|s: &mut GalleryState| &mut s.notes)
        .build(k)
}

/// `controls/field`: label, help text, prefix, suffix and error.
fn field(state: &GalleryState, k: &Kit) -> El {
    col()
        .gap(10.0)
        .child(
            Field::new()
                .label("Host")
                .info()
                .prefix("Hostname or IP of the remote server.")
                .control(
                    TextInput::new(&state.name)
                        .label("Host")
                        .placeholder("api.example.com")
                        .width(None)
                        .on_edit(|s: &mut GalleryState| &mut s.name)
                        .build(k),
                )
                .build(k),
        )
        .child(
            Field::new()
                .label("Password")
                .control(
                    TextInput::new(&state.password)
                        .label("Password")
                        .secure()
                        .invalid(true)
                        .width(None)
                        .on_edit(|s: &mut GalleryState| &mut s.password)
                        .build(k),
                )
                .suffix("Stored in your system keychain.")
                .error("Password is required")
                .build(k),
        )
}

/// `controls/link`: variants, underline and icons.
fn link(_state: &GalleryState, k: &Kit) -> El {
    col()
        .gap(4.0)
        .child(
            Link::new("See all")
                .trailing_icon(&glyphs::ARROW_RIGHT)
                .build(k),
        )
        .child(
            Link::new("External docs")
                .href("https://example.com/docs")
                .build(k),
        )
        .child(Link::new("With icon").leading_icon(&glyphs::INFO).build(k))
}

/// `controls/copy-button`: copies through the app's clipboard.
fn copy_button(_state: &GalleryState, k: &Kit) -> El {
    row()
        .gap(8.0)
        .center_y()
        .child(rune_kit::CopyButton::new("192.0.2.1").build(k))
        .child(
            rune_kit::CopyButton::new("npm install astra")
                .show_label(true)
                .label("Copy command")
                .copied_label("Copied")
                .build(k),
        )
}

/// The `Controls` group's scenes.
pub static SCENES: &[Scene] = &[
    Scene {
        id: "controls/button",
        title: "Button · variants and sizes",
        group: GroupId::Controls,
        build: button,
    },
    Scene {
        id: "controls/icon-button",
        title: "IconButton",
        group: GroupId::Controls,
        build: icon_button,
    },
    Scene {
        id: "controls/checkbox",
        title: "Checkbox",
        group: GroupId::Controls,
        build: checkbox,
    },
    Scene {
        id: "controls/switch",
        title: "Switch",
        group: GroupId::Controls,
        build: switch,
    },
    Scene {
        id: "controls/radio",
        title: "RadioGroup",
        group: GroupId::Controls,
        build: radio,
    },
    Scene {
        id: "controls/segmented",
        title: "SegmentedControl",
        group: GroupId::Controls,
        build: segmented,
    },
    Scene {
        id: "controls/slider",
        title: "Slider",
        group: GroupId::Controls,
        build: slider,
    },
    Scene {
        id: "controls/range-slider",
        title: "RangeSlider",
        group: GroupId::Controls,
        build: range_slider,
    },
    Scene {
        id: "controls/text-input",
        title: "TextInput",
        group: GroupId::Controls,
        build: text_input,
    },
    Scene {
        id: "controls/text-area",
        title: "TextArea",
        group: GroupId::Controls,
        build: text_area,
    },
    Scene {
        id: "controls/field",
        title: "Field",
        group: GroupId::Controls,
        build: field,
    },
    Scene {
        id: "controls/link",
        title: "Link",
        group: GroupId::Controls,
        build: link,
    },
    Scene {
        id: "controls/copy-button",
        title: "CopyButton",
        group: GroupId::Controls,
        build: copy_button,
    },
];
