# koffset — offset-unit and char-boundary audit (engine and app)

Worktree `~/.cache/ksav-crew/w-koffset`, branch `work/koffset`.
Eight commits: four test commits followed by their fixes (test first, then fix).

## What the audit found

The tree already contained the `kutf16` fix for the shared lexer's UTF-16 offsets
(`ksav-lex::scan_pass` / `scan_bytes`). This task found four remaining places where
positions mixed bytes, characters (Unicode scalar values) and UTF-16 code units,
plus four types of raw byte slicing that could panic when a span landed inside a
character (Hebrew + nikud + taamim, astral emoji, bidi marks).

### 1. `/build` line map and report spans were bytes on the wire

`ksav/engine/src/build.rs` returned the emitter's byte offsets in `line_map` and in
`report[].from` / `report[].to`. The app indexes JavaScript strings in UTF-16
(`emittedmap.ts::lineAtOffset`, `emittedLineForOffset`, `jumpToSourceOffset`), so
on Hebrew text every mapped line and gap after the first non-ASCII character landed
wrongly (and every astral character shifted by two units).

Fix: convert `line_map` and the report span endpoints to UTF-16 at the `/build`
response edge with `docnodes::byte_to_utf16`. The internal TeX log line mapper
continues to use the byte map. Added/updated tests in `tests/build.rs` covering
Hebrew and an astral emoji, including the refused-gap `from`.

### 2. App diagnostic column was treated as a UTF-16 offset

`ksav/app/src/errorlines.ts::offsetOf` did `l.from + (column - 1)`. The engine's
diagnostic columns are counted in characters (`diagnostics::line_column`), while
CodeMirror positions are UTF-16 code units. A column after an emoji was one code
unit early per astral character.

Fix: convert the character column through the line's own text (`[...l.text]`),
matching `panehost.ts`'s click-to-source conversion. Test added to
`test/editormarks.test.mjs` with an emoji before Hebrew.

### 3. `commandedit` selections mixed byte offsets of the old text with UTF-16 output

In `ksav/engine/src/edits.rs`, `hide-block`, `fold`, and the empty-line branch of
`hide-lines` built the returned `select` offsets by adding inserted-prefix byte
lengths to a byte offset and then calling `byte_to_utf16` on the old text. On
multibyte text this both selected the wrong span and could slice inside a
character (a panic in `byte_to_utf16`). The selections are positions in the new
text, so they must be computed as `old_utf16_offset + inserted_prefix_utf16_len`.

Fix: compute the selection anchors directly in UTF-16 for `hide-block`, `fold`,
and `hide-lines`; `hide_edit` now takes already-UTF-16 selection anchors. Test
added in `edits.rs` with Hebrew + emoji covering all three operations, including
the whitespace-only line branch.

### 4. Slicing at span offsets that may not be on a character boundary

A Typst span can arrive one byte inside a character (the raw-block offset drift
already documented in `diagnostics.rs`). Several places sliced directly at such
an offset:

- `jump.rs::spot` — a click-to-source cursor inside an astral character.
- `wire.rs` diagnostic gap line/column extraction.
- `layout.rs::line_column` and `notepages.rs::line_column` / `nearest_prose_page`.
- `docmodel.rs` and `docnodes.rs` `byte_to_utf16` duplicated the same unsafe
  `text[..byte]` slice.

Fix: `diagnostics::floor_boundary` is now `pub(crate)` and is applied before
slicing in those paths; `byte_to_utf16` in both modules walks back to a boundary
before slicing. `build.rs` / `main.rs` line counting now counts newlines in
`as_bytes()` so a mid-character offset cannot panic. Tests added in `jump.rs`
(`spot` with a cursor inside an emoji) and `diagnostics.rs` (floor boundary
rounding on Hebrew + emoji).

## Audited and already correct (no change)

- `ksav-lex` / `scan.rs` / `scandoc.rs` / `noteindex.rs` / `words.rs` /
  `linked.rs` — UTF-16 wire positions with explicit byte conversion (from the
  `kutf16` work in this tree).
- `docmodel.rs`, `edits.rs`, `docformat.rs` — request `pos`/`from`/`to`/`caret`
  converted from UTF-16 at the edge and answer positions converted back with
  `byte_to_utf16`; `structure::near` and `narrowing` already carry their fixes.
- `jump.rs` / `reveal.ts` / `panescroll.ts` — body line/column convention is
  1-based line, 1-based character column, and `reveal.ts` and the preview click
  path both count code points; now `diagview`/`gotoPart` match through the fixed
  `errorlines.offsetOf`.
- `spell/mod.rs` — misspelling `start`/`len` already converted to UTF-16.
- `app/src/spans.ts`, `noteindex`, `narrowing`, `deferred` — index JavaScript
  strings directly, and the engine answers those in UTF-16.

## What was checked, and what was not

- **Not run, per the writer-only rules:** `cargo build/check/clippy/test`,
  `npm test`, `tsc`, and any Node test runner. All new Rust and JS tests are
  written but unrun; a later batch compiles and runs them.
- **Run:** `rustfmt --edition 2021` on every touched Rust file, `node --check`
  on the edited app test, `git diff --check` (clean), and `git status` (clean
  tree after the final commit).
- No metered tools, web search, subagents, push, `gh`, or `pkill` were used.
- No `.comtai/` or tool files were committed.

## UI needed

None. These changes only correct offset conversions and slicing boundaries; they
add no button, label, panel, or screen. The design pass needs nothing from this
task.
