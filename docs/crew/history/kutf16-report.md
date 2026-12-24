# kutf16 — UTF-16 vs byte audit of the shared lexer's readers

Worktree `~/.cache/ksav-crew/w-kutf16`, branch `work/kutf16`.
One commit: `0a9a630f` (on top of `f61a9209`).

## What the audit found

`ksav-lex::scan_pass` records every position in **UTF-16 code units** (#443).
Rust slicing uses **UTF-8 byte offsets**. Before this branch only `words.rs` and
`linked.rs` converted with `to_byte_offsets`.

Every other Rust reader of `scan_pass` used the UTF-16 numbers directly as byte
positions:

- `ksav/engine/src/docmodel.rs` — 16 calls into `scan_pass` fed `calls`,
  `headings`, `split_args`, `nodes`, `deferred_scan`, `merged_delims`,
  `section_range` and the rest of that module's byte-indexed model. Its wire
  answers were converted back with `byte_to_utf16`, so the mismatch showed only
  on Hebrew/astral text and could panic on a mid-character slice.
- `ksav/engine/src/docformat.rs` — `resolve_deferred`, `expand` and `render`
  did the same over byte offsets.
- `ksav/engine/src/edits.rs` — `listedit`, `tableedit`, `structure`,
  `noteflow`, `commandedit` and `insertedit` all pass the scan into
  `docnodes::nodes` (documented as byte offsets) without converting.

Two further mixups of the same pair of units came out of the boundary check:

- `docmodel::narrowing_request`, `op: "note"`, called `crate::words::words`
  (whose contract is UTF-16) with the byte offsets of the note body, so the
  title was taken from the wrong span.
- `edits::structure_request`, `op: "near"`, returned its `at` field in bytes
  to the editor while every other position on the wire is UTF-16.

Checked and already correct (no change needed): `scan.rs` (`scan_text` emits
UTF-16), `scandoc.rs` (keeps wire facts in UTF-16 and converts with
`byte_of_utf16` before slicing), `words.rs`, `linked.rs`, `noteindex.rs` (its
own byte-in-UTF-16-out conversion), `lexwasm` (reads UTF-16 wire facts), and
the TypeScript side (`spans.ts` and callers index JavaScript strings, which
are UTF-16).

## The fix

- `ksav/lex/src/lib.rs`: added `scan_bytes(text, recover) -> Facts`, a named
  byte-offset pass next to `scan_pass`. Cheap unit distinction: the engine
  `scan.rs` now re-exports `scan_bytes` and no longer re-exports `scan_pass`;
  the one wire consumer (`scandoc.rs`) imports it explicitly as `scan_utf16`.
  A future engine reader that reaches for the familiar `scan_pass` name does
  not compile until it chooses a unit.
- `docmodel.rs`, `docformat.rs`, `edits.rs`: every `scan_pass(...)` call became
  `scan_bytes(...)`. `words.rs` and `linked.rs` now use `scan_bytes` instead of
  their duplicated `scan_pass` + `to_byte_offsets` pairs.
- `docmodel.rs` narrowing: convert the note body's byte range to UTF-16 before
  calling `words`.
- `edits.rs` structure `near`: convert `pos` / `inside` to UTF-16 before the
  JSON answer.

## Tests added (written, not run)

Each mixes Hebrew with nikud (2 bytes, 1 UTF-16 unit) and an astral emoji
(4 bytes, 2 UTF-16 units):

- `scan.rs`: `scan_bytes_converts_the_wire_utf16_offsets_to_bytes` — pins the
  direct relationship between `scan_utf16` and `scan_bytes`.
- `words.rs`: `words_range_is_utf16_across_hebrew_nikud_and_an_astral_character`
  — full and sub-range extraction over markup.
- `docmodel.rs`:
  `hebrew_nikud_and_astral_offsets_are_utf16_on_the_wire` (outline, marks,
  deferred refs/defs) and
  `narrowing_a_pinned_note_reads_its_words_at_utf16_offsets`.
- `docformat.rs`: `hebrew_nikud_and_astral_text_renders_its_markup_whole`
  (markdown export including a resolved deferred note).
- `edits.rs`: `hebrew_nikud_and_astral_positions_survive_the_edit_services`
  (listedit, tableedit, structure `near` at, commandedit `entity-at`).

## What was checked, and what was not

- **Not run, per the writer-only rules:** `cargo build/check/clippy/test`,
  `npm test`, `tsc`. The engine and lexer tests, including all new ones, are
  written but unrun; a later batch compiles and runs them.
- **Run:** `rustfmt --edition 2021` on every touched Rust file (parses and
  formats cleanly), `git diff --check` (clean).
- No metered tools, web search, subagents, push, `gh` or `pkill` were used.

## UI needed

None. This audit changes only internal offset conversions; it adds no surface,
button or label. Design pass needs nothing from this task.
