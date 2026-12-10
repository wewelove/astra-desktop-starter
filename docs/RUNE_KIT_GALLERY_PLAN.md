# Rune-kit 组件应用示例计划

> 状态：**已完成（阶段 0–9 全部实施，2026-12-10）**。
> 决策：范围 0–9 全做；A 独立 `apps/gallery`、B 全局 `GalleryState`、
> C 左分组导航 + 右场景网格、D `Kit` 由 `ThemeMode` 决定、E gallery 全开特性、
> 文档示例编译测试。上游阻塞见 `docs/RUNE_KIT_ISSUES.md`（ISSUE-0002 已 Fixed）。
>
> 实施说明：阶段 4 的 `Sheet` 场景因 `Sheet::build` 需要运行中 `Cx`，
> 在纯 `fn(&GalleryState, &Kit) -> El` 的场景签名下退化为静态说明卡；其余
> 浮层场景通过场景私有 `layer` + 根 `root` 正常挂载。
> Windows 实机截图因当前会话 `CopyFromScreen` 不可用而未采集，headless
> `--tree` 已验证全部场景与导航渲染。macOS/Linux 运行时未验证。

## 1. 目标

把 `crates/rune-kit` 在固定修订 `880390d5` 导出的**全部公开组件**逐个做成**可运行的应用内示例**，
让人能：
1. 在真实窗口里看到每个组件；
2. 看到它的最小用法（示例代码与这里一致）；
3. 看到它与主题（浅/深）、语言（en-US/zh-CN）的联动。

同时保证：文档 `docs/RUNE_KIT_COMPONENTS.md` 的每个示例**被编译验证**，
示例页与文档示例**同源**，避免“文档写了但编不过”。

## 2. 规划原则：从全局到局部

1. **先定骨架**：示例页在应用里的位置、导航方式、状态归属，一次定好，后面不再改。
2. **再定契约**：示例页与 `ShellState` 的接口（谁持有示例状态、谁负责复位）。
3. **再按"依赖顺序"铺组件**：令牌 → 基础元素 → 操作控件 → 容器 → 浮层 → 反馈 →
   外壳 → 内容渲染 → 无头行为。后面的组件依赖前面的（浮层依赖按钮，外壳依赖侧栏/标签页）。
4. **每组独立可运行**：每个阶段结束，主分支上都有**能编译、能跑、有测试**的示例页增量。
5. **最后收口**：整体走查（导航、主题、语言、键盘可达）+ 文档回填。

## 3. 现状盘点

| 项 | 现状 |
|---|---|
| 依赖 | `app-ui-rune` 只启用 rune-kit 默认特性（`syntax`）；`markdown`/`mermaid`/`math` 未启用 |
| 主题 | 用的是 `rune::tok::theme(dark)`（Rune 核心令牌），**不是** `rune_kit::Kit` |
| 现有界面 | 工具栏 + 侧栏 + 分栏工作区 + 状态栏 + 窗口内 `Menubar`（根界面的 shell 视图在 `app-ui-rune/src/shell.rs`） |
| 组件使用 | 只用了 `Menubar`/`MenubarMenu`/`Menu`/`MenuItem`/`Kit::neutral`/`rune_headless::root` |
| 示例 | 无；`examples/desktop` 只有主程序 |
| 编译冒烟 | 无 `kit_examples` 测试 |

> 注意：`rune::tok::theme()` 与 `Kit::neutral()` 是**两套令牌**。示例页要显示 rune-kit 组件，
> 必须用 `Kit`。这决定了"阶段 0"就要做主题令牌接入，否则示例页和主界面会两种风格。

## 4. 架构决策（待确认）

| 决策 | 选项 | 建议 |
|---|---|---|
| A. 示例页宿主 | ① 独立 example 二进制 ② 主应用内新增 "Components" 导航项 ③ 独立 `apps/gallery` 二进制 | **③ 独立 `apps/gallery`**：不污染产品界面，可单独发布演示，与上游 `kit-gallery` 对齐；同时保留②作为后续可选项 |
| B. 示例页状态 | ① 每页自带 `Default` 状态，切页即重置 ② 全局 `GalleryState` 持有所有页状态 | **② 全局**：跨页保留选择（如主题、语言），且方便"复位本页"按钮 |
| C. 页面组织 | ① 单个长滚动页 ② 分组导航（左侧栏列出 9 组，右侧渲染该组场景网格） | **②**：与上游 gallery 一致，按从全局到局部组织 |
| D. 令牌切换 | ① 全部用 `Kit::neutral(dark)` ② 跟随主应用主题 | **①为默认 + 预留②**：`Kit` 的 `dark` 由 `ThemeMode` 决定，与主应用 `--theme` 参数同源 |
| E. 特性开关 | ① 全部开启（markdown/mermaid/math） ② 默认仅 `syntax` | **①在 gallery 里全开**（示例需要），主应用保持不变 |

