# kround — export/import round-trip bug hunt

Branch `work/kround` (worktree `~/.cache/ksav-crew/w-kround`).
No cargo/npm/tsc build or test was run, per the task's writing-only rule. The
Rust tests below were added but are **unrun**; `rustfmt` and
`git diff --check` were run on every changed file.

## Fixed

### 1. `f4af929b` — English command aliases in the text exports
File: `ksav/engine/src/docformat.rs`

The export walk (`ksav` → Markdown, Org, plain text) recognised only a dozen
English spellings in its hand-written `canonical_name` table. The prelude
defines many more (`#vspace`, `#pbreak`, `#lbreak`, `#hrule`, `#deflist`,
`#verse`, `#xref`, `#mono`, …), and those missed the atom/mark/pair tables and
fell into the generic container branch. That printed their named arguments as
prose (`#vspace(מידה: 1em)` became `מידה: 1em`), wrote the comma separators of
English definition lists, dropped the two halves of `#verse`, and printed the
quote around `#xref`'s target.

The walk now canonicalises through the prelude's own alias table
(`model::vocab::spelled`), the same single source `model/lower.rs` uses.
`strong`/`emph` are treated as bold/italic; notes and parallel texts match on
the canonical name. Tests cover all of these spellings in all three dialects.

### 2. `263eace5` — Org import: lists inside footnotes, bars inside tables
File: `ksav/engine/src/docformat.rs`

- A list in a cited footnote definition was spliced into the note body without
  marking its `פריט[` item markup. The note's final `escape_marked` pass escaped
  it to `פריט\[`, destroying the list. The item markup is marked now.
- The Org table exporter escapes a literal bar as `\|`, but the reader split on
  every bar, breaking the cell in two. It splits on unescaped bars only and
  keeps the bar. A plain-text table no longer escapes a bar it has no syntax
  for.

### 3. `2d5e326d` — Word round trip: title, marks, rule, header, reference
Files: `ksav/engine/src/docx.rs`, `ksav/engine/src/model/docx.rs`

The Word writer emitted constructs the importer did not read:
- `#שער` / `#תת_שער` were written as `Heading1`/`Heading2`, so they came back
  as ordinary headings. They are now Word `Title`/`Subtitle` styles (styles are
  added to `styles.xml`) and import back as `#שער`/`#תת_שער`.
- `#רברבתי` (`w:smallCaps`) and `#סימון` (`w:highlight` / `w:shd`) vanished on
  import. Both are read back now, with an arbitrary fill becoming
  `#סימון(צבע: rgb("#…"))`.
- A `#קו_מפריד` is an empty paragraph with a bottom border, which the importer
  treated as an empty line and dropped. It is read back as `#קו_מפריד`.
- A table header row / shaded header cell is read back as `כותרת_תא[…]`.
- An internal hyperlink emitted for `#הפניה("name")` was unwrapped to plain
  text. Anchored hyperlinks are read back as `#הפניה("…")`.

### 4. `70a050b3` — Paragraph break and named counters in text exports
File: `ksav/engine/src/docformat.rs`

- `#מעבר_פסקה` had no atom entry and no body, so every text export silently
  dropped it. It is now an atom and writes a paragraph break.
- `#מונה("x")` and `#הפניה_להערה("x")` fell through to the generic branch and
  printed their quoted arguments as prose. They now keep the name without the
  printed number and return a warning (`counter` / `note reference`).

## Tests added (unrun)

All in `#[cfg(test)] mod tests`:

- `docformat.rs`: `english_command_spellings_export_as_the_commands_they_name`,
  `a_list_inside_an_org_footnote_keeps_its_item_markup`,
  `a_table_cell_holding_a_pipe_survives_the_org_round_trip`,
  `a_paragraph_break_survives_and_a_named_number_never_prints_its_quotes`.
- `model/docx.rs`: `a_word_round_trip_reads_back_the_title_marks_rule_and_header`
  (exports a document and imports the produced `.docx` back through
  `crate::docx::import_docx`).

## Format coverage

Round trips with an import path: Org ↔ ksav, `.docx` → ksav (and now the
exported `.docx` back again). Markdown, plain text, ODT, EPUB and HTML have
export paths only in this tree; no importer exists for them to test against.
ODT/EPUB/HTML writers were not changed in this pass.

## UI needed (not implemented)

- **Markdown, Org and plain-text exports do not surface the engine's export
  `warnings`.** `ksav/app/src/exports.ts::inDialect()` returns only
  `answer.text` and discards `answer.warnings`, unlike the Word/ODT/EPUB routes
  which go through `handOverPackage`. The new `counter` and `note reference`
  warnings (and the existing underline/small-caps/parallel/nested-note
  warnings) therefore reach the writer only in the service answer. Those three
  exports should show a warning status line and details, the same way the
  package exports already do.
