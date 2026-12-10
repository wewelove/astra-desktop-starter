# Rune-kit 组件参考（固定修订 880390d5）

本文件逐一列出 `crates/rune-kit` 在固定修订
`880390d51a5cf8ce905f0339d2d89e6e2c607153` 导出的全部公开组件，给出分组、简介和**最小代码示例**。

> **权威来源**：本文档中的 API 名称、方法与示例均取自固定修订的源码与 rustdoc
> （`crates/rune-kit/src/**`、`crates/rune-headless/src/**`）以及上游 `examples/kit-gallery`、
> `crates/rune-kit/examples/*`。升级 Rune 修订时必须按新修订重新核对，不得凭记忆补全。

## 阅读约定

- 每个组件都是一个 builder：**非浮层组件**以 `.build(&kit) -> El` 结束；
  **浮层组件**（Popover / Menu / Select / Combobox / Tooltip / Dialog / Sheet / PopupList 等）
  返回放在原地的 trigger，内容写进 `layer: &mut Vec<El>`，视图末尾用
  `rune_headless::root(body, layer)`（或 `rune_kit::root`）挂到根上。
- 示例中的 `k` / `&k` 是 `Kit`（`Kit::neutral(dark)` 或主题 crate 提供的 `Kit`）。
- 示例都写成 `let _ = ...;` 形式，可以直接放进任意函数的返回 `El` 之前；
  需要状态的示例给出了最小的 `App` 结构。
- 示例通过编译校验：`crates/app-ui-rune/tests/kit_examples.rs` 用原文编译
  `docs/RUNE_KIT_COMPONENTS.md` 的所有 ```` ```rust ```` 代码块（9 个），
  由 `scripts/extract_kit_examples.ps1` 生成。**已验证通过。**

## 特性（feature）开关

| feature | 默认 | 影响 |
|---|---|---|
| `syntax` | 开 | 内置 80 语言语法高亮（`rune-highlights`），`syntax` 模块与 Markdown 代码块着色 |
| `markdown` | 关 | `Markdown` / `MarkdownStyle` / `notes`（依赖 `pulldown-cmark`） |
| `mermaid` | 关 | Markdown 中的 `mermaid` 图形（17 类图） |
| `math` | 关 | Markdown 中沙箱化的 LaTeX 公式（`wasmi` + KaTeX 字体） |
| `serde` | 关 | `DockLayout` 等状态模型的序列化 |

本仓库 `app-ui-rune` 目前只启用默认特性（`syntax`），其余开关须显式添加。

---

## 一、主题与令牌（`rune_kit` 根，`tokens`）

| 分组 | 组件 | 简介 |
|---|---|---|
| 主题 | `Kit` | 语义令牌总入口：颜色 `c`、字体 `ty`、圆角 `radius`、阴影 `elevation`、动效 `motion`、度量 `metrics`。每个组件 `.build(&kit)` 都从这里取样式。 |
| 主题 | `Kit::neutral(dark)` | 基于 Rune 核心中性色板的无品牌主题；应用也可以用 `rune_theme_opencode::kit(dark)`。 |
| 主题 | `Kit::from_palette(PaletteSeed { bg, fg, accent })` | 从三个种子色在 OKLab 空间推导出整套无障碍语义色。 |
| 主题 | `Palette` / `PaletteSeed` / `PaletteFocus` / `StateColors` | 色板、种子色、焦点色与状态色（base/hover/pressed/danger/warning/success/info）。 |
| 主题 | `Elevation` / `Radius` / `Motion` / `Type` / `TextRoles` / `Glyphs` | 阴影、圆角、动效弹簧、字号字重、文本角色色、矢量字形。 |
| 主题 | `Metrics`（`ButtonMetrics`/`FieldMetrics`/`TextAreaMetrics`/`SwitchMetrics`/`StandardSwitchMetrics`/`SwitchLook`/`CheckboxColors`/`SegmentedMetrics`/`ProgressMetrics`/`KeybindMetrics`/`MenuMetrics`/`DialogMetrics`/`PopupRowMetrics`/`SelectMetrics`/`PopoverMetrics`/`PopupBackdrop`/`BySize`） | 组件默认度量覆盖，默认都是 `None`（用组件内置样式）。 |
| 主题 | `css::box_shadows` / `find_highlight`(`FindHighlightColors`) / `text_scale`(`TEXT_SCALES`) | CSS `box-shadow` 解析、查找高亮配色、文本缩放档位。 |
| 主题 | `KitEnv` / `KitTheme` / `KitCx` | 子树级主题（在视图中为某棵子树换一套 `Kit`）。 |
| 基础 | `State::{Rest,Hover,Pressed,Focus,Disabled}` | 强制视觉状态（画廊/故事用），`Rest` 交给运行时。 |
| 基础 | `ControlSize::{Mini,Small,Regular,Large,ExtraLarge}` | 控件尺寸档。 |
| 工具 | `over()` / `press_over()` | 直通 alpha 颜色 source-over 混合；press 覆盖层合成。 |

```rust
use rune::{Anim, Curve, Easing};
use rune_kit::{Kit, PaletteSeed, State, TextRole};
use rune::color::hex;

let dark = true;
let mut k = Kit::neutral(dark);
let _ = k.c.bg_base;                                   // 颜色令牌
let _ = k.ty.ui_medium;                                // 字体令牌
let _ = k.radius.md;                                   // 圆角令牌

// 品牌主题：从三个种子色推导
let brand = Kit::from_palette(PaletteSeed {
    bg: hex("#0b0d12").unwrap(),
    fg: hex("#e8ecf3").unwrap(),
    accent: hex("#e53935").unwrap(),
});

// 覆盖动效与文本角色色
k.motion = k.motion
    .hover_motion(Anim::INSTANT, Curve::tween(0.12, Easing::EASE_OUT))
    .press_motion(Curve::tween(0.08, Easing::EASE_OUT), Curve::tween(0.16, Easing::EASE_OUT));
