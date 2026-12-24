# kinfinite report — nesting without a fixed depth

Branch `work/kinfinite`, engine `uat-bin/ksav serve 127.0.0.1:7953`.
No screenshots, no web, no subagents, no push. Only processes started here were used and stopped by pid.

## Fixes committed

1. `f88ef201` — **A note added inside a nested note box uses that level's box.**
   `app/src/noteschooser.ts`: `boxForDepth` skipped every scope with `under: "caret"`, which is the scope the derived window gives every level past level 2 (#484). Adding a note inside a level-3+ notes box therefore opened a duplicate absolute-depth box every time. It now matches the caret-anchored box whose leader is the box the note was written from, and places that leader's caret back in the parent note (before the new marker) so the box shows the new note.
   Test: `app/test/deepnest.test.mjs` — opens a four-level document in its derived window, presses `Ctrl+Shift+N` in the level-3 box, asserts no duplicate box appears and the new `#הערה_ד` is written. Run with `KSAV_ENGINE_URL=http://127.0.0.1:7953 node test/run.mjs deepnest` → 4 passed.

2. `9e598e52` — **A channel's source chain has no depth cap.**
   `app/src/channels.ts`: `isNative` walked at most 16 source links. The engine's Typst prelude walks channel chains without a cap (#484), so a chain longer than 16 was classified differently by the editor and the page. The walk now terminates on a `seen` set, so cycles are still refused and chains are not cut.
   Test: `app/test/channels.test.mjs` — a twenty-deep source chain is native, and a two-channel cycle terminates. Run with `node test/run.mjs channels` → 333 passed.

## What was exercised in the running app

- **Nine levels of mixed nesting** (`#הערה` inside a `#תיבה` inside a `#רשימה` item inside a `#טבלה` cell, with headings): the derived window opened one notes box for each level (10 panes: body + 9 notes), every level's words were present and none was clipped (`clientHeight` ≥ 12), no raw `#הערה`/`#טבלה` markup appeared in the notes boxes.
- **Editing at depth**: typing at the deepest note took ~1s including the engine round trip; the text reached the document, `Ctrl+Z` removed it, and a reload/reopen kept all levels and boxes. No page errors.
- **Adding a note from inside a deep note box**: fixed above (before the fix, a duplicate box appeared; after, the same four boxes remain).
- **Headings past level 6**: the toolbar number box wrote `#כותרת(רמה: 12)[…]` in a focused browser probe and the engine's `headingedit make` answers level 12; the engine compiles `#כותרת(רמה: 12)` with no diagnostics.
  One earlier `test/rules/uat-uatdeep.mjs` run on the same build reported its level-12 assertion failing after a fixed 1 s wait while the box held 12; a focused retry of the same flow passed after 500 ms. That is a timing sensitivity in that older harness, not a reproducible product fault.
- **Engine-side deep forms**: `#תיבה` nested 8 deep, `#הערת_גיליון` 4 deep, `#הערת_ימין`/`#הערת_שמאל` chains, `#עם_פירוש` (including nested commentary), `#הערת_עורך`, and 20 nested `#הערה` all compile (`ok: true`, no diagnostics). Deep notes export to Markdown, plain text and Org with every level and word preserved.

## Engine-side observations (not fixed here)

- Typst's own content-nesting safety limit remains: 64 nested `#box[…]` compile, 96 are refused with the dual-language nesting sentence (`engine/src/diagnostics.rs:1459`, `:1923`; fenced in `engine/tests/nesting.rs`). No Ksav-level depth cap was found in `docmodel`, `noteindex`, `docformat`, `include`, or the Typst prelude.
- `engine/typst/ksav.typ:8868-8874` (`_ls_templated_markers`) builds per-depth marker templates with `range(1, 10)`. A list nested past nine levels with a custom marker prefix/suffix therefore falls back to the cycled marker array rather than the template. This is inside the engine/typst file and was not changed in this run (no engine rebuild is allowed in this task); it is recorded here with its line.
- HTML export intentionally caps the element name at `<h6>` (`engine/typst/ksav.typ:7276`) while carrying the real level via styles; DOCX/ODT list levels clamp at the formats' own 8/9-level schema limits.

## Shortcuts taken that would be costly to reverse

none

## UI questions

- When a note is added inside a level-3+ notes box, should focus stay in the box it was typed in (showing the nested note inline) or move to the next level's box? The fix reuses the level's existing box and focuses it; no new control was added.
