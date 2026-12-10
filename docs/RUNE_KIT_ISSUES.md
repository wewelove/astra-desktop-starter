# Rune UI 组件画廊 / 升级上游修订 —— 已知问题（补充）

本文件是 `docs/ISSUES.md` 的补充追踪页，记录在实施 `docs/RUNE_KIT_GALLERY_PLAN.md`
过程中发现的上游问题。解决后移回 `docs/ISSUES.md` 或删除本页。

---

## ISSUE-0002 — 上游 Rune UI 官方站点不可达

- **Status:** Fixed（2026-12-10：gallery 启用 `markdown`/`mermaid`/`math` 后编译成功；无需访问 `anoma.ly`）
- **Opened:** 2026-12-10
- **Area:** 依赖 / 网络（`crates/rune-kit` 的可选依赖）

### 用户问题

计划在 gallery 中展示 `markdown` / `mermaid` / `math` 组件，需要启用
`rune-kit` 的可选特性。启用 `mermaid` 需要 `rune-mermaid` 依赖，该依赖可能进一步
依赖上游碎块（fragments）与 `https://anoma.ly/...` 资源。

当前环境实测：

```text
GET https://anoma.ly/rune/            -> 404
GET https://anoma.ly/rune/components/ -> 404
GET https://github.com/anomalyco/rune -> 200
```

即 GitHub 可达，但官方站点 404（不可达或已迁移）。

### 预期行为

启用 `rune-kit` 的 `markdown` / `mermaid` / `math` 特性后，`cargo build -p astra-gallery`
可成功编译，无需网络访问 `anoma.ly`。

### 验收标准

- `cargo build -p astra-gallery`（含 mermaid/math）在离线环境中成功。
- 若上游依赖站点资源，文档明确记录该依赖，并提供缓存/镜像方案（`cargo vendor` 或
  `.cargo/config.toml` 的 `source` 重定向）。
- 若无法满足，则 gallery 只在默认特性（`syntax`）下构建，`mermaid` / `math` 场景标记
  **未构建**，文档同步说明。

### 根因（初判）

上游 `Cargo.toml` 的若干 `[patch.crates-io]` 与可选依赖指向 `anomalyco` 的碎块仓库，
其文档/资源站点 `anoma.ly` 在本环境不可用；具体失败点待实际编译时确认。

---

## ISSUE-0003 — gallery 示例未经编译验证前的文档示例正确性

- **Status:** Mitigated（阶段 0 引入 `kit_examples` 编译冒烟测试）
- **Opened:** 2026-12-10
- **Area:** 文档（`docs/RUNE_KIT_COMPONENTS.md`）

### 用户问题

文档 `docs/RUNE_KIT_COMPONENTS.md` 初版示例由人工从上游 rustdoc 整理，未经过编译。

### 处理

阶段 0 建立 `crates/app-ui-rune/tests/kit_examples.rs`，以原文编译文档中的
```` ```rust ```` 代码块；任何示例编不过即视为文档缺陷，按其编译错误修正示例（不改动
上游 API 声明）。修复前该条目保持 Open，修复后改为 Fixed。
