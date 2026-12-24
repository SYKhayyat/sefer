# #482 — a real `.docx` export in the engine (`work/ds14-docxout`)

## State

- Commit: `f079c938` — `feat(engine): a real .docx export written from the document model (#482)`
- Branch: `work/ds14-docxout`, one commit, nothing pushed.
- Working tree clean.
- Not built or tested, per the task rules: no `cargo build/check/clippy/test`,
  no `npm test`, no `tsc`. What *was* run:
  - `rustfmt --edition 2021` over every changed Rust file (`lib.rs`,
    `services.rs`, `model/mod.rs`, `docx.rs`, `model/docx.rs`) — parsed and
    clean.
  - `node tools/emit-services.mjs --check` and `node tools/emit-emacs.mjs
    --check` — both "up to date".
  - `node --check` on the changed `.mjs` and generated `.js`.
  - `facts.mjs`'s `disagreements()` (the `svc(` count against
    `facts.gen.json`) — `[]`.
- The new tests are written but **unrun**:

## What was added

### `ksav/engine/src/model/docx.rs` — the fourth backend

A pure writer over the same `Document` / `Flow` / `Block` / `Inline` tree as
`model/typst.rs`, `model/latex.rs` and `model/context.rs`. It never reads HTML
and never lays a page out; it writes an OOXML package directly.

Parts in the zip:

- `[Content_Types].xml`
- `_rels/.rels`
- `docProps/core.xml` (title, author, keywords) and `docProps/app.xml`
- `word/document.xml`
- `word/_rels/document.xml.rels`
- `word/styles.xml` (doc defaults, `Heading1`–`Heading6`, `FootnoteText`,
  `FootnoteReference`, `Hyperlink`)
- `word/settings.xml`
- `word/numbering.xml` (bullet, decimal and `hebrew1` abstract definitions,
  nine levels each; one `w:num` per list block, with `startOverride` when a
  list carries `start` / `התחלה`)
- `word/footnotes.xml` (separator and continuation-separator entries plus one
  real `w:footnote` per note)
- `word/header1.xml` / `word/footer1.xml` when the setup has a running head or
  foot (an empty footer with `numbering` on gets a real `PAGE` field)
- `word/media/imageN.{png,jpeg,gif,bmp}` for images that came in the request's
  assets, with a real DrawingML `w:drawing` and a relationship

Model coverage:

- Paragraphs, `#כותרת1`–`#כותרת6` and `#כותרת(רמה: …)` as `Heading1`–`Heading6`
  with `outlineLvl` and `keepNext`.
- Marks: bold (`Strong` too), italic (`Emphasis` too), underline, strike,
  highlight (Word's named yellow, or a `w:shd` fill when a colour option is
  present), superscript, subscript, small caps.
- Lists: bullet, numbered and Hebrew-numbered; nesting uses `ilvl` and each
  nested list is its own `w:num`.
- Tables: `w:tbl` with borders, fixed grid, `w:tblHeader` on rows with header
  cells, bold + shaded header cells, `w:gridSpan` for `Cell.span > 1`, and a
  guaranteed trailing paragraph in a cell.
- Notes: every `Inline::Note` becomes a real Word footnote —
  `w:footnoteReference` in the body, `w:footnoteRef` in
  `word/footnotes.xml` — including notes in lists, table cells and headings.
  Nested notes keep their text inside the outer footnote (warned).
- Images: PNG/JPEG/GIF/BMP read from the request assets; dimensions read from
  the file headers; `רוחב`/`גובה` (`width`/`height`) measures honoured,
  including percentages of the text block; one media part per asset even when
  repeated.
- Anchors and references: bookmarks (`ksav_ref_N`) and internal
  `w:hyperlink w:anchor` links.
- Page setup: paper size (`DocConfig` + `sheet_cm_of`), per-edge margins with
  RTL inner/outer sides, gutter, columns, and `mirrorMargins` for two-sided.
