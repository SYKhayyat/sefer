# UAT report — uatprint (what comes out on paper and in files)

Working tree: `~/.cache/ksav-crew/w-uatprint` · branch `work/uatprint`.
Engine binary: `~/.cache/ksav-crew/uat-bin/ksav serve 127.0.0.1:7905`.
Repros: `ksav/app/test/rules/uat-uatprint.mjs` (run with
`KSAV_SCAN_URL=http://127.0.0.1:7905 KSAV_DEV_URL=http://127.0.0.1:7915
KSAV_CHROMIUM=/etc/profiles/per-user/shaul/bin/google-chrome node
test/rules/uat-uatprint.mjs`). Engine entries have repro checks that stay red
until the engine is fixed; the app entries were fixed in `ksav/app` and their
checks pass.

## App fixes

### 1. Word, ODT and EPUB leave a document's custom commands as raw markup

**Repro (fails before the fix):** a `.ksav-document` whose body uses a custom
command declared in its `customCommands` (`#דגש[מודגש]`). Export Word / ODT /
EPUB from File menu. The package body contains the literal source
`#דגש[מודגש]` (docx `word/document.xml`, odt `content.xml`, epub
`OEBPS/text/chapter1.xhtml`). The HTML and PDF exports use
`withPreamble(docText())` and resolve the command; the three office exports
passed `runtime.docText()` alone.

**Fix (`src/exports.ts`):** `exportWord`, `exportOdt`, `exportEpub` take the
body from `exportBody()` (same preamble as compile / HTML / `.typ`), so the
engine sees the command definition. The text keeps its content; the raw
`#command[...]` is gone.

**Verified:** rebuilt front end (`npx vite build`), served `dist/` against the
7915 proxy to the 7905 engine; the check `app · exportWord / exportOdt /
exportEpub · a custom command is not raw markup` passes for all three.

### 2. HTML export silently saves a file with parallel text missing

**Repro (fails before the fix):** document containing
`#מקביל(פריסה: "עמודים", עיגון: "בלוקים")[צד א][צד ב]` or
`#עם_הערות_צד[טקסט עם #הערת_גיליון[הערת צד].]`. Export HTML from File menu.
The engine answers `ok: true` with diagnostics `grid was ignored during HTML
export`; `ExportHtml` saved the partial/empty HTML and the status said
`✓ saved`. The grid is how both the parallel pair and the side-note section
are laid out.

**Fix (`src/compile.ts`, `reflowableHtml`):** a `… was ignored during HTML
export` diagnostic naming `grid` now makes `reflowableHtml` report failure
(`html: null`, `why` = that diagnostic). `exportHtml` then takes its existing
page-image fallback and says `htmlFellBack` in the status; `copyForWord`
refuses with that reason instead of pasting an empty HTML.

**Verified:** rebuilt front end, browser export of a parallel document saves an
HTML page with `<div class="page">` / SVG pages and the status carries the
fallback sentence; the check `app · exportHtml · a parallel text is not
silently dropped` passes.

## Engine bugs (reported, repro in the same test file)

### 3. HTML export loses parallel texts and side-note sections (same `grid` diagnostic)

`POST /compile {format:"html"}` on a document with `#מקביל(...)` returns an
HTML body with neither side of the pair (the rest of the document is present).
`#עם_הערות_צד[...]` returns an empty `<body>`. The engine names the cause in
diagnostics (`grid was ignored during HTML export`) but still returns
`ok: true` and `html` with content missing. Repro: `html · a parallel text
keeps both sides`, `html · a side-note section keeps its text`.

### 4. HTML export writes the table of contents as a code block

`POST /compile {format:"html"}` on `#תוכן` (with a heading after it) writes
`<code data-lang="typc">תוכן</code>` instead of a contents list. Repro: `html ·
the table of contents is a contents list, not a code block`.

### 5. Markdown and Org: a note's second paragraph falls out of the note definition

`POST /format {from:"ksav", to:"markdown"}` (and `to:"org"`) on
`א#הערה[פסקה ראשונה\n#מעבר_פסקה\nפסקה שניה]. ב` emits:

```
א[^1]. ב

[^1]: פסקה ראשונה

פסקה שניה

```

The blank line after the first paragraph ends the Markdown footnote definition;
the second paragraph is body text in any Markdown/Org reader. Continuation
paragraphs (and tables/lists inside notes) need to be part of the definition
(indented). Repro: `markdown/org · a second paragraph stays inside the note`.

### 6. PDF/preview: a sidenote outside a side column gets two markers

`#הערת_גיליון[הערת גיליון]` outside `#עם_הערות_צד` falls back to a footnote,
but `pages_text` shows the body line as `טקסטא1 ועוד.` — the side-note marker
`א` and the footnote number `1` both print, and `note_markers` carries two
entries for one note (`{marker:"א"}`, `{marker:"1"}`). The HTML export shows
the same double `<sup>א</sup><sup>1</sup>`. Repro: `pdf · an orphan sidenote has
one marker, not two`.

### 7. `format` ignores `#כלול` include parts

`POST /format` has no `parts` support; `#כלול("chapter")` comes out as the
literal filename text `"chapter"` in Markdown, Org and plain text (the command
name disappears and the part's text is missing). The document exports
(HTML/PDF/office) expand parts; the three text exports do not. Repro:
`markdown · an included part is expanded`.

### 8. Plain text turns numbered lists into bullets

`#ממוספרת(פריט[א], פריט[ב])` and `#ממוספרת_עברית(...)` both export as
`• א\n• ב\n` in plain text — the numbering type and the running number are
lost, so the reader cannot tell the order the writer wrote. Found while using
the app; not in the repro file yet (engine `docformat.rs`).

### 9. HTML export drops a content note's text

`#הערת_תוכן[הערת תוכן]` (content note stream) produces
`<span style="display: inline-block"></span><sup>1</sup>` in HTML with the
note text nowhere on the page (same for `#הערות_בסוף` sections in some
combinations). `place was ignored during HTML export` is the only clue. Found
while using the app; engine.

### 10. Endnotes in Word/ODT/EPUB lose their markers and merge note text

`#הערתסיום[הערת סיום ראשונה]` in a sentence exports to Word/ODT/EPUB as inline
text `טקסט הערת סיום ראשונה ועודשניה.` — no endnote marker between body and
note text, and the note body is concatenated with the following word
(`ועודשניה`). The status warning says the construct has no equivalent and
"its text is kept", but a marker or a separator is needed to keep the word
boundary and order. Found while using the app; engine.

## UI questions (no controls added)

- HTML export is offered as "reflowable" and on a document the HTML backend
  cannot lay out (`#מקביל`, `#עם_הערות_צד`, `#תוכן`) the export either has to
  fall back to page images with a warning (after the app fix) or the menu
  should say it only exports documents the backend supports. No new control was
  added; the fallback is automatic.
- The default document has no `title`, so Word/ODT/EPUB metadata says `Ksav`
  in the `<title>`/`dc:title` field. Should the filename be used as the
  default document title in exports? Left as a question.
- Plain-text footnotes are written inline in parentheses (`(note)`), and
  Markdown/Org notes are footnote definitions, while Word/ODT/EPUB keep a
  footnote. The text formats' inline form has no delimiter if the note text
  contains `)`. No change made.
