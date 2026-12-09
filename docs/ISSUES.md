# Issue Tracker

Lightweight in-repo issue log. Each entry follows `docs/WORKFLOW.md`: user
problem, expected behavior, acceptance criteria and platform scope. This is a
record of known, accepted gaps — not a backlog of unstarted features (see
`docs/ROADMAP.md` for those).

Status values: **Open**, **Mitigated**, **Fixed**.

---

## ISSUE-0001 — ICU4X logs "No segmentation model for complex script: Chinese/Japanese"

- **Status:** Open
- **Opened:** 2026-12-09
- **Area:** i18n / text rendering (`app-ui-rune`, upstream Rune UI text stack)
- **Platform scope:** All platforms where the headless renderer or a window
  shapes CJK text (observed on Windows, wgpu/Dx12).

### User problem

When the UI renders Chinese (or Japanese) text — for example after system
language auto-detection selects `zh-CN` or the user picks `Help > Language >
中文` — the process logs:

```text
ICU4X data error: No segmentation model for complex script: Chinese/Japanese
```

Text still renders correctly, but line breaking / word segmentation for complex
scripts is degraded, and the repeated warning is noise in logs and smoke-test
output.

### Expected behavior

CJK text renders with correct line breaking and word segmentation, and no
ICU4X segmentation warning is emitted.

### Acceptance criteria

- Rendering Chinese/Japanese text (headless `--tree` and a real window) emits
  no `No segmentation model for complex script` warning.
- CJK line breaking matches the platform's expectations (no mid-word breaks in
  running text; punctuation kept with adjacent glyphs).
- The fix is contained in our pinned integration or configuration, not a
  fork-only patch that cannot be tracked against upstream.

### Root cause

The pinned Rune UI revision (`880390d5…`) bundles an ICU4X configuration
without CJK `SegmenterModel` data. The shaping stack falls back and logs the
warning; it is not fatal.

### Options / follow-up

1. Check whether the pinned revision exposes a font/text configuration hook to
   supply ICU4X CJK segmentation data; wire it if so.
2. Track upstream Rune UI for a data/fix and bump the pin (with an ADR).
3. If neither is available, document the warning as expected and filter it in
   smoke-test output — but that is mitigation, not a fix.

This entry stays **Open** until a real fix (option 1 or 2) lands.