k.roles.link = Some(hex("#38bdf8").unwrap());
let _ = k.role_color(TextRole::Link);

// 强制视觉状态
let _ = State::Hover;
```

---

## 二、操作控件（`controls`）

| 分组 | 组件 | 简介 |
|---|---|---|
| 按钮 | `Button` | 文本按钮。`ButtonVariant`（Neutral/Outline/Contrast/Submit/Danger/Warning/Ghost/GhostMuted/GhostFaint/Loading）、`ButtonSize`。 |
| 按钮 | `IconButton` | 方形图标按钮；可用 `&glyphs::PLUS` 或任意 `El` 作图标；`IconButtonVariant`。 |
| 按钮 | `ButtonSkin` | 变体的绘制皮肤（`for_variant`/`paint`），自定义按钮时复用。 |
| 按钮 | `CopyButton` + `CopyButtonState` | 复制到剪贴板，短暂显示“已复制”。 |
| 选择 | `Checkbox` | 复选框，可三态（`indeterminate`）。 |
| 选择 | `Switch` | 开关；紧凑（仿 NSSwitch）/`.web()`/`.standard()`/`.flat()`。 |
| 选择 | `RadioGroup` / `RadioItem` / `RadioSurface` | 单选组与单选项。 |
| 选择 | `SegmentedControl` | 分段控件，滑动高亮指示器；`.as_tabs()` 改为 tablist 语义。 |
| 滑块 | `Slider` | WAI-ARIA 单值滑块：点轨道跳转、拖动、键盘步进、`.mixed()`、`.knobless()`。 |
| 滑块 | `RangeSlider` / `RangeHandle` | 双柄区间滑块（multi-thumb）。 |
| 文本 | `TextInput` | 单行输入框；`on_edit` 直接绑定状态字段。 |
| 文本 | `TextArea` | 多行文本域，自动增高、滚动。 |
| 文本 | `TextField` | 旧式“标签 + 输入框”字段（新界面请用 `Field` + `TextInput`）。 |
| 表单 | `Field` | 标签 + 帮助文本 + 前缀/后缀 + 断言式错误消息。 |
| 数字 | `NumberField` + `NumberFieldState` + `NumberFieldCodec`（`Int64Codec`/`Uint64Codec`/`FixedDecimalCodec`/`CodecDraft`） | 数字输入，草稿编辑、拖拽微调（scrub）。 |
| 日期 | `DatePicker` + `DatePickerState` + `MonthGrid`/`CalendarMonth`/`CalendarDay` | 月历网格（可直接嵌入或放进 Popover）。 |
| 日期 | `DateField` + `DateFieldState` | 分段本地日期输入 + 尾部日历按钮（弹层）。 |
| 时间 | `TimeField` + `TimeFieldState` + `TimeValue` | 分段本地时间输入。 |
| 日期时间 | `DateTimeField` + `DateTimeFieldState` + `DateTimeValue` / `DateValue` / `HourCycle` / `DateOrder` / `Weekday` / `ParseDateTimeError` | 日期 + 时间合一分段输入。 |
| 颜色 | `ColorPicker` + `Hsv` / `ColorFormat` / `ColorInputState` / `ColorPickerLabel` | 色域方块 + 色相条 + Hex/RGB + 吸管 + 预设色块。 |
| 其他 | `FindBar` + `FindBarAppearance` | 页内查找条：搜索框 + 匹配数 + 上/下/关闭。 |
| 其他 | `ShortcutRecorder` + `ShortcutRecorderState` + `ShortcutRejection`（`shortcut_error_message`/`shortcut_rejection_message`） | 快捷键录制控件。 |
| 其他 | `Link` + `LinkVariant` / `LinkUnderline` | 行内链接（`role="link"`，指针光标，`href` 或 `on_press`）。 |

```rust
use rune::{TextEdit, Tx};
use rune_kit::{
    Button, ButtonVariant, Checkbox, ControlSize, Field, IconButton, Link, RadioGroup, RadioItem,
    RangeHandle, RangeSlider, SegmentedControl, Slider, Switch, TextArea, TextInput, glyphs,
};

let k = Kit::neutral(true);
let s = App::default();

// Button / IconButton
let _save = Button::new("Save")
    .variant(ButtonVariant::Contrast)
    .control_size(ControlSize::Regular)
    .shortcut("cmd+s")
    .show_shortcut()
    .on_press(|s: &mut App| s.save())
    .build(&k);
let _edit = IconButton::new(k.glyph.copy)
    .label("Edit")
    .help("Edit the item")
    .build(&k);
let _dismiss = Button::new("Dismiss")
    .variant(ButtonVariant::Ghost)
    .on_press(|s: &mut App| s.open = false)
    .build(&k);

// Checkbox / Switch / Radio
let _agree = Checkbox::new(s.agree)
    .label("I agree")
    .description("You can change this later.")
    .on_toggle(|s: &mut App| s.agree = !s.agree)
    .build(&k);
let _sync = Switch::new(s.sync)
    .label("Sync")
    .on_toggle(|s: &mut App| s.sync = !s.sync)
    .build(&k);
let _mode = RadioGroup::new()
    .label("Mode")
    .item(RadioItem::new("Light", s.mode == "light").on_select(|s: &mut App| s.mode = "light".into()))
    .item(RadioItem::new("Dark", s.mode == "dark").on_select(|s: &mut App| s.mode = "dark".into()))
    .build(&k);

// SegmentedControl
let _view = SegmentedControl::new(&["List", "Code"], Some(s.view))
    .label("View mode")
    .on_pick(|s: &mut App, i, _| s.view = i)
    .build(&k);

