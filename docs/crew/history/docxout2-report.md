# #482 — real Word (.docx), ODT and EPUB exports in the app (`work/ds14-docxout`)

## State

- Branch `work/ds14-docxout`, three commits, nothing pushed, working tree clean:
  - `f079c938` — `feat(engine): a real .docx export written from the document model (#482)`
    (engine half of step 1; see `docxout-report.md`).
  - `8d4153e3` — `feat(app): Word export writes a real .docx through /docx; clipboard
    stays an HTML paste (#482)` (app half of step 1).
  - `0e4e50a3` — `feat(engine): ODT and EPUB export from the document model, with menu
    entries (#482)` (step 2, the work that was uncommitted when the machine froze).
- **Nothing was compiled or tested in this session.** The resume note said not to run
  cargo (memory is short) and the task rules forbid `cargo build/check/clippy/test`,
  `npm test` and `tsc`. `model/epub.rs`, `model/odt.rs`, `model/docx.rs` tests, the
  `/docx`, `/odt`, `/epub` service tests and the app's `exports.test.mjs` additions are
  all written but **unrun**. The first thing the batch should run is
  `cargo test --lib model::odt model::epub model::docx odt:: epub:: docx::` and
  `node app/test/run.mjs exports services pagerange header`.

### What was run (no cargo, no npm, no tsc)

- `rustfmt --edition 2021 --check` on `odt.rs`, `epub.rs`, `model/odt.rs`,
  `model/epub.rs`, `model/package.rs`, `docx.rs`, `lib.rs`, `model/mod.rs`,
  `services.rs` — all parse and are formatted (exit 0).
- `node app/tools/emit-services.mjs --check` → "services up to date".
- `node app/tools/emit-emacs.mjs --check` → "emacs services up to date".
- `node --check` on `app/public/sw-services.gen.js`, `app/test/exports.test.mjs`,
  `app/test/pagerange.test.mjs`, `app/test/services.test.mjs`,
  `app/test/rules/surfaces.mjs` — all parse.
- `node app/tools/icons.mjs --check` could **not** run: `@tabler/icons` is not installed
  in this worktree (`node_modules` absent). Checked by hand instead: the two icon names
  added to `ICON_OF` (`exportOdt: "file-text"`, `exportEpub: "book"`) are both already in
  the generated `icons.gen.ts` table (they were used by `exportText` and `תת_שער`), so
  the generator's sorted name set does not change and its `--check` should pass.
- Read the changed Rust against the real model types before committing: `Value::Align` /
  `Align::name()`, `Unit`, `Measure`, `Image.asset`, `Foreign.source`, `Engine::name()`,
  `Note.channel`/`region`, `Placement::hebrew()`, `Document::line_of_offset`,
  `Document::read` / `read_with_parts`, `DocConfig` fields (`font`, `size_pt`,
  `margin_*_cm`, `gutter_cm`, `columns`, `numbering`, `header`/`footer`/`header_odd`/
  `footer_odd`, `head_align`, `two_sided`, `text_align`, `justify`, `line_spacing_em`,
  `para_spacing_em`, `first_line_indent_em`, `keywords`, `title`, `author`),
  `crate::effective_lang`, `crate::sanitize_text_align`, `crate::sanitize_head_align`,
  `crate::geometry::sheet_cm_of`, `heading::is_settings`, `paint::painted`,
  `parallel::sides`, `capability::describe`, `girsa_hebrew::is_hebrew_letter`/`is_mark`,
  `Asset.bytes` (`Arc<Vec<u8>>`), and that every command name used in the new tests
  exists in `model/vocab.rs` or is handled in `model/heading.rs`.
- Verified by reading the fences the new app entries touch: `header.test.mjs` ("every
  export is addressable" — `PLACED` from `ACTION_PLACE`), `surfaces.mjs` (`NO_KEY` must
  be a registry id; the registry is built from `EXPORTS` in `actionsurface.ts`),
  `services.test.mjs` (every `Backend` method declared ↔ driven ↔ a service in
  `SERVICES`: `odt`/`epub` are declared in `api.ts`, driven in `CALLS`, and in
  `services.gen.ts`), `icons.mjs` (names above), `pagerange.test.mjs`, `explore.mjs`
  (`isExport` matches any id starting with `export`).

## Step 1 (committed before the freeze; no further change in this session)

- `POST /docx` (`engine/src/docx.rs` + `model/docx.rs`) writes a real OOXML package from
  the document model; `Export Word` in `app/src/exports.ts` calls it through
  `runtime.backend.docx(...)`, decodes `docx_base64` to a `Blob` and hands over
  `<stem>.docx` with the Word MIME type. The old HTML-in-`.doc` path is gone.
