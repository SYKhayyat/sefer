# xcheck report — #482 (will the new .docx, ODT and EPUB exports open?)

Status: DONE (writer-only task). Branch `work/xcheck`, working tree clean, 4 commits on top of `63ae6f13`
(`work/kmerge`). Nothing was compiled, per the task; everything written is unrun.

## Audit

Read `ksav/engine/src/model/{docx,odt,epub,package}.rs` after the kexport fixes and checked them against
OOXML (ECMA-376 / WordprocessingML), ODF 1.2 and EPUB 3:

- **Zip / storage:** `mimetype` is first and stored for ODT and EPUB, no extra field, no compression;
  DOCX has `[Content_Types].xml` first. Deflate + CRC32 verified by the in-tree readers.
- **Content types and relationships:** every DOCX part has its Override or Default, every relationship
  target exists (`styles`, `settings`, `numbering`, `footnotes`, header/footer, images), footnotes part
  type and `word/_rels/footnotes.xml.rels` are consistent; OPF manifest lists every OEBPS file and every
  item exists.
- **Namespaces:** `w`, `r`, `wp`, `a`, `pic` on the Word parts; `office`, `style`, `text`, `table`,
  `draw`, `fo`, `svg`, `xlink` on ODT content/styles, `office`/`meta`/`dc` on meta; container, OPF,
  XHTML and nav declare the XHTML, OPF and `epub` namespaces they use.
- **Escaping / illegal characters:** `& < >` and quotes in attributes; C0 controls, U+FFFE and U+FFFF
  dropped in both text and attributes; XML line-ending normalisation (`\r` before `\n`) handled.
- **Bidi/RTL for Hebrew:** Word `w:bidi`/`w:rtl`/`w:bidiVisual` + `w:lang w:bidi`, ODT `style:writing-mode`
  and `fo:text-align`, EPUB `dir="rtl"` and (now) the spine direction; pointed Hebrew crosses unchanged.
- **Footnote parts:** Word separators (-1/0), ids from 1, `FootnoteReference` style, footnote text style,
  rels and content type all present; nested notes flattened with a warning in all three.

## Fixed (each with a test; tests written, not run)

1. **928d81a9** `fix(engine): the EPUB links forward across chapters and turns right-to-left (#482)`
   - A reference written before its anchor's chapter was emitted as a bare `#ksav_ref_N` and pointed at
     nothing. Every reference is now written as a fragment and rewritten to `chapterK.xhtml#ksav_ref_N`
     once all chapters (and their anchors) exist, so forward and backward links both resolve.
   - `<spine page-progression-direction="rtl">` for a Hebrew book; without it a reader pages a Hebrew
     book backwards. LTR books keep `<spine>`.
   - Tests: `a_forward_reference_links_into_the_later_chapter`,
     `the_spine_runs_right_to_left_for_a_hebrew_book`.
2. **f827ee6c** `fix(engine): the ODT keeps a space that crosses an inline boundary (#482)`
   - ODF collapses white space across inline element boundaries; the writer decided whether a space
     needed `<text:s>` from `out.ends_with(' ')`, which a `</text:span>` hid. A per-paragraph
     `last_space` flag now tracks the collapsible space across spans.
   - Test: `a_space_between_two_inline_spans_is_not_collapsed`.
3. **0543f2f7** `fix(engine): the Word body closes with a paragraph after a table or when empty (#482)`
   - Word writes a paragraph after a table and repairs a body with no paragraph; the writer now appends
     `<w:p/>` when the body is empty or ends with `</w:tbl>`.
   - Test: `the_body_closes_with_a_paragraph_after_a_table_or_when_empty`.
4. **fc22b835** `test(app): a rule that opens the docx, odt and epub exports in LibreOffice and epubcheck (#482)`
   - `ksav/app/test/rules/exportopen.mjs`: exports one Hebrew sample (heading, marks, note, lists,
     table, image, cross-chapter reference) through `/docx`, `/odt`, `/epub`; converts .docx and .odt
     with `libreoffice`/`soffice` to text and checks the Hebrew words survive; runs `epubcheck` on the
     .epub. With neither program on PATH it prints one loud `✗ … skipped` line and exits 2 (measured
     nothing); with only one, it names the packages it could not check. Uses `judge("exportopen", …)`.

## Checks actually run (no compiler, per task)

- `rustfmt --edition 2021 --check` on `model/docx.rs`, `model/odt.rs`, `model/epub.rs`: exit 0.
- `node --check ksav/app/test/rules/exportopen.mjs`: clean.
- `git status`: clean after the four commits.

## Not run (stated plainly)

- No `cargo build`/`check`/`test`/`clippy`, no `npm test`, no `tsc` — forbidden by the task; the batch
  compiles everything. The new Rust tests are written but unrun.
- `exportopen.mjs` was not run: it needs the release engine binary, which is not built in this
  worktree, and `epubcheck` is not installed on this machine (LibreOffice is).

## UI needed

No new buttons or screens. The File → Export entries for Word (.docx), OpenDocument text (.odt) and
EPUB book (.epub) already exist from the kexport work; nothing in this audit changes what the user
sees. If the design pass wants one "Export…" dialog rather than three menu rows, that belongs there.