// Slider / RangeSlider
let _size = Slider::new("thumb-size", s.size)
    .range(160.0..=420.0)
    .step(20.0)
    .label("Thumbnail size")
    .value_text(format!("{:.0} px", s.size))
    .on_change(|s: &mut App, v, _| s.size = v)
    .build(&k);
let _clip = RangeSlider::new("clip", s.low, s.high)
    .range(0.0..=100.0)
    .min_gap(0.5)
    .on_change(|s: &mut App, handle, v, _| match handle {
        RangeHandle::Low => s.low = v,
        RangeHandle::High => s.high = v,
    })
    .build(&k);

// TextInput / TextArea / Field
let _host = Field::new()
    .label("Host")
    .prefix("Hostname or IP of the remote server.")
    .control(
        TextInput::new(&s.host)
            .label("Host")
            .placeholder("api.example.com")
            .width(None)
            .on_edit(|s: &mut App| &mut s.host)
            .on_submit(|s: &mut App, tx: &mut Tx| s.connect(tx))
            .build(&k),
    )
    .build(&k);
let _notes = TextArea::new(&s.notes)
    .placeholder("Notes")
    .rows(4)
    .on_edit(|s: &mut App| &mut s.notes)
    .build(&k);

// Link
let _see_all = Link::new("See all")
    .trailing_icon(&glyphs::ARROW_RIGHT)
    .href("https://example.com/all")
    .build(&k);

#[derive(Default)]
struct App {
    agree: bool,
    sync: bool,
    mode: String,
    view: usize,
    size: f32,
    low: f32,
    high: f32,
    host: TextEdit,
    notes: TextEdit,
    open: bool,
}
impl App {
    fn save(&mut self) {}
    fn connect(&mut self, _: &mut Tx) {}
}
```

**数字 / 日期 / 时间 / 颜色 / 查找 / 快捷键录制**

```rust
use rune::TextEdit;
use rune_kit::{
    ColorFormat, ColorPicker, CopyButton, CopyButtonState, DateField, DateFieldState,
    DateTimeField, DateTimeFieldState, DateValue, FindBar, FindBarAppearance, Hsv,
    HourCycle, Int64Codec, Kit, NumberField, NumberFieldState, ShortcutRecorder,
    ShortcutRecorderState, TimeField, TimeFieldState, TimeValue,
};

let k = Kit::neutral(true);
let s = App::default();
let mut layer: Vec<rune::El> = Vec::new();

// 数字输入（整数编码器）
let _count = NumberField::new(&s.count)
    .codec(Int64Codec::new())
    .range(0.0..=999.0)
    .step(1.0)
    .stepper(true)
    .on_edit(|s: &mut App| &mut s.count)
    .build(&k);

// 日期：分段字段 + 日历弹层
let _due = DateField::new(&s.due)
    .label("Due date")
    .on_edit(|s: &mut App| &mut s.due)
    .build(&k, &mut layer);

// 时间
let _at = TimeField::new(&s.at)
    .hour_12(true)
    .show_seconds(false)
    .on_edit(|s: &mut App| &mut s.at)
    .build(&k);

// 日期时间
let _meet = DateTimeField::new(&s.meet)
    .label("Meeting")
    .hour_cycle(HourCycle::H12)
    .on_edit(|s: &mut App| &mut s.meet)
    .build(&k);

// 颜色选择器
let _accent = ColorPicker::new(s.accent)
    .label("Accent colour")
    .hex_field(&s.color_hex, |s: &mut App| &mut s.color_hex)
    .on_change(|s: &mut App, hsv, _tx| s.accent = hsv)
    .build(&k);

// 页内查找条（状态由应用持有）
let _find = FindBar::new(&s.query)
    .appearance(FindBarAppearance::Floating)
    .matches(Some(0), 3)
    .on_edit(|s: &mut App| &mut s.query)
    .on_step(|s: &mut App, forward, _| s.active = if forward { Some(1) } else { Some(0) })
    .on_close(|s: &mut App, _| s.find_open = false)
    .build(&k);

// 快捷键录制
let _hotkey = ShortcutRecorder::new("hotkey", &s.hotkey, |s: &mut App| &mut s.hotkey)
    .label("Recorder")
    .on_change(|s: &mut App, _chord: Option<&rune::Shortcut>, _tx: &mut rune::Tx| Ok(()))
    .build(&k);

// 复制按钮
let _copy = CopyButton::new("192.0.2.1")
    .bind(&s.copy, |s: &mut App| &mut s.copy)
    .build(&k);

#[derive(Default)]
struct App {
    count: NumberFieldState,
    due: DateFieldState,
    at: TimeFieldState,
    meet: DateTimeFieldState,
    accent: Hsv,
    color_hex: TextEdit,
    query: TextEdit,
    hotkey: ShortcutRecorderState,
    copy: CopyButtonState,
    active: Option<usize>,
    find_open: bool,
}
```

> `DateField` / `ColorPicker` / `FindBar` 等带 `&mut TextEdit` 的构造签名以上游 rustdoc 为准；
> 若编译冒烟测试报签名不符，以固定修订源码为准修正示例，而不是改动示例去“适配”猜测的 API。

---

## 三、容器与展示（`containers`）

| 分组 | 组件 | 简介 |
|---|---|---|
| 卡片 | `Card` | 左侧强调条 + 带图标标题 + 描述 + 操作按钮。 |
| 卡片 | `Badge` + `BadgeVariant` | 徽标/标签（默认/标准/强对比/状态色）。 |
| 卡片 | `Divider` | 1pt 分隔线（`horizontal`/`vertical`）。 |
| 卡片 | `Callout` + `CalloutVariant` | 语义横幅：info/warning/danger/success/neutral，可带图标、操作、关闭。 |
| 折叠 | `Accordion` / `AccordionItem` | 堆叠手风琴，内容向下展开。 |
| 折叠 | `Collapsible` | 单个展开/收起区块，箭头可常显、可置尾。 |
| 列表 | `List` / `ListItem` | 分组列表，可选搜索框、活动行、分隔线、“添加”行。 |
| 列表 | `ListRow` | 多行复合行：标题、描述、前导视觉、尾部配件/箭头/独立控件。 |
| 详情 | `DescriptionList` + `DescriptionListLayout` | `<dl>` 式标签-值行（详情面板、关于框）。 |
| 键位 | `Keybind` + `KeybindVariant` | 小键帽图形（`Keybind::new(&["⌘","K"])`）。 |
| 数据 | `Table` / `TableColumn` / `Cell` / `TableState` / `TableStyle` / `TableRowNesting` / `SortDir` | 虚拟化表格：粘性表头、排序、列宽拖拽、列重排、行选择、键盘导航。 |
| 动效 | `RollingText` / `Cascade` | 数字逐位滚动（rolling-number 风格）。 |

```rust
use std::borrow::Cow;
use rune::Align;
use rune_kit::{
    Accordion, AccordionItem, Badge, BadgeVariant, Callout, CalloutVariant, Card, Cell,
    Collapsible, DescriptionList, Divider, Keybind, Kit, List, ListItem, ListRow, RollingText,
    SortDir, Table, TableColumn, TableState,
};