- Menu label `exportWord` is `Word (.docx)` / `Word ‏(.docx)`; the old
  `wordIsHtml`/`wordNoHtml`/`wordFlattenNote`/`wordKeepsEverything`/`wordLoses*` strings
  were replaced by `wordWrote`, `exportWarnings` (count of things the format has no
  equivalent for), and `exportFailed`. Both dictionaries carry the same keys.
- `docx` warnings from the service (`feature`, `detail`, optional `line`) are mapped to
  the status line with the count and to the status tooltip one per line
  (`warningLines`), replacing the old document scan.
- `copyForWord` is still the HTML paste and says so: `copiedForWord` reads "Copied as
  HTML — paste into an open Word document." (he: "הועתק כ‑HTML — הדביקו במסמך Word פתוח."),
  and `copyFailed` points at `"Word (.docx)"`. `ksav/README.md` says the same.
- Emacs `ksav-docx` helper, README rows, `facts.gen.json`, generated service files,
  `api.ts` (`DocxAnswer`/`DocxWarning`/`Backend.docx`), `transports.ts`
  (`ServiceClient.docx`), `exports.test.mjs` Word block.

## Step 2 — ODT and EPUB (commit `0e4e50a3`)

### `ksav/engine/src/model/package.rs` (new, shared)

What the three package writers share: `Warning`, `Exported`, `push_warning`, the zip
writer (`ZipEntry::xml`/`binary`/`stored`, `zip_package` with `flate2` raw deflate and
`flate2::Crc` — no new dependency), `escape_text`/`escape_attr`, `image_kind`/
`image_size` (PNG/JPEG/GIF/BMP), `ParaShape`/`single_call`/`para_shape`/`align_option`/
`list_start`/`measure_option`/`measure_cm`/`has_visible`/`has_hebrew`, `flow_text`/
`inline_text`/`call_text`, `channel_placements`, `lang_tag`, `image_asset` (missing or
unsupported image → `[name]` text + `image` warning) and `page_box`.
`model/docx.rs` keeps its own copy of these helpers (it was written first and is
untouched here so the unrun docx tests keep their exact bytes); the report from the
first task already names unifying them as follow-up.

### `ksav/engine/src/model/odt.rs` — OpenDocument text (1476 lines incl. tests)

Package: `mimetype` (stored first, as ODF requires), `META-INF/manifest.xml`,
`content.xml`, `styles.xml`, `meta.xml` (title, creator, keywords, language,
generator), `Pictures/imageN.*`.
Model coverage: paragraphs; `#כותרת1`–`#כותרת6` as `<text:h text:outline-level>`;
marks as character styles (`Strong`, `Emphasis`, `Underline`, `Strike`, `Highlight`
or a per-colour `Highlight_XXXXXX` automatic style, `Superscript`, `Subscript`,
`SmallCaps`); bullet/decimal/Hebrew lists as `L1`/`L2`/`L3` styles with nine levels,
nested lists inside list items, and a starting number on the first `text:list-item`
(`text:start-value`, from `start`/`התחלה`); tables with `table:table`, column repeat,
`table:table-header-rows` for rows with header cells, `HeaderCell`/`TableCell` styles,
`table:number-columns-spanned` plus `table:covered-table-cell` for `Cell.span > 1`, and
a guaranteed trailing paragraph; notes as `text:note`/`text:note-citation`/
`text:note-body` footnotes; images as `draw:frame`/`draw:image` with `רוחב`/`גובה`
honoured (percentages of the text block included); anchors as `text:bookmark`
(`ksav_ref_N`); references as `text:bookmark-ref`; `#מעבר_שורה` → `<text:line-break/>`,
`#מעבר_עמוד` → paragraph with `fo:break-before="page"`, `#קו_מפריד` → bottom border,
`#מרכז`/`#ימין`/`#שמאל` → alignment paragraph styles, `#שער`/`#תת_שער` → centred
Heading 1/2. Page setup (paper, per-edge margins after the RTL inner/outer swap,
gutter, columns, writing mode `rl-tb` or `lr-tb`), running head and foot (with a
`text:page-number` field when numbering is on and no footer text is set), document
defaults with complex-script font name and size.

Warnings (once per distinct feature/detail, with the source line where the node has a
span), same feature names as `/docx`: `note channel`, `region note`, `region shown`,
`nested note`, `parallel text`, `Typst source` (with `capability::describe`), `<Engine>
escape block`, `#<command>`. Text is always kept.

### `ksav/engine/src/model/epub.rs` — EPUB 3 (1307 lines incl. tests)

