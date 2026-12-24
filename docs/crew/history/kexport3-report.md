# kexport3 — lost or wrong content in exports (docx, HTML, Org, Markdown, plain text)

Worktree `~/.cache/ksav-crew/w-kexport3`, branch `work/kexport3`.

Status: DONE (writer-only). One commit on top of `63ae6f13`.

Read first: `pi/kexport-report.md` (docx/ODT/EPUB writer audit) and
`pi/docxout-report.md` (the `/docx` writer and its warnings). The docx, ODT
and EPUB writers are covered by those two; this pass went over the remaining
exporters: `docformat.rs` (Org, Markdown and plain text in and out) and the HTML
route (`wire::compile_html`).

## What the exporters are

| Format | Where it lives | Verdict |
| --- | --- | --- |
| `.docx` | `model/docx.rs` + `docx.rs` | audited in the two earlier reports; spot-checked again, no new loss found |
| HTML page | `wire::compile_html` → `typst_html::HtmlDocument` | Typst's own HTML backend; its "was ignored during HTML export" warnings already travel back via `compile_html`/`Located` (`#410`). `with_document_direction` adds `dir`/`lang` to the root. No engine-side loss found beyond what Typst itself warns about |
| Org | `docformat.rs` | fixed (below) |
| Markdown | `docformat.rs` | fixed (below) |
| plain text | `docformat.rs` | fixed (below) |

## Commit

**8bbee7e8** `fix(engine): the plain-text exports keep what they dropped and stop printing settings as prose`
`ksav/engine/src/docformat.rs` only. No UI, no app type change, no new service.

### Bugs found and fixed in the Org / Markdown / plain-text export (`docformat.rs`)

Each has a named test in the module's `mod tests` (written, NOT run — see
"Checks" below).

1. **Settings, channel/region declarations, chunk anchors and numbering
   markers leaked their arguments as prose.** `is_dropped` only knew twelve
   `#הגדרות_…` names and a dozen exact English names. The prelude defines
   sixty-odd `הגדרות_*` commands and `*_config` aliases; the rest fell through
   to the generic branch, which walks the call's arguments, so
   `#הגדרות_כותרת2(גודל: 14)` exported as `גודל: 14`, and
   `#ערוץ("צד", מיקום: "צד")`, `#אזור("תחתית")`, `#עוגן("א")`,
   `#התחל_מספור(שם: "א")` wrote their strings/options into the file.
   Fix: drop any `הגדרות_*` / `*_config` by prefix/suffix and add the
   no-print commands (`ערוץ`, `אזור`, `הצג_אזור`, `עוגן`, `התחל_מספור`,
   `המשך_מספור`, and their English `channel`, `region`, `show_region`,
   `chunk_anchor`, `restart_numbering`, `continue_numbering`).
   Test: `settings_and_declarations_do_not_write_their_arguments_as_prose`.

2. **Parallel texts printed the other document's filename as a paragraph and
   joined the two sides with a space and no sign of the split.** `#מקביל(…)`
   was not classified at all. Fix: a `מקביל`/`parallel` branch keeps every
   content-block side in order, separated by a blank line, ignores the other
   document's name (a string argument, not prose), and warns `parallel text`.
   Test: `a_parallel_text_keeps_both_sides_and_never_prints_the_file_name`.

3. **Underline, superscript, subscript and small caps were silently dropped.**
   `#קו_תחתון`, `#עילי`, `#תחתי`, `#רברבתי` (and the English `#uline`, `#sup`,
   `#sub_`, `#scaps`, which are not in `docnodes::canonical_name`) had no entry in
   `emphasis_of`, so they fell to the generic container branch and exported as
   bare words. Fix: four new mark kinds; Org writes `_…_`, `^{…}`, `_{…}`;
   Markdown writes `<sup>`/`<sub>` and keeps the words for underline/small caps
   (with a warning, since Markdown has no underline); plain text keeps the words
   by its contract. `Dialect::carries` decides when to warn.
   Test: `underline_and_the_other_marks_reach_the_dialects_that_have_them`.