> 若你不同意 A、B、C 中任意一项，请在确认时指出，后续计划按你的选择调整。

## 5. 阶段计划

### 阶段 0：骨架与契约（不碰主应用）

**目标**：空壳 gallery 能跑，导航、主题、语言、示例注册机制齐备。

范围：
- 新建 `apps/gallery` crate，`[[bin]] name = "astra-gallery"`。
- `main.rs`：解析 `--theme system|light|dark`、`--locale en-US|zh-CN`、`--scene <id>`（直接打开某场景，便于截图/冒烟）、`--tree <file>`（headless 输出）。
- `gallery.rs`：`GalleryState { dark: bool, locale: String, group: GroupId, scene: Option<&'static str> }`；
  `view(state, cx) -> El` 结构 = `Menubar` + `SplitView{ 左侧栏=分组导航, 主区=场景网格 }`。
- `scene.rs`：`Scene { id, title, group, build: fn(&GalleryState, &Kit) -> El }` 注册表；
  分组枚举固定为：
  `Tokens`、`Controls`、`Containers`、`Overlays`、`Feedback`、`Shell`、`Content`、`Headless`、`Basics`。
- `scenes/mod.rs`：9 个分组各自的 `mod`，先只放占位场景（"未实现"），保证骨架可跑。
- `Cargo.toml`：`rune-kit = { workspace = true, features = ["markdown", "mermaid", "math"] }`。
- 测试：`cargo run -p astra-gallery -- --tree` 冒烟 + 1 个 headless 测试（导航切换后 `group` 改变、场景网格渲染）。

验收：
- `cargo run -p astra-gallery -- --ui` 打开窗口，能看到分组导航与占位网格；
- `--scene tokens/kit` 能直接定位；
- `cargo fmt` / `clippy` / `test` 全绿。

### 阶段 1：令牌与基础元素（全局）

**目标**：先让"风格"和"最小积木"可交互。

场景清单：
| scene id | 内容 |
|---|---|
| `tokens/kit` | `Kit` 的色板、字体、圆角预览；`Palette`/`StateColors` swatch 网格 |
| `tokens/seed` | `Kit::from_palette(PaletteSeed)` 三个种子色 → 整套语义色实时推导 |
| `tokens/metrics` | `Metrics` 各覆盖项的实时效果（按钮高度、字段、菜单、进度、键帽） |
| `tokens/motion` | `Motion` 弹簧、hover/press 曲线对比 |
| `tokens/state` | `State::{Rest,Hover,Pressed,Focus,Disabled}` 强制状态网格 |
| `basics/elements` | `col/row/el/spacer/text/rich/icon/hairline/rule` |
| `basics/canvas` | `canvas`/`canvas_with`/`canvas_live` |
| `basics/control-size` | `ControlSize` 五档对比（按钮/开关/图标按钮） |

### 阶段 2：操作控件（局部，单组件）

**目标**：控件类组件逐个可点、可读、可键盘操作。

场景清单：
| scene id | 内容 |
|---|---|
| `controls/button` | 10 个 `ButtonVariant` × 5 档尺寸、图标、快捷键提示、滚动数字 |
| `controls/icon-button` | 变体、`from_el`、自定义图标 |
| `controls/checkbox` | 两态 + 三态 + 描述 |
| `controls/switch` | compact/web/standard/flat |
| `controls/radio` | `RadioGroup`/`RadioItem` |
| `controls/segmented` | 文本/图标/徽标/`as_tabs` |
| `controls/slider` | 单值、knobless、mixed、取消恢复 |
| `controls/range-slider` | 双柄 |
| `controls/text-input` | 空/占位/前缀图标/清除/校验错误/只读 |
| `controls/text-area` | 自动增高、滚动条、粘贴 |
| `controls/field` | 标签/帮助/前缀/后缀/错误 |
| `controls/number-field` | 编码器、步进、拖拽 scrub |
| `controls/date` | `DatePicker` + `DateField` |
| `controls/time` | `TimeField` 12/24h、秒 |
| `controls/date-time` | `DateTimeField` |
| `controls/color` | `ColorPicker` + Hex/RGB + 预设 |
| `controls/find-bar` | 查找条 + 匹配计数 |
| `controls/shortcut` | 快捷键录制（含拒绝提示） |
| `controls/copy-button` | 复制 + 已复制反馈 |
| `controls/link` | 变体、下划线、图标、`href` |