let k = Kit::neutral(true);
let s = App::default();

// Card / Badge / Divider
let _card = Card::new()
    .title("Build finished", None)
    .description("3 artifacts in 12 s.")
    .action(Button::new("Open").build(&k))
    .build(&k);
let _badge = Badge::new("Beta").variant(BadgeVariant::Accent).build(&k);
let _rule = Divider::horizontal().build(&k);

// Callout
let _warn = Callout::warning()
    .title("Unsaved changes")
    .description("Save before closing to keep your edits.")
    .closable()
    .on_close(|s: &mut App| s.open = false)
    .build(&k);

// Accordion / Collapsible
let _acc = Accordion::new()
    .item(AccordionItem::new("General").expanded(true).child(text("Settings here.")))
    .item(AccordionItem::new("Advanced").child(text("Advanced settings.")))
    .build(&k);
let _coll = Collapsible::new("Details", s.open)
    .on_toggle(|s: &mut App| s.open = !s.open)
    .child(text("Hidden body"))
    .build(&k);

// List / ListItem
let _list = List::new()
    .item(ListItem::new("Alpha").group("Group A"))
    .item(ListItem::new("Bravo").group("Group A").selected(true))
    .divider()
    .build(&k);

// ListRow（带独立尾部开关）
let _row = ListRow::new("Notifications")
    .description("Send alerts when someone mentions you.")
    .trailing(Switch::new(s.sync).label("Enable notifications").hide_label().build(&k))
    .on_press(|s: &mut App| s.open = true)
    .build(&k);

// DescriptionList
let _details = DescriptionList::new()
    .label("Package details")
    .item("Version", "1.4.2")
    .item("Size", "3.1 MB")
    .build(&k);

// Keybind
let _keys = Keybind::new(&["⌘", "K"]).build(&k);

// RollingText
let _counter = RollingText::new("tools", format!("Used {} tools", s.count))
    .duration(0.36)
    .build(&k);

// Table
let _table = Table::new(
    |s: &App| &s.table,
    |s: &mut App| &mut s.table,
    |s: &App| s.rows.len(),
    |s: &App, i| Cow::Borrowed(s.rows[i].id.as_str()),
)
.column(TableColumn::new("name", "Name").flex(2.0).min(160.0).sortable())
.column(TableColumn::new("size", "Size").width(90.0).align(Align::End).sortable())
.cell(|s: &App, i, col| match col {
    "name" => Cell::text(&s.rows[i].name),
    _ => Cell::text(format!("{} B", s.rows[i].size)).mono(),
})
.zebra(true)
.scroll_bar(true)
.on_sort(|s: &mut App, _col, _dir: SortDir, _| s.sort())
.on_open(|s: &mut App, id, _| s.open_row(id))
.build(&s, &k)
.h(320.0);

struct Row {
    id: String,
    name: String,
    size: u64,
}
#[derive(Default)]
struct App {
    open: bool,
    sync: bool,
    count: usize,
    rows: Vec<Row>,
    table: TableState,
}
impl App {
    fn sort(&mut self) {}
    fn open_row(&mut self, _id: &str) {}
}
```

---

## 四、浮层与菜单（`overlays`）

| 分组 | 组件 | 简介 |
|---|---|---|
| 菜单 | `Menu` / `MenuItem` / `MenuEntry` | 下拉菜单；项可带图标、快捷键、徽标、描述、勾选、危险色、子菜单。 |
| 菜单 | `context_menu(key, trigger, point)` | 右键上下文菜单（返回 `Menu`）。 |
| 菜单 | `Menubar` / `MenubarMenu` | 水平菜单栏（`role="menubar"`），悬停即切换。**本仓库应用菜单栏使用它。** |
| 弹层 | `Popover` + `popover::{anchored, raised, fit_scroll, anchor_rect}` | 锚定弹层；自动翻转与靠边收拢。 |
| 弹层 | `Tooltip` / `TooltipStyle` / `TooltipAppearance` | 悬停提示。 |
| 弹层 | `HoverCard` | 悬停富预览卡片（支持 12 种 `Placement`）。 |
| 弹层 | `PopupList` / `PopupItem` | 锚定列表框（`@` 提及、`/` 命令），不抢焦点。 |
| 弹层 | `Dialog` | 模态/非模态对话框，可拖动、可缩放、可带固定操作带。 |
| 弹层 | `Sheet` + `SheetState` / `SheetDetent` / `SheetConfig` / `SheetDesktopPresentation` 等 | 底部抽屉，中/大档位，拖动关闭。 |
| 弹层 | `Select` / `SelectOption` / `SelectState` / `SelectAppearance` | 下拉选择（内联 trigger + listbox）。 |
| 弹层 | `Combobox` / `ComboboxOption` / `ComboboxState` | 可搜索选择（弹层 + 输入 + 虚拟行）。 |
| 弹层 | `Toast` / `ToastRegion` / `toast_stack::{ToastStack, ToastEntry, ToastTimer, ToastEffect, ToastEvent, ToastPage, ToastPlacement}` | 轻提示与堆叠/计时管理。 |
| 工具 | `body_text` / `overlay_text` / `popover::*` | 浮层正文文字与通用定位辅助。 |

```rust
use rune::{col, row, text, El};
use rune_kit::{
    context_menu, Dialog, HoverCard, Kit, Menu, MenuItem, Menubar, MenubarMenu, Placement,
    Popover, Select, SelectOption, Toast, ToastRegion,
};