- RTL/Hebrew: `w:bidi` on every paragraph and on `sectPr`, `w:bidiVisual` on
  tables, `w:rtl` on every run whose text contains Hebrew, `w:rFonts` with
  `w:ascii`/`w:hAnsi`/`w:cs` on every run (plus `w:hint="cs"` on RTL runs),
  `w:szCs` beside `w:sz`, and `w:lang w:bidi="he-IL"` in the style defaults.

Text kept, warning reported (once per distinct feature/detail, with the source
line where the node has a span):

- RTL/side/region/end notes and channels: still written as ordinary Word
  footnotes; `note channel` / `region note` warning says which placement was
  changed.
- `ShowRegion`: warning `region shown`; the notes are already footnotes at
  their reference sites.
- A note inside a note: warning `nested note`; its text is appended to the
  outer footnote in parentheses.
- Raw Typst source (`BlockKind::Raw`, `Inline::Raw`): warning `Typst source`
  with `capability::describe(why)`; the source text is written literally.
- Foreign escape blocks: warning `LaTeX escape block` / `Context escape
  block`; the source is written as plain text.
- Calls with no Word equivalent: warning `#<command>` (or the document's own
  command); the call's content/text arguments are written as ordinary text.
  Handled without warning: `#מעבר_שורה`, `#מעבר_עמוד`, `#מרכז`, `#ימין`,
  `#שמאל`, `#שער` (Heading1, centred), `#תת_שער` (Heading2, centred),
  `#קו_מפריד` (paragraph bottom border), and settings/`הגדרות_*` calls that
  print nothing.
- Parallel texts: warning `parallel text`; left side then right side are kept
  in order.
- Missing asset: warning `image`; `[name]` kept as text. Unsupported image
  format (e.g. SVG): same, with its name kept.
- Channels, regions, `#let` definitions and comments print nothing, so they
  emit nothing and do not warn.

### `ksav/engine/src/docx.rs` — `POST /docx`

A `format`-style service, registered as:

`svc("docx", Post, "/docx", Work, All, crate::docx::docx_request)`

Request: the standard document request `{body, parts?, …DocConfig, assets?,
fonts?}`, with `text` accepted as an alias for `body` (so `{from: "ksav", to:
"docx", text}` works); a wrong `from`/`to` is refused in a sentence.

Answer:

```json
{
  "ok": true,
  "mime": "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
  "docx_base64": "<the zip>",
  "warnings": [{ "feature": "…", "detail": "…", "line": 12 }]
}
```

The service reads the document through `wire::read_document`, so `#כלול`
expansion, print cleaning (`strip_nikud`, `strip_taamim`, `shemos`) and the
document config are the same ones the compile/build services use.

### Sharing the zip/XML dependency with `work/ds7-docx`

Read `work/ds7-docx:ksav/engine/src/docx.rs` first. It uses `flate2` for raw
deflate and a small hand-written zip/XML reader; no `zip` crate was added for
Word import. This branch uses the same `flate2` (already in the engine’s
`Cargo.toml`) for the zip writer’s raw deflate and CRC32 (`flate2::Crc`) and
adds no dependency either. `work/ds7-docx` is **not** merged into this branch,
so its reader is not literally called here; the writer lives in
`model/docx.rs::zip_package` and could be lifted into a shared `zip`/`ooxml`
module when `work/ds7-docx` merges. The two branches therefore share the
dependency, not a new crate.

### Service plumbing and fences (no UI changes)

- `services.rs` row + `facts.gen.json` entry (26 services), regenerated
  `app/src/services.gen.ts`, `app/public/sw-services.gen.js`,
  `editors/emacs/ksav-services.el`.
- `app/src/api.ts`: `DocxAnswer`/`DocxWarning` types and `Backend.docx(...)`.
- `app/src/transports.ts`: `ServiceClient.docx(...)`, shared by HTTP, Tauri and
  wasm.
- `app/test/services.test.mjs`: a `docx` CALLS row so the registry fence sees
  it asked for by a client call.
- Emacs: a non-interactive `ksav-docx` helper in `ksav-engine.el` (no key
  binding, no menu) and a README table row; `ksav/README.md` service table row.
- `engine/src/model/mod.rs` and `lib.rs` module declarations.

## Tests added (unrun)