### 阶段 3：容器与展示

| scene id | 内容 |
|---|---|
| `containers/card` | 强调条、标题图标、描述、操作 |
| `containers/badge` | 变体 + 强对比 + 图标 |
| `containers/divider` | 横/竖 |
| `containers/callout` | 5 种语义 + 可关闭 |
| `containers/accordion` | 展开/收起 + 键盘 |
| `containers/collapsible` | 箭头位置/常显/尾部控件 |
| `containers/list` | 分组、搜索、活动行、添加行 |
| `containers/list-row` | 描述、前导视觉、尾部开关、箭头 |
| `containers/description-list` | 布局切换、等宽值、可选中 |
| `containers/keybind` | 变体、大小写 |
| `containers/rolling-text` | 数字滚动（真实计时） |
| `containers/table` | 排序、列宽拖拽、列重排、行选择、宽滚动、冻结列、树形网格、1 万行虚拟化 |

### 阶段 4：浮层与菜单

| scene id | 内容 |
|---|---|
| `overlays/menu` | 项形态、勾选、子菜单、快捷键、危险项 |
| `overlays/menubar` | 水平菜单栏（与产品一致） |
| `overlays/context-menu` | 右键菜单 |
| `overlays/popover` | 12 种 `Placement`、箭头、靠边收拢 |
| `overlays/tooltip` | 外观与位置 |
| `overlays/hover-card` | 富预览 |
| `overlays/popup-list` | `@` 提及样式的列表框 |
| `overlays/dialog` | 模态 / 非模态 / 可拖动 / 可缩放 / 底栏 |
| `overlays/sheet` | 中/大档位、拖动关闭 |
| `overlays/select` | 内联 / 字段 / 分组 |
| `overlays/combobox` | 可搜索选择 |
| `overlays/toast` | 单条 + 堆叠 + 计时 |

### 阶段 5：反馈

| scene id | 内容 |
|---|---|
| `feedback/spinner` | 尺寸、颜色、与其它 spinner 同步相位 |
| `feedback/loader` | 尺寸、周期 |
| `feedback/skeleton` | 块 / 圆 / 多行 |
| `feedback/progress` | 线性 + 数值 |
| `feedback/progress-circle` | 环形 |

### 阶段 6：应用外壳

| scene id | 内容 |
|---|---|
| `shell/split-view` | 侧栏 + 主区 + 检查器，缩放/折叠/peek |
| `shell/page` | 全窗口页面（设置页样式） |
| `shell/split-pane` | 可嵌套分割、键盘步进、双击复位 |
| `shell/dock` | 停靠布局 + 拖放预览 |
| `shell/sidebar` | 分区、行状态、虚拟行、重排 |
| `shell/titlebar` | 自绘标题栏 + 标签条 |
| `shell/tab-strip` | 横/竖标签、关闭、拖动重排、拖出、分组 |
| `shell/navigation-stack` | 页面栈 + 返回手势 |

### 阶段 7：内容渲染（需要 feature 全开）

| scene id | 内容 |
|---|---|
| `content/markdown` | 标题/列表/表格/任务/引用/代码/查找高亮/流式 |
| `content/notes` | `facts`、`compare`、`steps`、`size`、带标题代码块、callout |
| `content/code-editor` | 缩进、括号、活动行、环绕 |
| `content/code-view` | 只读视图 + 行号槽 |
| `content/diff` | 统一/并排、词级高亮、行注释 |
| `content/syntax` | 各语言高亮对比 |
| `content/tree` | 树 + 文件树 + 复选框 + 键盘 |
| `content/charts` | `BarChart` 竖/横 + `LineChart` 多系列 |
| `content/mermaid` | 17 类图（每个一张卡） |
| `content/math` | 行内/块级公式 |
| `content/zoom-pan` | 缩放平移画布 |
| `content/image-zoom` | 图片预览 + 页内舞台 |
| `content/sortable` | 拖拽 + 键盘重排 |
| `content/swipe-row` | 触摸滑动行（桌面用键盘/右键等价验证） |