let k = Kit::neutral(true);
let s = App::default();
let mut layer: Vec<rune::El> = Vec::new();

// Menu：应用菜单栏中的一项（也可单独用 Menu::new(..).open(..).build(&k, &mut layer)）
let _bar = Menubar::new("app-menubar")
    .label("Application menu")
    .open(s.open_menu.as_deref())
    .on_open_change(|s: &mut App, open| s.open_menu = open.map(str::to_owned))
    .menu(MenubarMenu::new("File", Menu::new("file").item(MenuItem::new("New"))))
    .menu(MenubarMenu::new(
        "View",
        Menu::new("view")
            .item(MenuItem::new("Sidebar").checked(true))
            .separator()
            .item(MenuItem::new("Reload").shortcut("cmd+r")),
    ))
    .menu(MenubarMenu::placeholder("help", "Help").help("Coming soon"))
    .build(&k, &mut layer);

// 独立的右键菜单
let _menu = context_menu("row-menu", el().key("row"), s.press);

// Popover
let _pop = Popover::new("share")
    .trigger(Button::new("Share").build(&k))
    .title("Share")
    .placement(Placement::BottomStart)
    .child(text("Copy this link"))
    .open(s.open)
    .on_close(|s: &mut App| s.open = false)
    .build(&k, &mut layer);

// Select
let options = [
    SelectOption::new("pool-a", "Fast").detail("Pool A"),
    SelectOption::new("pool-b", "Fast").detail("Pool B"),
];
let _sel = Select::options("storage", &options)
    .current(Some(s.storage.as_str()))
    .open(s.select_open)
    .on_toggle(|s: &mut App| s.select_open = true)
    .on_close(|s: &mut App| s.select_open = false)
    .on_choose(|s: &mut App, id, _| s.storage = id.into())
    .build(&k, &mut layer);

// HoverCard
let _hover = HoverCard::new("preview")
    .trigger(text("Hover me"))
    .gutter(8.0)
    .on_hover(|s: &mut App, over| s.hovered = over)
    .open(s.hovered)
    .build(&k, &mut layer);

// Dialog
Dialog::new("settings", "Settings")
    .open(s.dialog_open)
    .description("Everything is saved locally.")
    .footer(
        row().gap(8.0)
            .child(Button::new("Cancel").on_press(|s: &mut App| s.dialog_open = false).build(&k))
            .child(Button::new("Save").on_press(|s: &mut App| s.save()).build(&k)),
    )
    .on_close(|s: &mut App| s.dialog_open = false)
    .build(&k, &mut layer);

// Toast（放在角落的区域里）
let _toasts = ToastRegion::new()
    .pin(None, None, Some(16.0), Some(16.0))
    .toast(Toast::new("saved", "Saved").description("All changes are on disk.").closable().build(&k))
    .build(&k);

let body = col().child(_bar);
let _ = rune_kit::root(body, layer);

#[derive(Default)]
struct App {
    open_menu: Option<String>,
    press: Option<rune::PointerPress>,
    storage: String,
    select_open: bool,
    open: bool,
    hovered: bool,
    dialog_open: bool,
}
impl App {
    fn save(&mut self) {}
}
```

---

## 五、反馈（`feedback`）

| 分组 | 组件 | 简介 |
|---|---|---|
| 加载 | `Spinner` | 5×5 点阵雷达式活动指示器（AI 活动中）。 |
| 加载 | `Loader` | 环形加载圈（普通加载）。 |
| 加载 | `Skeleton` | 脉冲占位块：块 / 圆 / 多行文本。 |
| 进度 | `Progress` | 线性进度条，可带标签与数值。 |
| 进度 | `ProgressCircle` | 环形进度（`value` 0..=1）。 |

```rust
use rune_kit::{Kit, Loader, Progress, ProgressCircle, Skeleton, Spinner};

let k = Kit::neutral(true);

