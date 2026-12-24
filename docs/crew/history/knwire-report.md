# knwire report — redraw when the engine's note index lands (#443)

Branch `work/knwire`, one commit: `73f6ba15` — *fix(view): draw again when the engine's note index lands (#443)*.

Writer-only pass: **no** `cargo`, `npm test`, `tsc`, esbuild or build was run. What ran:
`node --check` on the four changed `.ts` files and the new `.mjs` test, and
`node test/rules/readers.mjs` (7 pass, 0 red, 37 readers, 7 model). Everything else is
**unrun**.

## What changed (wiring only, on `indexGeneration` / `installIndex`)

| file | what |
| --- | --- |
| `app/src/notes.ts` | `onIndexInstall(listener)` — a listener set `installIndex` calls with the text the answer describes (`carryIndex` does not call it: a keystroke is already a transaction). `noteIndexLanded = StateEffect.define<null>()` — the effect the dispatched update carries. |
| `app/src/docswitch.ts` | `derivedWindow: { id, shape } \| null`; `windowOpened(doc, tree)` called from `openDoc` right after the arriving tree is applied; `noteIndexInstalled(text)` subscribed with `onIndexInstall` at module scope. |
| `app/src/narrowing.ts` | `Hiding` carries `index: indexGeneration()`; `hiding.update` treats a moved generation as "told", so a box narrowed to a list of notes is worked out again from the installed rows; the lit-note `decorations.compute` reads `hiding` as a dep so the highlight is redrawn with it. |
| `app/src/main.ts` | The update listener notices `noteIndexLanded`: when it lands on `runtime.view`, it calls `void renderNotesPane()` (if `settings.notesPane`) and `updateContextBar()`. |
| `app/test/redrawindex.test.mjs` | New tests, unrun. |

### 1. The default window is derived again

`openDoc` records what it applied in `windowOpened(next, panestate.paneTree)`:

- `panes.validTree(next.layout) === null` — the document had **no saved window** — and
- `layouts.shape(tree) === layouts.shape(layouts.layoutFor(next.body))` — the tree on screen is
  the derived default (a tab arrangement handed in that is not the derived shape is not recorded).

On `installIndex` for the text on screen, `noteIndexInstalled`:

- if the current tree's `layouts.shape` is **not** the recorded shape, the writer changed the
  windows since opening: the record is dropped and nothing is touched;
- otherwise it re-derives with `layouts.layoutOf(runtime.currentDoc)` (which now reads the
  installed rows) and, only when the shape actually changed, does `setPaneTree(next)` +
  `paneWiring().rebuildPanes()` + `rememberPanes(false)` (tree stashed into the active tab and
  `settings.tabs`, not written into the document record — leaving the document files it as
  usual). The recorded shape is updated to the new one.
- `focusedPane` is deliberately **not** cleared before the rebuild: `panehost.renderPanes`
  seeds the new leaves from the focused pane's held state (`seed = held.get(focusedPane)`), so
  the caret, the undo history and the live (unsaved) text come across; panehost drops the focus
  to a live leaf itself.
- A document with a saved window leaves the record `null`, so saved windows are never replaced
  by a derivation.
- An answer whose text is not `runtime.docText()` returns immediately (no re-derive, no
  dispatch) — a stale answer for a document the writer has left.

### 2. One dispatched editor update

After the re-derivation, `noteIndexInstalled` dispatches `{ effects: noteIndexLanded.of(null) }`
(no changes, no selection) to every source pane via `panestate.toEveryPane`, or to
`runtime.view` when no pane view is registered yet. What redraws from it:

- **narrowed notes boxes** — `hiding.update` sees `prev.index !== indexGeneration()` and rebuilds
  from `hidden(state)` (a doc-changing transaction still takes the `rehidden` fast path, so
  `notesboxcost`'s "kept ranges" counts are unchanged); `highlighted` recomputes with it.
- **context bar** — `updateContextBar()` in `main.ts`'s listener (it re-reads `noteDepthAt` and
  calls `runtime.caretContext`, so the contextual Notes tab is there).
