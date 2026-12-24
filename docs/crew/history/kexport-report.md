# kexport report — #482 (verify the new .docx, ODT and EPUB export)

Status: DONE (writer-only task). Branch `work/kexport`, working tree clean, 7 commits on top of `b98acdc7`.
Nothing left to write in the tree; this report and the done file were all that remained after the interruption.

## Commits (oldest first)

1. **f079c938** `feat(engine): a real .docx export written from the document model (#482)`
   `model/docx.rs`: OOXML writer over the `Document` tree — `[Content_Types].xml`, `_rels/.rels`,
   `docProps/core.xml` + `app.xml`, `word/document.xml`, `word/_rels/document.xml.rels`,
   `word/styles.xml`, `word/settings.xml`, `word/numbering.xml`, `word/footnotes.xml`, media parts.
2. **8d4153e3** `feat(app): Word export writes a real .docx through /docx; clipboard stays an HTML paste (#482)`
   App side of `/docx`: `exports.ts` hands over the real package, i18n en/he, README, tests.
3. **0e4e50a3** `feat(engine): ODT and EPUB export from the document model, with menu entries (#482)`
   `src/odt.rs`, `src/epub.rs` services (+ registry rows in `services.rs`, regenerated `services.gen.ts`,
   `sw-services.gen.js`, `ksav-services.el`, `facts.gen.json`), `model/odt.rs`, `model/epub.rs`,
   shared `model/package.rs` (zip writer with stored-first `mimetype`, XML escapes, image reads,
   model helpers), File → Export menu entries and tests.
4. **8f2b7887** `fix(engine): the Word package writes its breaks, tabs and empty cells as WordprocessingML (#482)`
   `<w:br/>`/`<w:tab/>` moved inside `<w:r>`, `\r` before `\n` stripped, empty `w:tc` gets `<w:p/>`,
   CT_RPr order (`w:u` before `w:shd`), inline/chunk anchors write their bookmark.
5. **c8b36b74** `fix(engine): the ODT package keeps its spaces, its header rows and its anchors (#482)`
   space runs as `<text:s text:c="n"/>`, `\r` stripped, only leading header rows in
   `table:table-header-rows`, anchor inside an inline flow writes `<text:bookmark/>`, `has_visible`
   counts anchors, dead `Props` removed.
6. **ced93903** `fix(engine): the EPUB package links across chapters and keeps a URN and a thead (#482)`
   ASCII `urn:ksav:` identifier (slug ≤24 + FNV-1a), one leading `<thead>` only, lone anchor keeps
   `<span id="ksav_ref_N"></span>`, cross-chapter references link `chapterK.xhtml#ksav_ref_N`,
   `white-space: pre-wrap` so spaces survive, font name stripped for CSS, dead `Props` removed.
7. **1f3519c9** `fix(engine): heading alignment in ODT, and no non-characters in any XML (#482)`
   ODT heading `יישור` gets a paragraph style inheriting `Heading_20_N` with `fo:text-align`;
   `escape_text`/`escape_attr` drop U+FFFE/U+FFFF as well as C0 controls (package.rs and docx.rs copy).

## Tests written (in-tree, NOT run — writer-only task)

- `model/docx.rs` (`mod tests`): package parts/content types/rels, footnotes, numbering, styles,
  breaks/tabs/empty cells/run-property order, pointed Hebrew in an RTL run with `w:bidi`/`w:rtl`.
- `model/odt.rs` (`mod tests`): zip order + stored `mimetype`, manifest, space run, data-then-header
  table, lone anchor bookmark, pointed Hebrew unchanged, right-aligned heading style.
- `model/epub.rs` (`mod tests`): stored-first `mimetype`, container/OPF/nav, ASCII identifier,
  data-then-header table has no `<thead>`, lone anchor id, two spaces survive, cross-chapter link,
  stylesheet keeps spaces.
- `src/docx.rs`, `src/odt.rs`, `src/epub.rs` service tests, plus app tests in
  `ksav/app/test/exports.test.mjs` and `services.test.mjs`.

## Checks actually run in this session (no compiler, per task)

- `rustfmt --edition 2021 --check` on every changed Rust file: exit 0 (parses, formatting clean).
- `node --check` on every changed JS/MJS file (`sw-services.gen.js`, `exports.test.mjs`,
  `rules/surfaces.mjs`, `rules/wordimport.mjs`, `services.test.mjs`, `pagerange.test.mjs`): clean.

## Not run (stated plainly)

- No `cargo build`/`cargo check`/`cargo test`/`cargo clippy`, no `npm test`, no `tsc`, no generator
  run — forbidden by the task and memory limits; the batch compiles everything.
- No real Word / LibreOffice / `epubcheck` open of a produced file; verification was by reading the
  writers against OOXML, ODF and EPUB 3 and by the package-content tests above.

## UI needed

Menu entries already exist from commit 0e4e50a3: File → Export → OpenDocument text (.odt) and
EPUB book (.epub), beside Word (.docx), with icons (`file-text`, `book`), en/he labels and status
lines (`odtWrote`, `epubWrote`), and pagerange placement (`noPagesReflow`). No further buttons or
screens are needed for this task; anything design wants beyond that (e.g. a single "Export…" dialog)
belongs to the one design pass.
