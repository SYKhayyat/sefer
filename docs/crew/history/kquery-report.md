# kquery report — work/kquery

Writer-only pass: **no cargo, no npm test, no tsc, no esbuild, no build**. Only
`node --check` on the changed `.mjs` files was run. Everything below is written
but **unrun**; the later batch compiles and runs it.

## What moved

Branch `work/kquery` starts from the merged ds13 batch, where the engine already
had a service for every document question in the fence (`scan`, `notes`,
`marks`, `outline`, `numbering`, `deferred`, `narrowing`, `tags`, `styles`,
`validity`, `places`, `format`, `direction`, and the #444 edit services). What
was left was the view's copies. This pass closes the six rows whose copies
could be removed without changing a synchronous typing-path interface:

| row | commit | what was deleted / asked |
| --- | --- | --- |
| `markup` (#443) | `4b3ab6bd` | `spans.ts` was already the engine `ksav-lex` wasm projection (the TS lexer went in `79e06b22`); reclassified transport, question view emptied, scanners header corrected |
| `marks` (#442) | `8a5791ad`, `eb1aa75e` | `marksIn`, `marksOf`, `classesIn`, `ownWords`, `unquote` deleted from `marks.ts`; `renderMarksPane` awaits `backend.marks(doc)`; class register kept (held to the prelude by enginefacts); scan-dependent cases moved into `docmodel.rs`'s marks test |
| `headings` (#442) | `17043c62` | `outline()` / `outlineOf()` / `startsItsLine` / `lineStartOf` deleted from `ksav-lang.ts`; `renderOutline` is async and awaits `backend.outline(doc)`; `main.ts` refresh awaits it and no longer passes a scan; panelrows/paneRefresh tests follow |
| `validity` (#442) | `4f3804c4` | row was stale: no view-side value refusal exists (the refusals are `DocConfig`/`spec_refusals_of` behind the `validity` service), and `pagefields` does not exist; view entry removed, reason recorded in `ownership.mjs` |
| `edit-tags` (#442) | `0f53a2c7` | `tagAtOpener` / `tagContaining` / `tagAroundCaret` walk and `tagOf` deleted; clicks ask `backend.tags(...,'at-opener')` after the engine lexer's frame says a `[` opener is there; keys read a short-debounced cached `containing` answer refreshed by a ViewPlugin; typing restoration uses the tag remembered with the selection; `tagselect.ts` reclassified plumbing; geometry cases live in `docmodel.rs`'s tags test |
| `places` (#443) | `22824c0d` | row was stale: `reveal.ts` and `panescroll.ts` already ask the engine's `reveal`/`places` services; `preview.ts` only keeps page boxes and the source-line window over the engine's `pages_lines`; view entry removed, reason recorded |

Also added for #238's audit note (`0a234f70`): two engine tests in
`engine/tests/note_oracle.rs` — every indexed row's offsets stay in its document
and name an enclosing parent over the frozen corpus plus three hand-written
hostile documents (three notes nested at depth 2, a deferred body inside a
nested note, a deferred pair across blocks in a longer document); and the
edit-independence property over those hostile documents. The hostile documents
are inline Rust constants rather than additions to `note-oracle.json` because
`app/tools/emit-note-oracle.mjs` regenerates that fixture from `notes.ts`; adding
them to the JSON by hand would make the generator stale.

Fence numbers lowered with the code:

- `owners.mjs`: `UNOWNED` 21 → 15, `UNOWNED_MODULES` 15 → 12
- `readers.mjs`: `MODEL_OF_VIEW` 15 → 12, `READERS` 41 → 40
- `expected.mjs`: the six corresponding `owners · …` rows removed

15 decisions and 12 model modules remain outside the core; the fence is still
red by exactly that listed distance (not run here, verified by inspection).

## What is not done, and why

The remaining rows all have a working engine service but still have a
synchronous view-side consumer or a unit test that calls the TypeScript copy
directly:

- **`notes` (#443/#238)** — `notes.ts::wholeIndex` / `notesOf` is still the
  fallback note-index walk. Deleting it needs the synchronous callers and ~20
  unit test files (`notesIn`/`notesOf` over snippets) migrated to an installed
  engine index, or a decision on a synchronous note index. The mirrors
  (`indexmirror.ts`), the changed-rows answer and the engine `Doc` are already
  in place; the fallback walk is the only copy left.
- **`narrowing` (#442)** — `narrowing.ts::notesSpan` is computed inside
  CodeMirror state fields and incrementally spliced (`listAfter`); moving it
  needs an async answer with an explicit pending/stale state, not a drop-in.
- **`numbering` (#442)** — `sequence`, `restarts`, `resequence*` are pure over
  the scan and could move to the engine's `numbering` service, but
  `insert.ts::plan` / `insertSnippet` call `continueSeries` synchronously on the
  typing path and the numbering/renumber/restarts unit tests call the copies
  directly. The engine already has `continue_series` inside `edits.rs`'s
  `insertedit` port; finishing this means making insertion await the engine
  (or exposing a sync numbering answer) and porting those tests.
- **`deferred` (#442)** — `jump`, `printingAnchor` and `bodyOf` still walk
  `deferred.ts::scan`; `revealCursor` is already async and can ask
  `backend.deferred(doc,'anchor',pos)`, but the jump key handler and the hover
  tooltip/tests are synchronous.
- **`style-classes` (#442)** — `styles.ts` still reads style calls/instances and
  custom styles from the scan; the engine `styles` service only answers
  `customs`/`at`/`name-error`, so `findStyleCall`, `findInstance`, `isOverruled`
  and the edit helpers would need new engine operations first.
- **`diagnostics` (#443)** — `bracket-lint.ts` still builds its diagnostics from
  the client bracket analyzer, `bracketLists` and `orphanChildren`; the engine
  `brackets analyze` service covers the bracket half, but `bracketLists` belongs
  to #444's lists work and orphan-child diagnostics have no engine op yet.
- **`vocabulary` (#443)** — `actionsurface.ts`'s `BUILT_IN` is the action table
  (ids + run closures); the command names come from `/commands`/`ACTION_COMMAND`,
  but the action id ↔ command mapping and `styleActions()` still read custom
  styles synchronously. Not touched.
- **The nine #444 rows** (`lists`, `insert`, `brackets`, `headings edit`,
  `structure`, `table`, `editorcommands`, `noteflow/notedelete`) were out of the
  issue file's scope and left untouched; note that #442's text also names
  `structureAt`, while the fence attributes it to #444.

## UI needed for one design pass

- **Outline and marks panes**: both now ask the engine asynchronously and drop an
  answer for a text the writer has typed past. There is no loading/pending row,
  so a pane opened before the first answer draws empty for one round trip.
  A subtle pending state (or keeping the last list with a faded marker) is a
  design choice.
- **Tag selection by key**: `Mod-Shift-[` / `Mod-Shift-]` read a cached
  `containing` tag refreshed 120 ms after the caret settles. Right after a caret
  move the key declines until the answer lands; a pending indicator or an
  optimistic async selection is the UI follow-up. Clicks on an opener already
  ask directly and select when the answer arrives (after `preventDefault`).
- **Tag click on an opener**: the selection lands one engine round trip after
  the click; no visual feedback in between.
- **`notes` row when it is migrated**: the notes pane and every synchronous
  `notesIn` reader will need a pending/empty state for the same reason; no UI
  change was made in this pass.

## Verification

- `node --check` passed on every changed `.mjs` test/fence file.
- Not run (writer-only): `cargo test` (including the two new Rust tests in
  `note_oracle.rs`), `cargo clippy`, `cargo fmt --check`, `npm test`, `tsc`,
  `esbuild`, and the gate. TypeScript syntax/types and the Rust test additions
  are unverified until the batch build.
