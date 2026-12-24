# view report — #442 and #444 (the editor view asks the Rust engine)

Worktree: `~/.cache/ksav-crew/w-view`, branch `work/ds5-view`.

## Commit

`0608c407 fix(view): the view asks the engine for formats and direction, and the copies are deleted (#442)`

Nothing was built, typechecked or tested (batched later, per the task rules). What did run:
`node --check` on every changed `.mjs`, `node tools/imports.mjs` (graph acyclic, 189 modules),
`node test/rules/readers.mjs` (7/7 green, 42 readers, 16 model modules), and a hand-run of the
`owners` table arithmetic (23 of 27 decisions unowned, 16 client modules, every named module exists).

## #442 — one row at a time

| #442 question | verdict | what happened |
| --- | --- | --- |
| which way the prose runs (`direction`) | **DONE** | `mostlyHebrew` deleted from `interchange.ts` (file deleted). `docs.inferredDir` is now `async` and asks `backend.direction(body)`; `fileui.openFile`, `fileui.importAs` and `docs.getDoc` await it. Both import routes (`org` via the engine, `docx` by the view) write the direction from the converted body through that same ask. Owners row green, `expected.mjs` entry removed, `UNOWNED` 24→23, `UNOWNED_MODULES` 17→16. |
| what the document is in another format, in and out (`format`) | **PARTIAL** | Markdown, plain text and Org both ways are the engine's now: `exports.ts` (`exportMarkdown`, `exportOrg`, `exportText`, `copyForWord`) and `fileui.ts` (`importOrg`) call `backend.format`, and `src/markdown.ts`, `src/org.ts`, `src/interchange.ts` are deleted with their unit tests (`markdown.test.mjs`, `org.test.mjs`, `integrity.test.mjs`). **Word is left**: the engine's `format` refuses `docx → ksav` in words ("the zip and XML reader is not in the engine yet"), so `docx.ts` is still the one client answer on this row, and the owners `formats` row stays listed pointing at `docx.ts`. |
| the words a range holds (`words`, also #373) | **SKIPPED** | The ownership table and `boundary.test.mjs` file `plaintext.ts` under **#373**, not #442, and its callers are synchronous render/typing paths: `wordcount.ts:7` (`countsOf` in a `setTimeout` status-bar tick), `review.ts:21`, `panelrows.ts:45`, `noteschooser.ts:20`, `ksav-lang.ts:25` (`plainTextApart` inside the decoration builder), `notedelete.ts:18`, `narrowing.ts:53`. |
| where the headings are, in order (`outline`) | **SKIPPED** | `ksav-lang.ts:1361 outline` is called only from `rowlists.ts:311 renderOutline`, which `refreshPanes` runs synchronously several times a second while typing. |
| which ranges are notes, headings, emphasis (`marks`) | **SKIPPED** | `marks.ts:266 marksIn` is called from `rowlists.ts:146` (marks pane, synchronous `drawList`) and `marks.ts` is also the module-level vocabulary the styles panel reads synchronously (`STYLED_CLASSES`, `CLASS_PARTS`, `knobsOf`, used at `stylespanel.ts:830-887`, `styles.ts:172-449`). |
| which note the caret is inside (`narrowing`) | **SKIPPED** | `narrowing.ts:146 notesSpan` answers a CodeMirror decoration query (`panes.ts`, `paneview.ts`, `ksav-lang.ts`, `editorstate.ts`), all synchronous against `EditorState`. |
| how a numbered list counts (`numbering`) | **SKIPPED** | `numbering.ts:301 sequence` / `:159 continueSeries` are called by `insert.ts:47` (`insertSnippet`, the synchronous toolbar/menu/palette/key insertion path) and `numbering-lint.ts:29` (a CodeMirror linter). |
| which page a deferred note prints on (`deferred`) | **SKIPPED** | `deferred.ts:481 jump` / `:530 printingAnchor` / `:283 scan` are called from `reveal.ts:17`, `scrollmap.ts:79`, `notes.ts:56`, `ksav-lang.ts:26` (`markerFields`), `apparatus.ts:39`, `settingsdrawer.ts:26`, `noteschooser.ts:33` — all synchronous render or caret handlers. Only `compile.ts:539` is inside an async function, and the module cannot be split without leaving a second answer. |
| which tag a selection may be marked with (`tags`) | **SKIPPED** | `tagselect.ts:127 tagAroundCaret` is called from the `main.ts:211-218` key handler, and `:240 selectTag` from a CodeMirror input handler (`tagselect.ts:287`) — both must return synchronously. |
| what a style class means (`styles`) | **SKIPPED** | `styles.ts` is read synchronously by `ribbon.ts`, `shellmenu.ts`, `actionsurface.ts`, `contextbar.ts`, `customstyles.ts`, `stylecontrols.ts`, `stylespanel.ts`, `reviewpanel.ts`, `actions.ts`; module-level tables are imported at module scope. |
| whether a page-setup value is acceptable (`validity`) | **SKIPPED** | No view code asks the engine's `validity` service yet, and the two client answers are synchronous: `settings.ts:1223 readPageSetup` (called from `docs.parseDoc`, which is synchronous, and from settings load) and the settings drawer's numeric input bounds (`settingsdrawer.ts:645-661`). |

## #444 — every row SKIPPED (synchronous callers)

All five rows of #444 (and the extra rows the owners fence also lists under #444) are pure
functions of `(text, pos)` today, but every consumer is a keystroke handler, a CodeMirror
`KeyBinding.run()` (must return a boolean synchronously), a `StateField`/linter, or a synchronous
command handler — the exact case the task says to leave for the in-editor Rust module:

| #444 question | client module | a consumer that cannot await |
| --- | --- | --- |
| Enter/Tab/Backspace in a list | `lists.ts` | `insert.ts:43` (`insertSnippet`), `structure.ts:39`, `bracket-lint.ts:14`, `editorcommands.ts:17`, `contextbar.ts:16` |
| what a command or snippet becomes at the caret | `insert.ts` | `ribbon.ts:25`, `shellmenu.ts:38`, `actionsurface.ts:39`, `main.ts:118`, `macros.ts:189` |
| which bracket closes which | `brackets.ts`, `bracket-lint.ts` | `ksav-lang.ts:15` (`analyze` in a decoration), `bracket-lint.ts:12` (CodeMirror lint source), `compartments.ts:40` (editor extension config), `actionsurface.ts:43` |
| promote/demote a heading | `headings.ts` | `ribbon.ts:15`, `shellmenu.ts:20`, `editorcommands.ts:15`, `structure.ts:38`, `boot.ts:24` (key modes' text objects) |
| which operation is available at this caret | `structure.ts` | `hydra.ts:19`, `contextbar.ts:14`, `ribbon.ts:14`, `palette.ts:14`, `actionsurface.ts:23`, `main.ts:92` |
| what a table cell edit means | `table.ts` | `structure.ts:40` (only caller) |
| which document commands a key may run | `editorcommands.ts` | `main.ts:107`, `actionsurface.ts:38` |
| where a note goes / what deleting one takes | `noteflow.ts`, `notedelete.ts` | `compartments.ts:364` (`keymap.of(noteDeleteKeys(...))`), `noteflow.ts:134 returnFrom` is an `Escape` `KeyBinding.run`, `noteflow.ts:93 followMarker` is a chip click handler |

## Fences and tests changed (same commit)

- `test/rules/ownership.mjs`: `interchange` removed from `CLASSIFIED`; `direction` `view` emptied;
  `formats` narrowed to `docx.ts (Word in)`.
- `test/rules/expected.mjs`: the `direction` row dropped; the `formats` row now names only `docx`.
- `test/rules/owners.mjs`: `UNOWNED` 24→23, `UNOWNED_MODULES` 17→16.
- `test/rules/readers.mjs`: `MODEL_OF_VIEW` 17→16, `READERS` 43→42.
- `test/boundary.test.mjs`: `READERS` 84→83, `CONVERTERS` now `docx` alone (435) and
  `CONVERTER_LINES` 1188→435; the direction check now asserts no view module exports `mostlyHebrew`.
- `test/rules/formats.mjs` (new): asks the engine's `/format` and `/direction` over the loopback;
  the 18 rule checks that used to bundle `src/org.ts` (or `src/markdown.ts`) now use it
  (`typfile`, `pdfdir`, `scanners`, `drawn`, `notepages`, `uatlive`, `htmlexport`, `keptspellings`,
  `docdir`, `spellings`, `linegaps`, `generated`, `previewpages`, `understood`, `engines`,
  `marksprint`, `roundtrip`, `exports`).
- `ksav/tools/gate.mjs`: `editor-roundtrip`, `editor-uatlive`, `editor-exports`, `editor-spellings`
  and `editor-docdir` moved from group `editor` to group `latex` with `needs: RELEASE_ENGINE`,
  placed after `engine-latex` (which builds the release binary). They are still selected by
  `tree: editor`, so the editor job runs them after `editor-mutants` has built the engine; the
  `latex` job now owns them with `--require`. `CHECKS` count is unchanged (73).
- `test/mutants.mjs`: the mutants whose target files were deleted are aimed at what replaced
  them: the two `boundary-*` ones at `src/docx.ts` / `src/docs.ts` (no rebuild), the direction
  one at `src/docs.ts` (same `build:wasm`), and the nine conversion ones at
  `engine/src/docformat.rs` / `engine/src/docmodel.rs` with `rebuild: "build:engine"`.
- Unit tests: `docx.test.mjs` (no `dir` on `convertDocument`), `docs.test.mjs` (`inferredDir` is
  async; a fake backend records the ask, and a failed ask keeps `rtl`), `spans.test.mjs` and
  `enginefacts.test.mjs` (the deleted markdown assertions removed or pointed at `plainText`),
  `deferred.test.mjs` (the Markdown export block removed; the engine's own
  `a_deferred_note_exports_as_the_note_it_stands_for` covers it), `exports.test.mjs` (the fakes
  now implement `format`; a new block asserts the three text exports ask `ksav→markdown|org|plaintext`
  and that a refusal writes no file and shows the engine's sentence).
- `ksav/README.md` and `ksav/DESIGN.md`: the two prose pointers to `app/src/markdown.ts` and
  `app/src/org.ts` now point at `engine/src/docformat.rs`.

## Unsure to compile / not verified

- No `tsc`, no `npm test`, no `cargo`. All TypeScript changes were read against the real
  signatures, but the typechecker never saw them. Spots most worth a first look:
  - `src/docs.ts` now **value-imports** `runtime` (`inferredDir` asks `runtime.backend`).
    `tools/imports.mjs` reports the graph acyclic (it ran green), but the `docs → runtime` edge
    used to be type-only.
  - `src/api.ts`: `FormatAnswer` gained optional `ok` / `error`; `ImportResult` moved here and
    lost `dir`.
  - `src/boot.ts`: the desktop branch calls `createBackend()` before `docs.init` so a
    file-backed document with no page setup can ask the engine its direction while it is read
    (`boot.test.mjs`'s order assertions still hold textually: `wireUnloadGuard()` moved above the
    first `await createBackend()`, `docs.init(` is still before `render()`). On the web builds
    `createBackend()` is still called only after the first paint (`if (!runtime.backend)`).
- `test/exports.test.mjs` uses `captured.blobs` (`Blob.text()`) for the new assertion because the
  fake anchor never sets `_body`; if the fake DOM in the suite differs, that one assertion needs
  adjusting.
- The engine-source mutants are aimed at exact strings checked to exist today; a later edit to
  `docformat.rs` / `docmodel.rs` makes them "out of date" (a survivor, by design).
- `KSAV_REQUIRE_ENGINE` is not set by the gate, so a direct `node test/rules/exports.mjs` on a
  machine without a built release engine prints a "no ksav release binary" line and exits 1
  (same shape as `typfile.mjs` / `spellings.mjs` already have).

## Decisions for the owner

1. **Word (`docx.ts`) is still a second answer** to the `formats` question, because the engine's
   `format` refuses `docx → ksav`. The owners row stays red on that one module (it is now the only
   entry in the 23 unowned decisions for formats). The zip/XML reader has to land in the engine
   before that row can close.
2. **The engine has two `mostlyHebrew` rules**: `docmodel.rs::mostly_hebrew` (the `direction`
   service, all three masks from the deleted `interchange.ts`) and
   `docformat.rs::mostly_hebrew_ink` (used only to fill the `dir` field of the `format` service's
   `org → ksav` answer; it masks only `#name`, not the bare `פריט[…]`/`תא[…]` names or the named
   arguments). `fileui.importAs` no longer reads `answer.dir` — it asks `docs.inferredDir` of the
   converted body, so the app follows the `direction` service for every route — but the `format`
   service's own `dir` field can disagree with `direction` on an English document made mostly of
   structure. Worth collapsing into one engine function.
3. **Client conversion tests were deleted with the copy**: `markdown.test.mjs`,
   `org.test.mjs`, `integrity.test.mjs` (~170 assertions incl. the "no word is lost in org /
   markdown / plain text" corpus property). The engine's `docformat.rs` has 6 unit tests and the
   rule checks `exports.mjs` (no command left / no word lost / every note arrives, over the corpus,
   in the latex job) now exercise the engine over HTTP. If the deleted fine-grained assertions
   should live on, they belong in `engine/src/docformat.rs`'s test module.
4. **Mutant cost**: nine more mutants now carry `rebuild: "build:engine"` (each rebuilds the engine
   before and after the mutation in the editor job — 17 engine rebuilds in total there). If that
   pushes the 45-minute `editor` job over, the alternative is to drop the mutations that retired
   with the deleted copies and keep the rule checks alone.
5. `direction-everything-is-hebrew` (browser check) now mutates `docs.inferredDir` to always
   answer `rtl` instead of mutating the engine (the wasm bundle cannot rebuild the Rust).
6. `deferred.test.mjs` block 36 and `enginefacts.test.mjs` section 4 were removed rather than
   re-aimed: their subjects (the view's Markdown walker and its export-table names) no longer
   exist in the view; the engine's own tests hold both (the deferred-note export explicitly).

## UI needed (collected for the design pass — none was built)

- Nothing user-visible changed in this commit: the async answers that were wired (text export,
  Org import, inferred direction) happen on paths that were already async (a menu command, a
  file pick, a file open), and a slow engine call already shows the status line the routes had.
- The remaining rows cannot be wired without one of:
  - a **synchronous in-process engine call** for the typing and decoration paths (the marks,
    outline, numbering, deferred, narrowing, styles, tags answers and all the #444 edit rules —
    the in-editor Rust module another task is prototyping);
  - or, for the panels that can tolerate a late answer (outline, marks, the word count), a
    **cached engine answer with a repaint when it arrives** — that is a visible change (a panel
    filling a frame or two after opening, the count lagging a tick), so it needs the design pass.