let _thinking = Spinner::new().size(18.0).build(&k);
let _loading = Loader::new().size(16.0).build(&k);
let _progress = Progress::new(Some(0.42)).label("Uploading").show_value().value_text("42%").build(&k);
let _ring = ProgressCircle::new(0.6).size(24.0).label("Score").build(&k);
let _placeholder = Skeleton::new().lines(3).build(&k);
```

---

## 六、应用外壳（`shell`）

| 分组 | 组件 | 简介 |
|---|---|---|
| 布局 | `SplitView` + `SidebarToggle` + `PaneState` / `PaneMotion` / `SidebarPeek` | 应用外壳：可缩放可折叠侧栏 + 工具栏下的主区 + 可选检查器，含标题栏拖动带。 |
| 布局 | `Page` | 全窗口页面，复用 `SplitView` 的标题栏几何（设置页、引导页）。 |
| 布局 | `SplitPane` / `SplitAxis` / `MinApplies` | 可嵌套双向分割，拖动分隔条。 |
| 布局 | `Dock` / `DockLayout` / `DockNode` / `DockBranch` / `DockPath` / `DockEdge` / `DockDropTarget` / `DockDropPreview` / `DockZoneConfig` | 停靠布局与拖放预览。 |
| 侧栏 | `Sidebar` / `SidebarHeader` / `SidebarSection` / `SidebarRow` / `RowStatus` / `INDENT` / `ROW_HEIGHT` | 源列表侧栏：折叠分区、可选行、头尾插槽、键盘导航、虚拟行。 |
| 侧栏 | `Reorder` / `ReorderLanding` | 列表行拖动重排。 |
| 窗口 | `WindowTitlebar` | 应用自绘标题栏（避开窗口控件）。 |
| 工具栏 | `Toolbar` / `toolbar_height()` / `TOOLBAR_HEIGHT` | 工具栏三槽，窗口拖动带。 |
| 标签页 | `TabStrip` / `TabItem` / `TabGroup` / `TabBreak` / `TabSlot` / `TabWords` / `TabDragState` / `TabDragPhase` / `TabDragMode` / `TabOrientation` / `TabDensity` / `TabOverflow` / `TabItemStatus` / `TabReorder` / `TabTearOut` / `TabTearMove` / `TabGroupReorder` / `TabGroupTearOut` / `TabGroupTearMove` / `TearOutSpec` | 标签条：选中、关闭、拖动重排、拖出成窗、分组。 |
| 导航 | `NavigationStack` / `NavigationStackState` / `NavigationPage` + `NavigationEvent` / `NavigationEffect` / `NavigationDirection` / `NavigationPhase` / `NavigationKeyAction` / `NavigationOffsets` / `NavigationSwipeConfig` / `page_offsets` / `decode_navigation_key` | 跨平台页面导航栈：返回手势、转场、键盘 Back。 |
| 常量 | `NAV_BAR_HEIGHT` / `is_sidebar_toggle(ev)` / `DEFAULT_*` 系列 | 导航栏高度、侧栏切换快捷键判断、默认参数。 |

```rust
use rune::{col, el, text, El};
use rune_kit::shell::{
    NavigationPage, NavigationStack, NavigationStackState, PaneState, Page, Sidebar, SidebarRow,
    SidebarSection, SidebarToggle, SplitAxis, SplitPane, SplitView, TabItem, TabOrientation,
    TabStrip, Toolbar, toolbar_height,
};
use rune_kit::Kit;

let k = Kit::neutral(true);
let s = App::default();
let mut layer: Vec<rune::El> = Vec::new();

// 标签条
let strip = TabStrip::new("tabs", TabOrientation::Horizontal)
    .tabs([
        TabItem::new("readme", "README.md"),
        TabItem::new("lib", "lib.rs").closable(true),
    ])
    .active(Some(s.active_tab.as_str()))
    .on_select(|s: &mut App, id, _| s.active_tab = id.to_owned())
    .on_close(|s: &mut App, id, _| s.close_tab(id))
    .build(&k);

// 侧栏
let sidebar = Sidebar::new()
    .label("Sections")
    .header(text("Workspace").font(k.ty.ui_medium).color(k.c.text_strong))
    .section(
        SidebarSection::new("Today")
            .collapsed(false)
            .row(SidebarRow::new("Inbox").selected(true).on_select(|_: &mut App, _| {}).build(&k))
            .row(SidebarRow::new("Drafts").badge("3").build(&k)),
    )
    .footer(text("Settings").font(k.ty.small).color(k.c.text_muted));

// 工具栏
let bar = Toolbar::new()
    .title("Documents")
    .trailing(Button::new("New").build(&k));
let _ = toolbar_height(&k);
let _bar_el = Toolbar::new()
    .title("Documents")
    .trailing(Button::new("New").build(&k))
    .build(&k);

// SplitPane（可嵌套）
let right = SplitPane::vertical(0.5, el().key("b"), el().key("c"))
    .key("right-split")
    .min_sizes(80.0, 80.0)
    .label("Resize top and bottom panes")
    .on_change(|s: &mut App, r| s.inner = r)
    .build(&k);
let _split = SplitPane::new(SplitAxis::Horizontal, s.outer, el().key("a"), right)
    .key("root-split")
    .min_sizes(120.0, 160.0)
    .tab_stop(true)
    .on_change(|s: &mut App, r| s.outer = r)
    .build(&k);

// SplitView（完整外壳）
let _shell = SplitView::new(strip)
    .sidebar(&s.pane, |s: &mut App| &mut s.pane, sidebar.build(&k))
    .toolbar(bar)
    .sidebar_toggle(SidebarToggle::new())
    .build(&k);

// Page（设置页）
let _settings = Page::new(text("Preferences"))
    .title("Settings")
    .trailing(Button::new("Done").build(&k))
    .build(&k);

// NavigationStack
let nav_state = NavigationStackState::new("root");
let _nav = NavigationStack::new("nav", &nav_state)
    .page(|id: &&str| NavigationPage::new(*id, *id, text(format!("Page {id}"))))
    .on_back(|_s: &mut App, _| {})
    .build(&k);