- **notes pane** — `void renderNotesPane()` in the same listener, gated on `settings.notesPane`
  (the same call `onAfterCompile` makes).

The listener acts only on `u.view === runtime.view` so the panes do not redraw the DOM N times.

## Tests (`app/test/redrawindex.test.mjs`, unrun)

Named to sort after `panesystem.test.mjs`: the pane wiring is one global and `panesystem`
asserts it refuses to answer before `main.ts` registers it. The file re-wires its own stub
(all nine members, `rebuildPanes` counted) and restores the pane tree, focus, views and runtime
doc/view in a `finally`, leaving a sentinel runtime text so a later test's `install` never looks
like an answer for this document.

Blocks:

1. **Derived window re-derived**: pending index → body alone; `install(doc, rows)` → body + notes
   box, one rebuild, one dispatch carrying `noteIndexLanded` and no `changes`, document record
   not given a layout.
2. **The user changed the windows first**: tree replaced by a body|preview split before the
   answer → tree untouched (identity), no rebuild; a later answer does not re-derive either.
3. **Saved window**: document with `layout` → tree stays `layouts.layoutOf(record)`, no rebuild.
4. **Stale answer**: A opened (no saved window), then B opened; A's `installIndex` leaves B's
   tree, rebuild count and B's view untouched; B's own answer still derives B's window.
5. **Narrowed notes box**: `EditorState` with `[narrowing]` narrowed to `{ notes: { part: "notes" } }`
   while pending → no pieces; a plain transaction leaves `hiding` identical; after `install`
   + `st.update({ effects: noteIndexLanded.of(null) })` the hiding is a new value with 2 pieces
   and 2 header widgets.
6. **Dispatch to every source pane**: body + notes-list leaves registered as fake views → each
   got exactly one dispatch carrying `noteIndexLanded`; the shell view got none.
7. **Source shape**: `main.ts` listener matches `e.is(noteIndexLanded)`, `renderNotesPane()` and
   `updateContextBar()`; `narrowing.ts` has `prev.index !== indexGeneration()`;
   `docswitch.ts` has `onIndexInstall(noteIndexInstalled)` and
   `windowOpened(next, panestate.paneTree)`.

Fences checked by hand:

- `test/rules/readers.mjs` — **run**, 7 pass / 0 red, 37 readers (unchanged; `docswitch.ts` draws,
  `notes.ts` still matches none of `READS`).
- `boundary.test.mjs` — `docswitch.ts` now imports `./notes`, so the grammar-importer count goes
  **79 → 80**, which is the declared ceiling `READERS = 80`: `80 <= 80` is green with **zero
  headroom**. If the next branch adds another grammar importer, this is where it will show.
- `runner.test.mjs` — `main.ts` is 1488 lines (ceiling 1500).
- `prohibitions.test.mjs` rules eyeballed against the diff (the `runtime.view.dispatch` +
  `Compartment.reconfigure` probe does not match — no compartment named in `docswitch.ts`; no
  raw control bytes in the new test; no ALL-CAPS `.length, N`).
- `opening.test.mjs` (`openDoc(` call sites — none added; comments excluded),
  `paneplaces.test.mjs` (`openDoc` ordering intact), `paneRefresh.test.mjs` (the
  `refreshSidePanes` block untouched), `notesboxcost`/`drawcost` (`hiding` identity for a
  non-answer transaction preserved; `rehidden` path unchanged for doc changes).

## Not done / left, and why

- **Nothing was compiled or run** beyond `node --check` and `readers.mjs`. First places to look if
  the batch is red: `panestate.toEveryPane(landed)` typing (`StateEffect<null>` →
  `StateEffect<unknown>` — covariant `value`, should be fine), `EditorView.decorations.compute([…, hiding], …)`
  (`Slot<T>` accepts a `StateField`), `st.update({})` in the test, and the fake-view `shown` vs
  `runtime.docText()` (`docTextOf` accepts a string, so `state: { doc: "<text>" }` works).