4. **Nested lists lost their hierarchy.** A nested list arrived as its parent
   item's text containing a newline and was written flush left, so every nested
   item became a top-level sibling. Fix: `list_item` indents continuation lines
   to the marker's own width (2 for `- `, 3 for `10. `, 2 for the plain `• `).
   Test: `a_nested_list_keeps_its_indentation`.

5. **A table whose cells are bare content blocks disappeared entirely.**
   `#טבלה(עמודות: 2, [א], [ב], …)` is accepted by the model
   (`lower.rs::table_cell` takes a bare `ContentBlock`) but `table_of` looked
   only for `תא[…]` children and the table's trailing `[…]` bodies, found
   neither, and returned `""` — the whole table was lost in all three formats.
   Fix: a `content_args` helper finds content-block argument ranges and the
   fallback walks them. Test: `a_table_of_bare_content_block_cells_is_exported`.

6. **A numbered list always restarted at 1.** `התחלה: 3` / `start: 3` was not
   read. Fix: `list_start` parses the list's own argument and offsets the
   numbering. Test: `a_numbered_list_keeps_its_start`.

7. **A cross-reference lost its target name.** `#הפניה("הערה א")` exported as
   the bare placeholder `(§)`; the compiled number cannot be recovered here but
   the writer's own label can. Fix: `(§ הערה א)` (bare `(§)` when there is no
   name). Test: `a_reference_keeps_the_name_it_points_at`.

### Warnings for what a plain-text format cannot carry

`render` now returns `(String, Vec<Warning>)` and the `format` answer carries
`warnings: [{feature, detail}]` beside `text` for the three `ksav → …` pairs
(the same shape as `/docx`, `/odt`, `/epub`). Features emitted:

- `parallel text` — both sides kept one after the other
- `underline` (Markdown only), `smallcaps` (Markdown/Org) — words kept unmarked
- `merged cell` — a `מיזוג`/span cell keeps its text in its own column (no
  colspan in the target)
- `note stream` — a note written with any note command other than `#הערה` /
  `#fnote` (tier, stream, side, content, source, endnote, `#מראה_מקום`) is
  kept as an ordinary footnote; its stream and tier are not carried

Deduplicated by (feature, detail), so at most one row per construct kind.

## Tests written (in-tree, NOT run — writer-only task)

All in `ksav/engine/src/docformat.rs::tests` (seven new test functions listed
above). The existing tests keep their expectations (`convert` reads the
answer's `text`; the new `warnings` field does not disturb them).

## Checks actually run (no compiler, per task)

- `rustfmt --edition 2021 --check` on `ksav/engine/src/docformat.rs`:
  it parsed and the diff shown was formatting only; then formatted with
  `rustfmt --edition 2021`.
- No `cargo build`/`check`/`test`/`clippy`, no `npm test`, no `tsc`.

## Not run / left to the batch

- The seven new tests were not compiled or executed. Type risks are low (the
  new struct is a plain two-`String` `serde::Serialize` derive and all
  helper signatures are updated in the one file) but they are unverified until
  the batch build.

## UI needed (not done here)

- `FormatAnswer` in `ksav/app/src/api.ts` does not declare the new `warnings`
  array yet (the answer is JSON so nothing breaks; the field is simply ignored).
- No screen shows the format answer's `warnings` — `exports.ts::inDialect`
  returns only `text`. The design pass should extend `FormatAnswer` with
  `warnings?: DocxWarning[]` and, beside the status line like the Word route,
  show one sentence when an Org/Markdown/plain-text export kept words another
  format could not mark (parallel text, note stream, underline in Markdown).
  No new buttons or dialogs are needed; the File → Export entries already
  exist.

## Notes / deliberately not changed

- `#מחיקה` (deleted) and `#הערת_עורך` (editor comment) are still dropped in
  export: an export is the accepted document (existing decision from the old
  `interchange.ts`, carried into the engine). The text of `#מחיקה` is the thing
  the writer deleted.
- `#מונה` (a live counter) is still not resolved at export time; its name is
  not a value. Left as it was.
- The docx/ODT/EPUB writers were not touched: the two earlier reports cover
  them and the spot-check found no silent drop beyond their documented,
  warned gaps (side/region notes as footnotes, parallel texts one after the
  other, raw/foreign source as text).