Package: `mimetype` (stored first), `META-INF/container.xml`, `OEBPS/content.opf`
(EPUB 3.0, nav item, chapters in spine, images in manifest, `dcterms:modified`),
`OEBPS/nav.xhtml` (`epub:type="toc"`), `OEBPS/style.css`, `OEBPS/text/chapterN.xhtml`,
`OEBPS/images/imageN.*`. Chapters split at top-level level-1 headings, each titled from
its first heading (falling back to the document title, then "Chapter N").
XHTML `dir`/`xml:lang`/`lang` from the document; `<strong>`, `<em>`, `<u>`, `<s>`,
`<mark>` or `<span style="background-color:#…">`, `<sup>`, `<sub>`, span.smallcaps;
`<ul>`, `<ol>` (with `start`), `<ol class="hebrew">`; `<table>`/`<thead>`/`<th>`/`<td>`
with `colspan`; images as `<img src="../images/…">`; anchors/references as
`<span id="ksav_ref_N">` / `<a href="#ksav_ref_N">`. Notes: a `<a epub:type="noteref"
id="fnrefN" href="#fnN">[N]</a>` at the reference site, collected at the end of the
chapter as `<aside epub:type="footnote" id="fnN">` with a back-link (nested notes keep
their text inside the outer aside and warn). Same warning feature set as ODT.

### `ksav/engine/src/odt.rs`, `epub.rs` — `POST /odt`, `POST /epub`

Same shape as `docx.rs`: `{body | text, parts?, …DocConfig, assets?, fonts?}` through
`wire::read_document` (so `#כלול` expansion and print cleaning are the services' own),
`Assets::from_request`, `Document::read_with_parts`, answer
`{ok, mime, odt_base64|epub_base64, warnings[]}`, MIME
`application/vnd.oasis.opendocument.text` / `application/epub+zip`, wrong `from`/`to`
and missing body refused in both languages; tests included.

### Plumbing and app side

- `services.rs` rows for `odt` and `epub` (`Work`, `All`) and `facts.gen.json` entries
  (28 services); regenerated `app/src/services.gen.ts`, `app/public/sw-services.gen.js`,
  `editors/emacs/ksav-services.el` (both `--check` tools pass).
- `api.ts`: `OdtAnswer`/`EpubAnswer` (reusing the `DocxWarning` shape) and
  `Backend.odt`/`Backend.epub`; `transports.ts`: `ServiceClient.odt`/`epub` (shared by
  HTTP, Tauri and wasm).
- `exports.ts`: `exportOdt()` / `exportEpub()` — same path as `exportWord`: backend
  call with `{...docConfig(), ...exportConfig()}` and `officeAssets(body)`, decode
  `odt_base64`/`epub_base64`, hand over `<stem>.odt` / `<stem>.epub` through
  `handOverPackage` (status `odtWrote`/`epubWrote`, or `exportWarnings` with the count
  and `warningLines` on the status tooltip). `fileKind` labels for `odt`/`epub`.
- Menu entries follow the existing ones: `header.ts` `EXPORTS` gains `exportOdt` and
  `exportEpub` right after `copyForWord`; `appheader.ts` `EXPORT_RUN`; `placement.ts`
  `ACTION_PLACE` in `file`/`export`; `icons.ts` `ICON_OF` (`file-text`, `book`);
  `pagerange.ts` reasons (`noPagesReflow`); `i18n-en`/`i18n-he` labels
  `OpenDocument text (.odt)` / `EPUB book (.epub)` and the two status sentences;
  `rules/surfaces.mjs` `NO_KEY` rows.
- Emacs: `ksav-odt` / `ksav-epub` helpers in `ksav-engine.el` (library calls, no key),
  README service table rows; `ksav/README.md` service rows and export-menu bullet.

### Tests added (all unrun)

- `model/odt.rs::tests`: the package holds every part (`mimetype` first and stored,
  CRC/size checked with a test-local zip reader, `content.xml`, `styles.xml`,
  `meta.xml`, manifest, `Pictures/image1.png`), the expected ODF markup for headings,
  all marks, three list kinds (with `text:start-value="3"` on a numbered list's first
  item), table header rows, footnote, bookmark/reference, image, rule, page break,
  alignment and centred heading, `& <` escaping; styles, manifest and meta checks;
  warnings-and-kept-text for side/region/nested notes, `#הצג_אזור`, `#לטך`,
  `#גופן_שונה`, raw `$x^2$`; missing image `[missing.png]` text + warning and a real
  embedded image.
- `model/epub.rs::tests`: the package holds every part (`mimetype` stored first,
  container, OPF, nav, CSS, chapter1, image), the chapter XHTML markup for the same
  document (headings, marks, noteref/aside pair and back-link, lists incl.
  `<ol start="3">` and `<ol class="hebrew">`, table/thead/th/td, bookmark/reference,
  `<img>`, escaping, rule/page-break, centred heading, `dir="rtl"`, `xml:lang="he"`),
  OPF metadata/manifest/spine, nav entries, CSS direction and font, container
  `full-path`; a second test that two top-level `#כותרת1` headings make two chapters
  with their own nav entries and spine refs; warnings-and-kept-text; missing image.
- `odt.rs::tests` and `epub.rs::tests`: service answer is base64 with `PK\x03\x04`,
  right MIME and a `warnings` array; missing body refused bilingually; malformed JSON
  and a wrong `from`/`to` refused.
- `app/test/exports.test.mjs`: a table-driven block for `exportOdt`/`exportEpub` —
  file extension, MIME type, `odtWrote`/`epubWrote` status with class `ok`, warning
  case (`exportWarnings` count + `2: #טבלה` on the status tooltip, class `warn`), and
  refusal (no file, class `err`); the label check now requires `(.odt)` and `(.epub)`
  in both languages.
- `app/test/services.test.mjs`: `CALLS` rows for `odt` and `epub`.
- `app/test/pagerange.test.mjs`: both reasons `noPagesReflow`.

### One correction made in this session

In `model/odt.rs::write_list`, `text:start-value` was written on `<text:list>` and a
`text:level` attribute was written on nested lists. In ODF 1.2 `text:list` has neither:
nesting is the level (a nested `<text:list>` inside a `<text:list-item>`), and the start
value belongs on the list's first `<text:list-item>`. Both were corrected (string
formatting only) and the ODT test now uses `#ממוספרת(התחלה: 3, …)` and asserts
`<text:list-item text:start-value="3">`. `rustfmt --check` re-run clean.

