# ktoc report — a real table of contents in Word, ODT and EPUB

Worktree: `~/.cache/ksav-crew/w-ktoc` (branch `work/ktoc`).
No cargo was run, per the task. Commits: `177f243f`, `894f9ebd`, `49ee9ded`, `d7c29deb`.

## What changed

### Model (`177f243f`)
- `ksav/engine/src/model/vocab.rs`: added `Entry::Contents` for `תוכן`.
- `ksav/engine/src/model/lower.rs`: `#תוכן`, `#toc`, `#תוכן(…)` and `#toc(…)` now lower to a typed `BlockKind::Contents(Contents)` instead of an inline `Call` that the package writers dropped with a warning. The node keeps the call's literal options (`כותרת`, `מספור`, `עומק`) and whether it was written bare, so writing it back to Typst is unchanged.
- `ksav/engine/src/model/mod.rs`: added `Contents { options, bare }`, `BlockKind::Contents`, and a `"contents"` census entry.
- `ksav/engine/src/model/package.rs`: added `contents_entries(flow)` and `ContentsEntry { level, text, index }` — every heading in write order, any depth (no level cap), skipping headings with `בתוכן: false` / `outlined: false`.
- `ksav/engine/src/model/typst.rs`: emits `#תוכן` / `#תוכן(…)` back from the typed block.
- `ksav/engine/src/model/latex.rs` and `context.rs`: write `\tableofcontents` and `\completecontent`.
- `capability.rs`, `channels.rs`: handle the new block in feature/channel walks (`Feature::Contents` is native).

### Word docx (`894f9ebd`)
- `ksav/engine/src/model/docx.rs`: `#תוכן` writes a real `TOC` field (`fldChar begin` / `instrText TOC \o "1-9" \h \z \u` / `separate` / entries / `end`) whose entry paragraphs are hyperlinks to `ksav_toc_N` bookmarks placed on every heading. All heading levels are included (any depth, not capped at 9). No `#תוכן` warning is emitted.

### ODT (`49ee9ded`)
- `ksav/engine/src/model/odt.rs`: `#תוכן` writes an ODF `<text:table-of-content>` with an `<text:index-body>`; every heading has a `<text:bookmark text:name="ksav_toc_N"/>` and every entry is a `<text:a xlink:href="#ksav_toc_N">`. All heading levels are included. No `#תוכן` warning is emitted.

### EPUB (`d7c29deb`)
- `ksav/engine/src/model/epub.rs`: `#תוכן` writes `<nav class="contents"><ol class="toc">` entries linking to `<span id="ksav_ref_N"></span>` anchors on the headings. Links into another chapter are rewritten to `chapterK.xhtml#ksav_ref_N` by the existing cross-chapter anchor pass. All heading levels are included. No `#תוכן` warning is emitted.

### Tests added
- `ksav/engine/tests/model.rs`: `contents_is_a_typed_block_and_keeps_its_call` (both `#תוכן()` and bare `#תוכן`, round-trip through Typst emit).
- `ksav/engine/src/model/docx.rs`: `contents_is_a_real_toc_field_linking_every_heading` (TOC field markers, one hyperlink/bookmark per heading, level 10 included, no warning).
- `ksav/engine/src/model/odt.rs`: `contents_is_an_odf_index_linking_every_heading`.
- `ksav/engine/src/model/epub.rs`: `contents_is_a_list_of_anchored_heading_links` (contents in chapter 1, headings in chapter 2, cross-chapter links rewritten).

## Other lists: figures, sources, indexes

Checked the prelude and the three package writers:
- `#מפתח_ענינים` / `#topicindex` (topic index) — dropped the same way: it is a prelude function lowered to a generic `Inline::Call` with no positional content; Word/ODT/EPUB warn “no … equivalent — its text is kept” and write nothing for it.
- `#מפתח_מקורות` / `#sourceindex` (source index) — dropped the same way.
- `#רשימת_סימונים` / `#marklist` (list of marks) — dropped the same way.
- `#מראה_מקומות` (list of places/sources) — dropped the same way.
- There is no figure/table-list command in the prelude (`רשימת_איורים` or similar does not exist), so there is nothing of that kind to report as dropped.

All of these collect material from marks placed in the document, so a faithful export would need the mark collection from the prelude (not implemented here); this task only reports them.

## Not done / not verified
- Markdown, Org and plain exports still drop `#תוכן` through the legacy `docformat.rs` `DROPPED` table; they are not model writers.
- HTML: the Typst HTML export path (`wire.rs::compile_html`) is not routed through the model; the prelude's `תוכן` outline already handles `#תוכן()` there (previous commit `5e3081e8`), and its outline entries remain Typst's own.
- No cargo/test run was possible in this task, so the new tests and the writer code were not compiled or executed. The code was written against the existing types and signatures and checked by inspection only.
