# kvac report — vacuous engine-answer tests, and the redraw TypeErrors

Worktree: `~/.cache/ksav-crew/w-kvac` (branch `work/kvac`).
Two commits: `6f74f507`, `557b5335`.
Not run: no cargo, no npm test, no tsc, no build. `node --check` passed on every
file I edited. `ksav/app/test/fold.test.mjs` was not touched.

## The logged TypeErrors: tests, not a product crash

The node run logs `ksav: a surface could not redraw on an editing answer` from
`refreshAlignState` (`refreshFontBoxes`: `document.querySelector is not a
function`) and from `updateContextBar` (`document.getElementById is not a
function`), plus `reading 'main'` when a fake view has no `state.selection`.

Cause, both of them test-side:

- The `onEditAnswer` listeners fire from a microtask after an engine answer
  lands, which can be in a later test file than the one that asked. Some test
  files install a *partial* `document` (`{ createElement }`, or
  `{ getElementById }`) and the harness's `installChrome` document had
  `getElementById` and `querySelectorAll` but not `querySelector`/`activeElement`,
  both of which `refreshFontBoxes` reads. `ribbon.ts` already guarded
  `refreshAlignState` for "no document" with `querySelectorAll`, and that guard
  was simply incomplete for the methods the redraw then calls; `contextbar.ts`
  had no guard at all.
- `test/redrawindex.test.mjs` ended by leaving `runtime.view = { state: { doc } }`
  - no `selection` - so a later listener read `.selection.main.head` off a
  view shape no real `EditorView` has.

In a browser (`document` always complete, `EditorView` always has a selection)
neither throws; the listener's `try/catch` was reporting a test artifact into
the suite output, where a real listener failure would now be hidden among 340
lines of the same warning.

Fix (`6f74f507`):
- `ribbon.ts`: `refreshAlignState` and `refreshParagraphStyleBox` ask for the
  methods they call and for `state.selection.main` before reading it; a surface
  that cannot draw returns rather than throws out of the listener.
- `contextbar.ts`: `updateContextBar` does the same for `getElementById` and the
  view's selection.
- `test/harness.mjs`: `installChrome`'s document now carries `querySelector`
  (returns null) and `activeElement`.
- `test/redrawindex.test.mjs`: its local `fakeView` keeps a selection, and the
  sentinel view it leaves in `runtime` is that fake view instead of a bare
  `{ state: { doc } }`.

## Tests that were passing vacuously (fixed in `557b5335`)

| file | what was vacuous | fix |
| --- | --- | --- |
| `test/bindings.test.mjs` | The shared-key sweep (`no caret makes two sharers of one key both apply`) called `isEnabled` over seven documents with **no engine backend**. `isEnabled`/`contextAt` read `structure`, `listedit at`, `tableedit at`, `headingedit headings` off the shelf; with no backend every structure operation answered "no" and the assertion held over a corpus where nothing was ever enabled. | Stubs `structure`, `listEdit` (`at`/`can`), `tableEdit` (`at`/`can`/`caret-in`), `noteFlow` (`para-in-note`) and `headingEdit` for the corpus, picks the innermost structure (so the nested list-in-cell case is the list's, and a note inside a list item is the note's), asks each caret, settles, then reads. Adds `ok("some sharer was live at some caret, so the sweep is not a void")`. `run()` is now async. |
| `test/structure.test.mjs` (prose block, ~line 200) | `prose offers none` / `the caret is in no structure` / `in prose, nothing to report` read the shelf before any answer landed; the conservative `[]`/`null` passed either way. | Ask-and-settle loop before the three checks, plus an assertion that the engine was really asked. |
| `test/structure.test.mjs` (`isEnabled` agreement block, ~line 287) | Compared `availableAt` against `isEnabled` over an un-warmed shelf: both sides were the conservative "nothing offered / false", so the filter compared zero rows. | Warms both sides (three ask/settle passes), asserts at least eight operations were offered before comparing. |
| `test/drawcost.test.mjs` (`one section` box) | `spanAt(text, mid)` reads the engine's `headingedit headings` off the shelf; with no answer it is `null`, so the box narrowed every document to anchor `0` — the whole document, never a section. | Stubs `headingEdit` with the rows the fixture's `#כותרת1`/`#כותרת2` marks stand for, settles per document, counts how many documents got a real anchor, and asserts `sectioned >= 2`. Stub restored after the sweep. |

Not changed: `test/ribbonanswer.test.mjs`'s `edgeAt(DOC, 3) === null` is a
deliberate "before the answer lands" assertion followed by the settled one, so
it is not vacuous.

## Checked and found sound

- `test/exports.test.mjs` warms the bracket analysis (`warmAnalysis`) before the
  print-banner checks; the `brackets analyze` paths in `test/compile.test.mjs`
  go through `backendThat`, which answers `brackets`.
- `test/contextualtabs.test.mjs`, `test/macros.test.mjs`, `test/notelangs.test.mjs`,
  `test/saying.test.mjs`, `test/smartnav.test.mjs`, `test/structure.test.mjs`
  (its warmed blocks), `test/notesboxcost.test.mjs`, `test/narrowing.test.mjs`,
  `test/modeline.test.mjs`, `test/noteflow.test.mjs`, `test/writer.test.mjs`
  already stub and settle the answers they read.
- Other `null` assertions I looked at (`bidi`, `openlink`, `pagerange`, `panes`,
  `opendocs`, `diff`, `drawcost`'s "drawn from nothing" comparisons, `exports`
  clipboard refusal) are about pure rules or about a `Promise` refusing, not
  about the editing shelf.

## What was not done

- No test run (brief forbids builds; `.tmp-test` does not exist in this tree).
  The four edited test files are written but unrun; `node --check` is the only
  verification.
- `test/fold.test.mjs` untouched per the brief (its 5 failures in the last gate
  log are the other writer's).

## UI needed

None — no new buttons or screens.