## UI needed — for the design pass (not done as design work here)

The task said no user interface changes beyond menu entries following the existing ones,
which is what was done. The design pass should review:

1. The two new labels sit in the same File → Export group as Word
   (`OpenDocument text (.odt)`, `EPUB book (.epub)`), in the order PDF, Word, Copy for
   Word, ODT, EPUB, HTML, …. Short descriptions/tooltips (if the menu has per-item
   hints elsewhere) are not written; the labels and the two status sentences
   (`odtWrote`, `epubWrote`, and the shared `exportWarnings`/`exportFailed`) are.
2. Icons: `file-text` (shared with plain text) and `book` (shared with `#תת_שער`) were
   chosen because both are already in the Tabler subset; the design pass may want a
   distinct ODT/EPUB icon (that means adding a name to `ICON_OF` and running
   `node tools/icons.mjs`).
3. Whether the status line for an EPUB/ODT with warnings should also mention that the
   file is still complete — today it reuses the generic `exportWarnings` sentence.
4. `copyForWord` stays an HTML paste and says so; no `.odt`/`.epub` clipboard route was
   added.

## Known gaps / things to check when the batch builds

- **Uncompiled Rust.** The main risks are type/borrow details in `model/odt.rs` and
  `model/epub.rs` (both ~1,300–1,500 lines) and exact ODF/EPUB markup that readers
  tolerate. `rustfmt` parsed every file; the unit tests are the first check.
- **Unrun app tests.** `exports.test.mjs`, `services.test.mjs`, `pagerange.test.mjs`,
  `rules/surfaces.mjs` were not executed (`npm test` is forbidden here).
  `icons.mjs --check` needs `node_modules` and could not be run (checked by hand).
- **`model/docx.rs` still has its own copies** of the zip writer, escapes and model
  helpers that `model/package.rs` now holds (and its own `Warning`/`Exported`). ODT and
  EPUB use `package.rs`. Lifting `docx.rs` onto `package.rs` is a follow-up change with
  its own build.
- **EPUB `start` on `<ol>`** is HTML5 and accepted by EPUB 3 readers; the ODT side uses
  `text:start-value` on the first list item. Neither has been opened in a real reader
  (LibreOffice, Calibre, Thorium) in this session — worth doing on the first build.
- **ODT `style:num-format="א"`** is the standard single-character form for Hebrew
  numbering; verify LibreOffice shows א, ב, ג (it should; the same form is what
  LibreOffice writes).
- Notes in side/region/end channels become ordinary footnotes in all three packages and
  the warning states the placement that was changed; EPUB has no separate endnotes
  document.
- EPUB metadata is minimal: fixed `dcterms:modified` date
  (`2020-01-01T00:00:00Z`), identifier `urn:ksav:<title-slug>`, no cover, no EPUB 3
  validation run (`epubcheck` not run here). EPUB does not read `header`/`footer`
  (running heads have no meaning in a reflowable book).
- ODT `TableCol` column width is one fixed `2.5cm` style repeated for each column, so a
  table's columns are equal width regardless of content; `#טבלה` has no per-column width
  in the model today.
- Vertical merge (`Cell` has no row-span in the model) is not written by any writer;
  horizontal `Cell.span` is.
- The engine's `docx` service accepts `to: "doc"` as an alias; `odt`/`epub` accept only
  their own names.