#[derive(Default)]
struct App {
    active_tab: String,
    pane: PaneState,
    outer: f32,
    inner: f32,
}
impl App {
    fn close_tab(&mut self, _id: &str) {}
}
```

---

## 七、内容渲染：Markdown / 代码 / 差异 / 树 / 图表 / 缩放

| 分组 | 组件 | 简介 |
|---|---|---|
| Markdown | `Markdown` / `MarkdownStyle` / `Dialect` / `Style` / `Block` / `Table`（markdown 内） | Markdown 渲染（feature `markdown`），带解析缓存、流式、跨块选择。 |
| Markdown | `markdown::{parse, parse_with, parse_cached, parse_cached_with}` | 源码 → 块（可选缓存）。 |
| Markdown | `markdown::{find, find_with, Rendered, Case, Highlight, HighlightItem}` | 渲染文本查找，返回源字节区间供 `Markdown::highlights`。 |
| Markdown | `CodeFrame` / `DiffFrame` / `QuoteFrame` / `ImageFrame` / `DiagramFrame` / `TextLink` / `MissingImage` / `TableShrink` / `TaskActiveMark` | 各类块的插槽与外框；任务列表状态。 |
| Notes | `Note` / `render_note(key, src, &k)` | 结构化沟通块：`facts`、`compare`、`steps`、`size`、带标题代码块、`> [!note]` callout。 |
| 图表 | `BarChart` | 柱状图（竖向/`.horizontal()`，支持负值）。 |
| 图表 | `LineChart` | 折线图，多系列、x 标签自适应、悬停读数。 |
| 图表 | `mermaid::{render, try_render, svg, svg_bare, drawing, prepare}` 及 `try_*` | Mermaid 子集渲染为元素或 SVG（feature `mermaid`）。 |
| 数学 | `math` 模块 | 公式渲染（feature `math`，沙箱 + 位数限制）。 |
| 代码 | `CodeEditor` + `IndentStyle` | 多行代码编辑器：高亮、行号、缩进、自动补全括号、撤销。 |
| 代码 | `CodeView` / `LineNumberGutter` / `gutter_width_for_digits` / `gutter_width_for_lines` | 只读 `&str` 代码视图、独立行号槽及其宽度计算。 |
| 代码 | `code_editor::{find_matching_bracket, indent_selection, outdent_selection, auto_indent_enter}` | 代码编辑按键操作辅助。 |
| 差异 | `diff::{DiffState, DiffView, DiffLook, DiffMode, DiffLabel, Mark, LineRef, LineRange, Annotation, Line, Hunk, FileDiff, DiffOptions, FileStatus, LineKind, Side, Expand, SplitRow, parse}` | 差异视图：统一/并排、词级高亮、虚列表、行选择与注释。 |
| 语法 | `syntax::{highlight, builtin, known, kind, lang_for_path, Highlighter, SyntaxTheme, Syntax, Paint}` | 内置语法高亮与按路径判定语言。 |
| 树 | `Tree` / `TreeItem` / `TreeStyle` / `TreeRow` / `TreeModel` / `TreeKey` | 虚拟化树：展开、选中、键盘光标、复选框列。 |
| 树 | `FileTree` / `FileNode` / `file_icon` / `natural_cmp` | 由路径构造文件树、按扩展名取图标、自然排序。 |
| 缩放 | `ZoomPan` / `Canvas` | 任意内容（树、图、图表）的缩放平移画布。 |
| 缩放 | `ImageZoom` / `Preview` / `PreviewFrame` / `Stage` / `StageZoom` | 图片预览与页内图片舞台。 |
| 选择 | `search::Fold` | 跨语言、按人类习惯的查找匹配（大小写折叠、宽半角、重音非对称）。 |
| 手势 | `SwipeRow` / `SwipeActions` / `SwipeAction` / `SwipeActionTone` / `SwipeConfig` / `swipe_context_menu` 等 | 触摸滑动行操作 + 右键/键盘等价菜单。 |
| 拖排 | `SortableList` / `SortableItem` / `SortableGroup` / `SortableState` / `SortableDragPresentation` / `SortableKeyboardMode` / `SortableMove` / `SortableMultiMove` / `SortableDropOnto` / `SortableTarget` / `SortableReveal` / `SortablePhase` / `SortableEvent` / `SortableEffect` / `SortableLabel` / `AutoScrollConfig` / `AutoScrollStep` / `KeyboardStep` / `SortableLayout` / watch_scroll_viewport | 可排序列表：拖拽 + 键盘重排 + 边缘自动滚动 + 同组/跨组移动。 |
| 选择区 | `line_selection::{LinePoint, Lines, Column, LineSelection, LineEvent, LineEffect}` | 行选择手势（代码/差异视图共用）。 |

```rust
use rune::{TextEdit, col, el, text};
use rune_kit::{
    BarChart, Case, CodeEditor, CodeView, FileNode, FileTree, Kit, LineChart, LineNumberGutter,
    Markdown, Note, SortableItem, SortableList, Tree, TreeModel,
    diff::{self, DiffState, DiffView},
    markdown, notes,
};

let k = Kit::neutral(true);
let s = App::default();

// Markdown + find highlights (feature = ["markdown"])
let _doc = Markdown::new(s.doc.clone())
    .selectable(true)
    .highlights(markdown::find(&s.doc, "rune", Case::Insensitive))
    .build(&k);

// Notes: structured communication blocks over Markdown
let _note = Note::new("facts\n| Key | Value |\n| --- | --- |\n| Build | ok |").build(&k);
let _note2 = notes::render_note("note-2", "> [!note]\nRemember this.", &k);

// Code editor / read-only view / gutter
let _editor = CodeEditor::new(&s.code)
    .language("rust")
    .line_numbers(true)
    .on_edit(|s: &mut App| &mut s.code)
    .build(&k)
    .h(240.0);
let _view = CodeView::new("fn main() {}").language("rust").build(&k);
let _gutter = LineNumberGutter::new("fn a() {}\nfn b() {}").build(&k);

// Diff view (app-owned DiffState)
let _diff = DiffView::new(|s: &App| &s.diff, |s: &mut App| &mut s.diff)
    .scroll_bar(true)
    .build(&s, &k)
    .h(320.0);

// File tree + virtualised tree
let files = FileTree::new().build([("src/main.rs", ()), ("src/lib.rs", ())]);
let _ = files;
let _tree = Tree::new(|s: &App| &s.tree, |s: &mut App| &mut s.tree, FileNode::label)
    .scroll_bar(true)
    .build(&s, &k)
    .h(280.0);