- **A focused narrowed notes box on a keystroke** (observation, not fixed — outside this
  task): `carryIndex` runs in the mirror's `ViewPlugin.update`, after the state fields for that
  transaction were computed, so `hiding` for the *primary* view's transaction sees the slot
  still holding the old text (EMPTY for the new one) until the next transaction. Mirrored panes
  are dispatched after the primary's update, so they already see the carried rows; the primary
  box recovers on the next transaction or on this answer's dispatch. Worth a look in the
  keystroke pass.
- **Boot path**: `layout.ts` `render()` restores `settings.tabs` / `settings.panes` /
  `layouts.layoutOf(runtime.currentDoc)` without going through `openDoc`, so `derivedWindow` is
  not recorded at boot. A reload that restored the *pending* derived layout (body only) cannot
  re-derive it on the answer. The open path (`enterDoc` → `openDoc`, including the handed-over
  routes) is covered.
- **`derivedWindow` persists across later answers**: while the writer has not changed the window,
  every `installIndex` for the current text re-derives. So typing the first note into a document
  that opened body-only will grow its notes box on the answer. That is the literal rule ("re-derive
  … only if the user has not changed the windows since opening"); if it should be a one-shot at
  open, say so and it is one line.
- `rehidden` on a doc-changing transaction is unchanged on purpose (the injected-index tests count
  kept ranges against it).

## UI / design pass needed (nothing built here)

No new buttons, screens, strings, spinner or "opening" state were added, and none are proposed by
this fix. Still open from the knotes report, for the one design pass:

1. **Pending vs "no notes" in the notes pane**: `notesIn` returning `EMPTY` still looks like a
   document with no notes for the first round trip (now it redraws when the answer lands, but
   the first frame says "no notes").
2. **Tiered-note `⁑` and right-click / delete / sub-note on a pending text** still read an empty
   index for that first round trip (the context bar now updates when the answer lands; the
   click-time reads do not have a pending state).
3. Whether any surface should say "still opening" instead of showing the empty state.
4. `bench-structure.mjs` / `measure-*.mjs` still name deleted functions (`notesOf`,
   `notesFromNothing`).

## Follow-ups (same branch, one commit each)

| commit | what |
| --- | --- |
| `e3a35602` | `fix(view): the derived window is re-derived once, on the first index answer (#443)` — `docswitch.ts::noteIndexInstalled` now copies the record to a local, sets `derivedWindow = null` unconditionally on the first answer for the opened document, and only re-derives (and rebuilds) if the shape still matches the recorded one and the new derivation changes it. So an answer for text edited later (a first note typed after the first answer) finds no derived window and grows no box. Test block added in `redrawindex.test.mjs`: first answer with a note-less document leaves the matching derived window alone and does not rebuild; a first note typed afterwards (new text + new answer) leaves the same tree and does not rebuild. |
| `8af79584` | `fix(view): boot records the derived window it restores without openDoc (#443)` — `layout.ts::render()` splits the fallback into `const kept = panes.validTree(settings.panes); tabs.add(kept ?? layouts.layoutOf(runtime.currentDoc)); if (!kept) windowOpened(runtime.currentDoc, tabs.current()!.tree);` and imports `windowOpened` from `./docswitch`. A restored tab strip (`tabs.restore`), a saved `settings.panes` window (`kept`), and a document carrying its own saved `layout` (checked inside `windowOpened`) all still record nothing. Source-shape assertions added in `redrawindex.test.mjs` for the import and the `!kept` branch call. |

Writer-only again: nothing built or tested except `node --check` on the three changed
files and `node app/test/rules/readers.mjs` (7 pass, 0 red, 37 readers, 7 model). Both new
test blocks are **unrun**. `readers.mjs` was run after each commit; `layout.test.mjs`'s
"no wiring seam" regex (`wire[A-Z]`) does not match `windowOpened`, and no fence file
population changed. No new UI; the design-pass list above stands unchanged.
