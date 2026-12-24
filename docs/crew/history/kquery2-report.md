# kquery2 report — work/kquery2

Writer-only pass continuing #442 / #443 from `work/kquery`. **No cargo, no npm test,
no tsc, no esbuild, no build was run.** Only `node --check` on the changed `.mjs`
files and one plain `node -e` import of the fence tables (`ownership.mjs`,
`expected.mjs`) to recount `UNOWNED` / `UNOWNED_MODULES`. Everything else below is
written and **unrun**; the later batch compiles and runs it.

The branch started with a commit in progress (deferred) plus earlier commits from
this session; the in-progress step was finished, checked against the real wire
types, and committed.

## Commits on this branch

| row | commit | what moved / was deleted |
| --- | --- | --- |
| `diagnostics` (#443) | `b94c42b9` | `bracket-lint.ts` no longer builds diagnostics from the client bracket analyzer, `bracketLists` or `orphanChildren`; it maps the engine's `brackets analyze` answer (problems, orphan structural children, bracket-list conversions) into gutter marks and dispatches the edits it names. `healAll` is async; `scanLinter`'s build may await. Engine side: `brackets analyze` carries the orphans and lists; tests in `docmodel.rs`. |
| `numbering` (#442) | `f05a08f4` | `numbering.ts` no longer computes gematria, restarts, `sequence`, continuation or resequencing: the engine's `numbering` service answers `sequence` / `continue` / `resequence`. `insert.ts` asks `continueSeries` before `plan` and `resequenceAt` after the splice (only the series path is async); `numbering-lint.ts` maps the engine's rows and dispatches its resequence answer. Engine tests carry numeral round trip, restarts, continuity and restraint. |
| `deferred` (#442) | `37d0e88f` | Finished this session. `deferred.ts` no longer walks the scan for `jump`, `printingAnchor` or `bodyOf`: `jump` is `async` over `backend.deferred(text,"jump",pos)`; `printingAnchor` is gone and `revealCursor` remaps a deferred caret through `backend.deferred(doc,"anchor",raw)`; the hover tooltip asks `backend.deferred` for `scan` (refs) and `body` (prose) instead of `scan`/`bodyOf`. The one synchronous question the key handler still needs — is the caret on a deferred marker or body at all — is `deferredNear(text,pos)` reading the scan the editing half of `deferred.ts` already keeps; the jump itself runs through `voidAction("general", async …)`. Engine already had all four ops (`docmodel::deferred_request`: `scan`, `jump`, `anchor`, `body`); the geometry cases the TS walker held (both directions, innermost, `bodyMissing`, `markerMissing`, `bodyOf`, anchor remap incl. prose/empty/English) moved into `docmodel.rs`'s `deferred` test. `deferred.test.mjs` keeps the synchronous `deferredNear` presence check and a seam read of `reveal.ts`; `deferrededitor.test.mjs` stubs the engine `deferred` op from `scan` (async `settle()` around the key); `revealclick.test.mjs`'s backend gains `deferred`. |

## Fence numbers

- `owners.mjs`: `UNOWNED` 13 → **12** (deferred's question view emptied).
- `owners.mjs`: `UNOWNED_MODULES` stays **11** — `deferred.ts` still reads the
  document to *edit* (defer / inline / file a body), so it stays a client model
  module, reclassified in `ownership.mjs` from the `deferred` question to #444's
  `edit-note-flow` question (`view: [… "deferred.ts (defer and inline, which rewrite
  a marker and its body)"]`), and `CLASSIFIED.deferred` is now
  `{ kind: "model", issue: 444, why: "deferring, inlining and filing a note's body" }`.
  No new module, no new reader.
- `readers.mjs`: `MODEL_OF_VIEW` stays **11**, `READERS` stays **39** (11 model
  entries, unchanged; `deferred.ts` and `narrowing.ts` still read the document).
- `boundary.test.mjs`: unchanged — `READERS` 83, `DEBT` 3 (`spans`, `notes`,
  `deferred` still import/define the grammar).
- `expected.mjs`: the `owners · which page a deferred note prints on · the view does
  not answer it too` row removed (its `numbering` and `diagnostics` rows were removed
  in the earlier commits); 12 `owners` "view does not answer" rows remain, matching
  the 12 unowned decisions the recount reports.

Verified by importing the plain-JS tables with node (not a test run): unowned 12 (cap
12), client model modules 11 (cap 11), no model module unasked by a question, no
expected `owners` row stale or missing.

## What is not done, and why

Both remaining rows of the task list need more than a drop-in — the engine services
exist, but the consumers are synchronous inside CodeMirror state or DOM renders, and
moving them changes the interface or the performance contract:

- **`narrowing` (#442) — `narrowing.ts::notesSpan`.** The engine's `narrowing` service
  already answers `notes` (both the pieces for a scope and `under: "caret"`) and
  `note` (the pinned note), and its answer has the view's `Span` / `pieces` shape.
  What blocks the deletion is that `narrowedTo(state)` is read synchronously inside
  CodeMirror `StateField` updates (`hiding` decorations, `rehidden`, the refusal
  `reaches`/`changeReachesOut`) and the drawing (`showsWithin`, `showsAny`), and the
  module currently answers synchronously *plus* incrementally (`wholeList`,
  `listAfter`, `listEditBetween`, `rehidden`, the `Made.ordinal/inOrder/far`
  bookkeeping) so that a keystroke never remakes the list — the contract
  `test/notesboxcost.test.mjs` and `test/drawcost.test.mjs` fence
  (`wholeListCount`, `madeAnew`, "ten letters typed … make no list whole").
  Moving `notesSpan` to the engine means: ask asynchronously per (doc, scope, caret),
  hold the last answer, and give the fields an explicit **pending/stale** state while
  the answer is in flight (the fields cannot await). Two designs are possible and the
  choice is a UI/UX one: (a) show the un-narrowed document until the answer lands
  (no new UI, but edits are momentarily unconstrained unless the pending state still
  refuses), or (b) keep the last span mapped through the change as a pending
  approximation and show a pending marker. Either way `notesboxcost.test.mjs` /
  `drawcost.test.mjs`'s synchronous cost invariants must be rewritten (they measure a
  synchronous implementation), and the `listAfter`/`rehidden` code goes away once the
  answer is the engine's. Not started here: it is an architecture + UI-state change,
  not a deletion.
- **`style-classes` (#442) — `styles.ts`.** The engine's `styles` service already
  answers `customs`, `at` (the style at a caret) and `name-error`, and its `customs`
  payload is the `CustomStyle` shape (`name`, `param`, `from`, `to`, `args`, `lang`,
  now UTF-16 offsets). The client still holds the rest of the question in TS and
  would need new engine operations before the row can empty:
  - `findStyleCall(doc, target)` — the `#הגדרות_*` / `#…_config` call of a target
    with its parsed named args and language (the engine has `style_args`, `calls`
    and the canonical-key table already, so this is a `styles` op `call`);
  - `findInstance(doc, kind, pos)` — the innermost per-element command
    (`#כותרת1(…)`, `#רשימה(…)`, `#הערה(…)`, `#טבלה(…)`, mark classes) at a caret,
    with `from`, `nameTo`, `argList` and its args (a `styles` op `instance`, built
    on the engine's call/frame data);
  - `isOverruled(doc, target)` — `כפה`/`force` on the target's call (fold into `call`
    or its own op).
  Consumers of the sync copies are DOM renders on the hot path: `stylespanel.ts`
  (`styleArg`, `styleInstance`, `scopedInstance`, `isOverruled`, called for every row
  on every `renderStylesPanel`), `ribbon.ts` (`findCustomStyles`, `customStyleAt` on
  caret moves), `contextbar.ts` (custom-style names on every arrow key),
  `shellmenu.ts`, `actionsurface.ts::styleActions`, `reviewpanel.ts` and
  `customstyles.ts` (`findCustomStyles`, `findCustomStyle`, `styleNameError`). The
  edit helpers (`setStyleArgs`, `setInstanceArgs`, `setCustomStyleArgs`,
  `defineCustomStyle`) consume the call/instance objects synchronously, so once the
  reads are async the panel must hold the engine's answer (like `tagselect.ts`'s
  cached `containing` / `renderMarksPane`'s awaited answer) or the edits must take
  the engine-returned call as input. `test/styles.test.mjs` (600+ lines) calls all of
  these synchronously over literal documents and would be migrated to an engine
  stub, with the geometry cases moved into a `docmodel.rs` `styles` test. Not started
  here for the same reason: new engine ops + async conversion of seven DOM renderers,
  none of which can be compiled or run in a writer-only pass.
- **`notes` (#443/#238)** — left alone as instructed (another writer owns `notes.ts`).
- **`vocabulary` (#443)** — `actionsurface.ts::BUILT_IN` untouched (out of this
  task's list; `styleActions()` also reads custom styles synchronously, so it moves
  with `style-classes`).
- **The #444 rows** (`lists`, `insert`, `brackets`, `headings edit`, `structure`,
  `table`, `editorcommands`, `noteflow/notedelete`) untouched, as before.

## UI needed for one design pass

- **A notes-list box while the engine's `narrowing` answer is pending**: when a
  box narrowed to a scope of notes has just had an edit (or just opened), the
  decorations cannot know the new pieces yet. The design pass should choose between
  a pending widget/sentence ("…"), a faded last list, or showing the whole text
  un-narrowed until the answer lands — and say whether edits are refused while
  pending. No UI was changed in this pass.
- **A style panel / ribbon whose style answers are async**: `stylespanel.ts` rows
  (current values, the scope switch, the overrule checkbox), the ribbon's paragraph
  style dropdown and "my styles" list, the context bar's paragraph-style select and
  the shell menu's style entries all currently draw from synchronous reads. They need
  a pending/last-known state, and the control should read the engine's call object
  when writing. No UI was changed in this pass.
- **Deferred note key/hover (from the commits above)**: `jumpDeferred` now resolves
  the jump asynchronously (the key still declines in the same frame when the caret is
  on nothing, but the caret move and the "body missing → write one" edit land one
  engine round trip later); the hover tooltip awaits two engine answers before it
  shows. There is no pending indicator for either; a subtle pending state is the
  follow-up. `revealCursor` awaits the engine's `anchor` before asking `reveal`
  (one more round trip on every reveal, on a deferred caret only for the remap).

## Verification

- `node --check` passed on `test/deferred.test.mjs`, `test/deferrededitor.test.mjs`,
  `test/revealclick.test.mjs`, `test/rules/ownership.mjs`, `test/rules/expected.mjs`,
  `test/rules/owners.mjs`.
- A plain `node -e` import of `ownership.mjs` / `expected.mjs` confirmed the fence
  numbers and that no model module is unasked and no `owners` expected row is stale.
- Not run (writer-only, by instruction): `cargo build/check/test/clippy/fmt`, the two
  new engine test blocks in `docmodel.rs` (deferred cases), `npm test`, `tsc`,
  `esbuild`, the gate. TypeScript types (notably `hoverTooltip`'s async source,
  `runtime.backend` being `undefined`-able at each new await, and `Ref` cast in the
  hover) and the Rust test additions are **unverified until the batch build**.