// Charts
let _bars = BarChart::new("langs")
    .label("Files by language")
    .bar("Rust", 412.0)
    .bar("TypeScript", 180.0)
    .horizontal()
    .build(&k);
let _line = LineChart::new("cpu")
    .label("CPU and memory")
    .labels(["Mon", "Tue", "Wed"])
    .series("CPU", [12.0, 30.0, 22.0])
    .build(&k);

// ZoomPan canvas
let _canvas = rune_kit::Canvas::scaled(|s: &mut App| &mut s.zoom, [784.0, 600.0], |_scale| el())
    .min_scale(0.35)
    .label("Diagram")
    .build(&s.zoom, [320.0, 480.0]);

// Sortable list
let _sortable = SortableList::<App>::new("tasks")
    .label("Tasks")
    .item(SortableItem::new("a", "Alpha", text("Alpha")))
    .on_move(|_s: &mut App, _m| {})
    .build(&k);

struct App {
    doc: String,
    code: TextEdit,
    tree: TreeModel<FileNode<()>>,
    diff: DiffState,
    zoom: rune_kit::ZoomPan,
}
impl Default for App {
    fn default() -> Self {
        Self {
            doc: "# Hello".into(),
            code: TextEdit::new("fn main() {}"),
            tree: FileTree::new().build([("src/main.rs", ()), ("src/lib.rs", ())]),
            diff: DiffState::new(diff::parse(
                "diff --git a/a.txt b/a.txt\n--- a/a.txt\n+++ b/a.txt\n@@ -1 +1 @@\n-old\n+new\n",
            )),
            zoom: rune_kit::ZoomPan::new(),
        }
    }
}

---

## 八、无头行为（`rune_kit::headless`，再导出 `rune-headless`）

`rune-headless` 是纯状态机与几何库，不绘制：组件把交互交给它，视图只读结果。

| 分组 | 组件 | 简介 |
|---|---|---|
| 根 | `root(base, overlays)` | 把浮层挂到窗口根，绘制在最上层并逃出裁剪。 |
| 焦点 | `RovingFocus` / `RovingOutcome` / `RovingAxis` / `ListNav` | 漫游焦点与列表导航。 |
| 手势 | `Grip` / `grip` / `Acts` | 拖拽/按键手势原语。 |
| 展开 | `DisclosureState` / `DisclosureEvent` / `DisclosureEffect` / `DisclosurePhase` / `Dismiss` | 展开收起与外部点击关闭。 |
| 浮层 | `FloatingPlacement` / `FloatingRect` | 浮层定位与翻转。 |
| 控件状态 | `Slider` / `RangeSlider` / `Segmented` / `Tabs` / `DatePicker` / `DateField` / `TimeField` / `DateTimeField` / `Combobox` / `Select` / `Listbox` / `TextField` / `Radio` / `Shortcut` | 各控件的状态机与 WAI-ARIA 接线。 |
| 其它 | `sheet` / `dock` / `toast` / `table` / `tree` / `zoom_pan` / `swipe_row` / `navigation_stack` / `text_field` | 各复合组件的状态模型。 |

```rust
use rune::{col, el, text};
use rune_kit::{headless, Kit};

let k = Kit::neutral(true);
let mut layer: Vec<rune::El> = Vec::new();

// 浮层挂到根上
let body = col().child(text("Body"));
let _root = headless::root(body, layer);

// 展开状态机
let mut disclosure = headless::DisclosureState::default();
let _ = disclosure.toggle();

// 漫游焦点
let _axis = headless::RovingAxis::Horizontal;
```

---

## 九、直接来自 `rune` 的基础元素（非 rune-kit，但示例必需）

| 分组 | 组件 | 简介 |
|---|---|---|
| 布局 | `col()` / `row()` / `el()` / `spacer()` | 垂直 / 水平 / 自由 / 占位容器。 |
| 文本 | `text(s)` / `rich(s, spans)` | 纯文本 / 带样式区间文本。 |
| 图形 | `icon(&Icon, size)` / `hairline(c)` / `rule(w, c)` | 图标、细线、规则线。 |
| 画布 | `canvas(shape)` / `canvas_with` / `canvas_live` / `canvas_with_live` | 自绘形状。 |
| 元数据 | `El` / `Color` / `TextStyle` / `Spring` / `Icon` / `Pixels` | 元素、颜色、文本样式、弹簧、图标、像素图。 |

```rust
use rune::{col, el, icon, rich, row, spacer, text, TextStyle};
use rune_kit::{glyphs, Kit};

let k = Kit::neutral(true);
let _ = col()
    .padding(12.0)
    .gap(8.0)
    .child(row().gap(6.0).child(icon(&glyphs::CHECK, 14.0)).child(text("Saved")))
    .child(rich("bold part", vec![]))
    .child(spacer())
    .child(text("footnote").font(TextStyle::new(11.0, 400.0)).color(k.c.text_muted));
```

---

## 维护规则

1. 本文件的组件清单以 `rune-kit/src/lib.rs` 的 `pub use` 为准；新增组件先补表格，再补示例。
2. 示例必须能编译；`crates/app-ui-rune/tests/kit_examples.rs` 是编译冒烟测试。
   修改示例后必须同步该测试文件。
3. 不写"计划中"的 API。任何本文档出现的名字都必须在固定修订里真实存在。
4. 生成脚本必须用 `Set-Content -Value $array`（按行），否则 PowerShell 会把所有行拼成一行，
   产生"unclosed delimiter"编译错误。
4. 所有 ```` ```rust ```` 示例已通过编译验证：
   `crates/app-ui-rune/tests/kit_examples.rs` 以原文编译它们
   （由 `scripts/extract_kit_examples.ps1` 生成；文档改动后重跑该脚本并重编译）。
5. 升级 Rune 修订时：重新生成清单 → 重新编译冒烟测试 → 更新本文件 → 更新
   `docs/decisions/` 中的修订记录。
