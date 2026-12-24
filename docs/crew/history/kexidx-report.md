# kexidx report — indexes in Word, ODT, EPUB and TeX

Worktree: `~/.cache/ksav-crew/w-kexidx` (branch `work/kexidx`).
No cargo was run, per the task. Commits: `611f0250`, `28826481`, `bc738936`, `9e79c469`.

## What changed

### Model and shared collection (`611f0250`, with the topic index)
- `ksav/engine/src/model/vocab.rs`: added `Entry::TopicsIndex`, `SourcesIndex`, `MarkList`, `PlacesIndex` and the commands `מפתח_ענינים`, `מפתח_מקורות`, `רשימת_סימונים`, `מראה_מקומות`.
- `ksav/engine/src/model/mod.rs`: added `BlockKind::Index(Index)`, `Index { kind, options }` and `IndexKind::{Topics, Sources, Marks(String), Places}`, plus a `"index"` census count.
- `ksav/engine/src/model/lower.rs`: all four commands lower to a typed `Index` block instead of a generic `Call` that package writers dropped with a warning. `#רשימת_סימונים` keeps its class string as the `Marks(String)` kind; a non-literal class is refused to `Raw`. `#מפתח_ענינים`, `#מפתח_מקורות` and `#מראה_מקומות` also lower bare.
- `ksav/engine/src/model/package.rs`: added the index machinery:
  - `collect_index_marks(flow)` walks every block, list, table cell, parallel side, note, note inside a note, marked run and content argument at any depth, and records every collected mark (entry/sub, source canonical name, Shas order and kind, printed form, ref) with a document-order anchor number.
  - Recognized classes: `ערך`, `ציון_מקור`, `גמרא`, `דיבור_המתחיל`, `ציון`, `פסוק`, `מראה_מקום` and `מקור_חי`; `ברשימה: false` is honoured.
  - `index_list` builds the printed list sorted and grouped as the Typst prelude does: topic terms and sub-entries by `_ix_sortkey`; sources grouped by catalogue kind, sefarim by Shas order and name, places by `_ix_place_key`; mark lists in first-appearance order or sorted with `מיון: true`; places deduplicated by ref in first-cited order. The catalogue comes from `sefarim.rs`.
- `ksav/engine/src/model/typst.rs`: writes the typed block back as the original `#מפתח_ענינים(…)` / `#מפתח_מקורות(…)` / `#מראה_מקומות(…)` / `#רשימת_סימונים("…", …)` call.
- `capability.rs`, `channels.rs`: handle the new block; `Feature::Index` is native, with the usual `(Latex | Context, _) => Native` fallback.
- `package.rs` also provides `has_index`, `mark_index_key` (makeindex-quoted key) and `makeindex_quote` for the TeX writers.

### Topic index — מפתח_ענינים (`611f0250`)
- Word, ODT and EPUB write the title (default `מפתח הענינים`, or `כותרת: none` to omit), the sorted entries with sub-entries indented, each entry's anchors as links to bookmarks/anchors placed on the `#ערך` marks. Marks in notes, notes on notes and table cells are collected and listed.
- LaTeX: preamble gains `\usepackage{makeidx}\makeindex` when any index is used; each mark emits `\index{…}` and the block emits `\section*{title}` + `\printindex`.
- ConTeXt: each mark emits `\index{…}` and the block emits `\section*{title}` + `\placeindex`.

### Source index — מפתח_מקורות (`28826481`)
- Word/ODT/EPUB write the source list from `#ציון_מקור` marks: canonical sefer names through the catalogue (`ב״ב` and `בבא בתרא` merge), kind group headings (`משנה וגמרא`, `תנ״ך`, …) when `קבוצות` is true, Shas order, place sub-entries sorted by place key, entries linked to their marks.
- LaTeX/ConTeXt register the same marks with native `\index{sefer!place}` and print the list.

### Mark list — רשימת_סימונים (`bc738936`)
- Word/ODT/EPUB write the list for the requested class with the class title from the prelude (`_mk_titles`) and the entries in first-appearance order, or sorted by `_ix_sortkey` with `מיון: true`, linked to the marks.
- LaTeX/ConTeXt register the class marks with native `\index`.

### Places list — מראה_מקומות (`9e79c469`)
- Word/ODT/EPUB write one entry per distinct ref in first-cited order (deduplicated as the prelude does), linked to its mark; the optional `כותרת` prints at heading level 2.
- LaTeX/ConTeXt register `#מראה_מקום` / `#מקור_חי` and print the list.

### Tests added
- `ksav/engine/tests/model.rs`: all four commands lower to a typed `Index` block and round-trip through Typst emit; bare `#מראה_מקומות` round-trips; non-literal class falls back to `Raw`.
- `ksav/engine/src/model/package.rs` unit tests: mark-list order/anchors, place-list dedup by ref, and collection of marks inside notes, notes on notes and table cells.
- `ksav/engine/src/model/docx.rs`: topic index title/sorted entries/links incl. marks in notes and table cells; source index group heading and Shas order.
- `ksav/engine/src/model/odt.rs`: the same two checks against ODT bookmarks and `<text:a>` links.
- `ksav/engine/src/model/epub.rs`: topic index in a later chapter with links rewritten to the marks' chapters; source index group/order.
- `ksav/engine/tests/latex.rs` and `tests/context.rs`: native index preamble/`\index`/`\printindex` and `\placeindex` with the title.

## Not done / not verified
- No cargo, test or build run was possible in this task, per the task rule. Code was written against the existing types and signatures and syntax-checked with `rustfmt` (parse only) — it was not compiled or executed.
- Word, ODT and EPUB cannot know printed page numbers, so index entries are linked locators (1, 2, …) rather than page numbers; in these formats the anchors are the marks themselves.
- In the Word/ODT/EPUB writers a note inside a note is still flattened to text, so a mark inside such a flattened note is collected and listed but has no anchor emitted in the flattened text (the following marks keep their correct numbering).
