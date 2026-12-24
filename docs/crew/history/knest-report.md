# knest report — notes on notes survive export at any depth

Worktree: `~/.cache/ksav-crew/w-knest` (branch `work/knest`).
No cargo, build or test run was possible, per the task rule: types and
signatures were read from the code and the edited files were syntax-checked
with `rustfmt --edition 2021 --check` (parse only, no diff applied).

Commits (one per format):
- `c28c6fa5` feat(docx): keep a note inside a note as a numbered child note
- `54dd0ec5` feat(odt): keep a note inside a note as a numbered child note
- `1701c73e` feat(epub): nest a note inside a note as a real note
- `a4d9b742` fix(markdown,org,plain): keep a note's body inside its definition
- `f3cefc5a` test(latex): a note four deep keeps every level once and in order
- `7c3b05b8` test(context): a note four deep keeps every level once and in order

## Spec facts the design rests on

- **Word (OOXML)**: Word does not support a footnote inside a footnote; a
  `w:footnoteReference` inside a footnote body is not a structure Word
  renders or writes. The nearest native structure that keeps marker, number,
  order and a two-way link is a numbered marker (a hyperlink) into a second
  note series gathered under the parent.
- **ODF (ODT)**: `<text:note>` footnotes do not nest in the ODF word
  processors (LibreOffice refuses a footnote inside a footnote). Same
  solution: a child-note series gathered under the parent's
  `<text:note-body>`, linked both ways through bookmarks and `<text:a>`.
- **EPUB 3 (XHTML)**: `aside epub:type="footnote"` has no nesting
  restriction, so a note inside a note is a real note in the same series.

## What changed

### Word (`ksav/engine/src/model/docx.rs`, `c28c6fa5`)

- `Exporter` carries a `note_stack: Vec<NoteFrame>`: each open note's label
  (`1`, `1.1`, `1.1.1`, …), its child counter and the child notes gathered
  under it.
- A top-level note is written as before (`<w:footnote w:id="N">`), and any
  nested notes written while it is open are appended to its body before the
  `</w:footnote>`.
- A note inside a note (`write_child_note`):
  - is the next child of its immediate parent, numbered `parent.n` per
    parent, recursively, so depth 4+ is `1.1`, `1.1.1`, `1.1.1.1`;
  - its marker at the place it was written is a superscript
    (`FootnoteReference` run style) `<w:hyperlink w:anchor="ksav_note_…">`
    wrapped in its own bookmark `ksav_note_ref_…`;
  - its text is gathered under the parent's note body as ordinary footnote
    paragraphs (same `FootnoteText` style), its first paragraph opening with
    the child's bookmark `ksav_note_…` and a superscript hyperlink back to
    `ksav_note_ref_…`;
  - still emits the `nested note` warning (now saying what was done instead
    of flattening), so the existing warning tests keep their feature name.
- A list, table, bold run or another note inside such a note is written by
  the normal block/inline writers, so structure is kept at any depth.
- The old `flow_text` flattening branch and its `next_mark` fudge are gone;
  index marks inside nested notes are now emitted and anchored normally.

### ODT (`ksav/engine/src/model/odt.rs`, `54dd0ec5`)

Same shape as Word, in ODF terms:
- `note_stack: Vec<NoteFrame>`; only an outer note is a `<text:note>`.
- A child note's marker is `<text:bookmark text:name="ksav_note_ref_…"/>`
  plus `<text:a xlink:href="#ksav_note_…"><text:span
  text:style-name="Superscript">parent.n</text:span></text:a>`.
- Its text is gathered under the parent inside `<text:note-body>` as its own
  `<text:p>` starting with the `ksav_note_…` bookmark and a superscript link
  back to `ksav_note_ref_…`, followed by its ordinary blocks.
- The `in_note` flag (only read by the old flattening branch) and the
  `flow_text` flattening are removed.

### EPUB (`ksav/engine/src/model/epub.rs`, `1701c73e`)

- The nested-note flattening branch is removed. Every note, at any depth,
  gets its own `note_count` id, a `noteref` `<a epub:type="noteref"
  id="fnrefN" href="#fnN">[N]</a>` at the marker, and an `<aside
  epub:type="footnote" id="fnN">` with the back link.
- Asides are inserted into the chapter's note list at the parent's position
  (inner asides after the outer one), so numbering and reading order follow
  the document.
- EPUB no longer warns `nested note`; the existing
  `what_epub_has_no_equivalent_for_keeps_its_text_and_warns` test was
  updated to assert that absence.

### Markdown / Org / plain (`ksav/engine/src/docformat.rs`, `a4d9b742`)

Audit finding: a note body containing a list/table/multi-line block was
collected with newlines intact but written back unindented, so continuation
lines escaped the footnote definition to the top of the document (in Org a
line-start note with a multi-line body was also written as the one-line
`[fn::…]` form, which cannot hold a block).

Fixed:
- `Dialect::notes` indents continuation lines: 4 spaces in Markdown, 2 in
  Org.
- An Org note at line start uses the inline `[fn::…]` form only when its
  body is a single line; otherwise it is a normal definition.
- Nested notes already survived in text dialects (inner note collected and
  referenced inside the outer note's text/definition); no cap found. Plain
  text wrote nested notes inline inside the outer `( … )` already.

### LaTeX and ConTeXt

Audited the nested-note paths: both already hoist inner note text after the
outermost note at any depth (`latex.rs` `depth` + `hoisted` slots;
`context.rs` `depth` + `ksavinnerN` + `\setnotetext`). No cap found. Added
depth-4 tests in `ksav/engine/tests/latex.rs` and
`ksav/engine/tests/context.rs`.

### HTML

The HTML export is Typst's reflowable HTML (`compile_html`), where the Typst
prelude nests notes without restriction; `tests/assets.rs` already covers a
note inside a table inside a note (`nested note body lost` test). No engine
change needed.

## Tests added

- `docx.rs`: `a_note_inside_a_note_keeps_its_number_marker_and_links_four_deep`
  (only one `w:footnote`, no `w:footnoteReference` inside it, labels
  `1.1`/`1.1.1`/`1.1.1.1`, marker and back-link bookmarks/hyperlinks, text
  order, warning) and
  `a_list_a_table_and_a_nested_note_inside_a_note_keep_their_structure`.
- `odt.rs`: the matching two tests (one `<text:note>`, `ksav_note_*` and
  `ksav_note_ref_*` bookmarks and `xlink:href` links both ways, Superscript
  labels, text order, list/table/Strong inside a note).
- `epub.rs`: `a_note_inside_a_note_is_a_real_note_four_deep` (fnref/fn 1..4,
  back links, aside order, text order, no `nested note` warning) and
  `a_list_a_table_and_a_nested_note_inside_a_note_keep_their_structure`.
- `docformat.rs`: `notes_four_deep_keep_every_level_in_markdown_org_and_plain`
  and `a_list_inside_a_note_stays_inside_the_definition`.
- `tests/latex.rs`, `tests/context.rs`: depth-4 ordering tests.

## Not done / not verified

- Per the task rule, no `cargo build`, `cargo test` or `cargo clippy` was
  run. The changes are syntax-checked only; the new tests were written
  against the existing helpers and expected XML/markup by reading the
  writers, not by executing them.
- Word and ODT cannot nest a native note inside a note, so those two formats
  use the per-parent child-note series gathered under the parent (described
  above) and keep the `nested note` warning naming that choice. Whether a
  given Word version renders the bookmark/hyperlink markers exactly as
  intended was not verified here (no build).
- Nested-list depth in Word remains capped at Word's 9 `ilvl` levels
  (format limit, unchanged); no note-related cap remains.