### 阶段 8：无头行为

| scene id | 内容 |
|---|---|
| `headless/root` | 浮层挂载根 |
| `headless/focus` | `RovingFocus` / `ListNav` 演示（与真实组件对照） |
| `headless/disclosure` | 展开状态机 |
| `headless/floating` | `FloatingPlacement` 几何演示（可视化翻转） |

### 阶段 9：收口

- 全局走查：所有场景在 `light`/`dark`、`en-US`/`zh-CN` 下都正确；
- 键盘可达性走查（Tab 顺序、Esc、方向键）；
- 截图归档到 `docs/assets/gallery/`（可选）；
- 更新 `docs/RUNE_KIT_COMPONENTS.md` 的"应用示例"列（每行指向 scene id）；
- 更新 `docs/PLATFORM_CAPABILITIES.md` 与 `docs/ROADMAP.md`。

## 6. 示例与文档的同源策略

**问题**：文档示例若与代码示例各写一份，必然漂移。

**方案（推荐）**：文档示例 → 编译冒烟测试 → 场景页直接调用同一段构造代码。

1. `crates/app-ui-rune/tests/kit_examples.rs`：把 `docs/RUNE_KIT_COMPONENTS.md` 里
   ```` ```rust ```` 代码块**原文**编译（每块包进一个 `fn`，注入公共 `use` 与 `App`）。
2. 场景页里对"能直接复用的组件"用 `include!` 或者把示例抽到
   `apps/gallery/src/scenes/<group>/examples.rs`，文档通过 `<!-- include: path -->` 引入。
3. 阶段 0 先落 **方案 1**（成本最低、立刻能抓出漂移）；阶段 9 再评估是否升级到方案 2。

## 7. 验证方式

| 检查 | 何时 |
|---|---|
| `cargo fmt --all -- --check` | 每阶段 |
| `cargo clippy --workspace --all-targets -- -D warnings` | 每阶段 |
| `cargo test --workspace` | 每阶段 |
| `cargo run -p astra-gallery -- --tree <file>`（headless 场景冒烟） | 每阶段 |
| Windows 实机截图（`--theme light` / `--theme dark`） | 每阶段至少 1 张 |
| 文档示例编译测试 `kit_examples` | 阶段 0 起持续 |
| macOS / Linux 实机 | **无法执行**，标记未验证，不声称支持 |

## 8. 风险与限制

| 风险 | 影响 | 应对 |
|---|---|---|
| `math` 特性拉入 `wasmi` / `skrifa` / `tiny-skia`，编译时间和体积上升 | gallery 编译变慢 | 只在 gallery 启用；主应用保持默认特性 |
| `markdown`/`mermaid` 首次编译上游依赖较多 | 首次构建慢 | 可接受，CI 缓存 |
| 上游 API 只在固定修订保证 | 升级修订时示例可能失效 | 升级流程强制重编译 `kit_examples` |
| 主题令牌两套（`rune::tok` 与 `Kit`） | 产品界面与 gallery 风格不同 | 阶段 0 明确 gallery 用 `Kit`；是否把产品界面迁到 `Kit` 单独立项决策 |
| 触摸/手势类场景（`SwipeRow`、`Dock` 拖放）在桌面无触摸设备 | 无法真机验证手势 | 用键盘/右键等价路径验证，触摸路径标记未验证 |
| 场景数量大（约 70 个） | 周期长 | 按阶段交付，每阶段独立可合入 |

## 9. 需要你确认的点

1. **A 宿主方式**：是否同意用独立 `apps/gallery`（推荐），还是放进主应用？
2. **B 状态归属**：是否同意全局 `GalleryState`（推荐），还是每页自带？
3. **C 页面组织**：是否同意左侧分组导航 + 右侧场景网格（推荐），还是单页长滚动？
4. **E 特性开关**：gallery 是否全部开启 `markdown`/`mermaid`/`math`（推荐）？
5. **范围**：是否按阶段 0→9 全部实施，还是先只做 0–5（令牌/控件/容器/浮层/反馈），
   内容渲染与外壳后续再说？
6. **文档同源**：是否先采用"文档示例编译测试"（方案 1，推荐），
   还是直接上 `include!` 同源（方案 2，成本高）？

确认后我从阶段 0 开始，每个阶段结束给出：改动文件、验证结果、限制与下一步。