- `model/docx.rs::tests`:
  - `the_package_holds_every_part_word_opens`: builds a document with a
    Heading1/Heading2, all marks, bullet and numbered lists, a table with
    header cells, a footnote, an image, an anchor/reference, `#שער`, `#מרכז`,
    `#קו_מפריד`, `#מעבר_עמוד`, and escaped `& <` text; opens the zip with a
    test-local reader that checks every local header, uncompressed size and
    CRC; asserts every part exists, the PNG bytes are the media part, and the
    document contains the expected style/mark/list/table/footnote/drawing/
    bookmark/RTL/complex-script XML; checks styles, numbering, content types,
    relationships, core props; asserts no warnings.
  - `what_word_has_no_equivalent_for_keeps_its_text_and_warns`: side/region/
    nested notes, `#הצג_אזור`, `#לטך`, `#גופן_שונה` and raw math; asserts the
    text survives in document/footnotes and the expected warning features are
    present.
  - `a_missing_image_keeps_its_name_and_a_real_one_is_embedded`: `[missing.png]`
    text + warning and a real drawing/media part for the present image.
- `docx.rs::tests`: service answer is a base64 zip with the right mime and a
  `warnings` array; missing body refuses bilingually; malformed JSON and a
  wrong `from` refuse.

## UI work needed — deliberately NOT done here

No menu item, label, i18n string or `exports.ts` line was changed. The UI
design pass should:

1. Switch `exportWord` in `app/src/exports.ts` from `reflowableHtml` +
   `wordEnvelope` to `runtime.backend.docx(runtime.docText(), docConfig(),
   requestAssets())` (or the equivalent through `compile`/export config), decode
   `docx_base64` to a `Blob`, and hand over `<fileStem>.docx` with MIME
   `application/vnd.openxmlformats-officedocument.wordprocessingml.document`.
2. Change the menu label/description from the HTML-in-`.doc` wording to a real
   Word document (`.docx`); the current labels and status strings
   (`wordIsHtml`, `wordNoHtml`, `wordFlattenNote`, `wordKeepsEverything`,
   `wordLosesSide/Section/File`) should be reviewed/replaced together, because
   the “saved is HTML that Word converts” sentence is no longer true.
3. Map the service's `warnings[]` (`feature` + `detail`, with optional `line`)
   to the status line / warning surface, replacing `wordDegradations`'s
   document-scan approach. The warning feature strings emitted are:
   `note channel`, `region note`, `nested note`, `region shown`,
   `parallel text`, `Typst source`, `<Engine> escape block` (`LaTeX escape
   block`, `Context escape block`), `#<command>`, `image`.
4. Decide what `copyForWord` should do: the clipboard route still writes HTML
   for pasting into an open Word document; either keep that as a stated HTML
   paste or offer the generated `.docx` as a file. Keep `wordCost`'s
   “everything crosses over” wording in mind — with real footnotes, the
   apparatus statement changes.
5. No `app/src/exports.ts` or i18n edits were made in this commit on purpose.

## Known gaps / things to check when the batch builds

- Not compiled: the main risks are Rust type/borrow details in the new
  `model/docx.rs` (large file) and exact OOXML schema ordering Word tolerates.
  `rustfmt` parsed both files; the tests above are the first thing to run.
- `facts.gen.json` was edited by hand in the exact `serde_json` pretty shape
  (verified locally with Python against the parsed JSON) and `emit-services` /
  `emit-emacs` were run against it; `cargo test --test facts` is still the
  authority on the bytes.
- Running heads: the default header and footer are written, with
  `header_odd`/`footer_odd` taking precedence under `two_sided`; distinct
  even-page (`header_even`/`footer_even`) parts are not written yet. That is a
  document-setting gap, not a model-node gap.
- `work/ds7-docx` is not merged here, so its zip reader and this writer could
  be unified later; no new crate is shared, only `flate2`.
- Notes in side/region/end channels become ordinary Word footnotes rather than
  Word endnotes; the warning states this.
- A `#טבלה` whose cells use vertical merge is not part of the model today;
  horizontal `Cell.span` is supported.
