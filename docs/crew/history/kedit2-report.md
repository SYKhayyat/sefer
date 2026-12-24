# kedit2 — #444, the view calls the engine and the TypeScript copies go

Worktree `work/kedit` (branch `work/kedit`). Four commits on top of `48bc9326`.
**Three of the eight services are done**: `noteflow`, `commandedit`,
`insertedit`. **Five are not**: `brackets`, `headings`, `listedit`, `tableedit`,
`structure`. The tree is consistent — every deleted module's importers are
rewired, every file I touched passes `node --check`, and `node
test/rules/readers.mjs` is green — but the task is not complete and the next
session should start from "Where the other five stand" below.

Nothing was built: no `cargo`, no `npm test`, no `tsc`, no `eslint` (the rule).
Only `node --check` over every changed `.ts`/`.mjs` and `node
test/rules/readers.mjs` were run. The Rust unit tests and the engine-backed
`editrules.mjs` are written and **unrun**.

## The design the three commits share

Every editing rule is the engine's; every ask is async on every transport
(`fetch`, `invoke`, the wasm worker) and most readers are not. So:

- **`app/src/edits.ts`** — the view's one door. One async function per service
  (only the four now deleted: `noteFlow`, `commandEdit`, `listEdit`,
  `insertEdit`), plus a **shelf**: `remembered(key, text, ask)` returns the
  engine's last answer for this exact text, and on a miss asks once in the
  background and returns `null`. Synchronous readers answer conservatively for
  that frame (a control is grey, a command does nothing) and ask once; there is
  no second implementation anywhere.
- **Commands claim, then act.** `editoracts.ts` and `notenav.ts`'s
  `deleteIntoNote` claim the key, await the engine and dispatch what it answered.
  Where the fallback matters (Backspace/Delete at a note marker) the editor's own
  `deleteCharBackward`/`deleteCharForward` runs when the engine answers "no
  marker here", so a key is never swallowed waiting for an answer.
- **The snippet fixtures** the three `emit-*` generators produced from the
  TypeScript rules are gone with the rules; the checked-in JSON under
  `engine/tests/fixtures/` stays as a fixed corpus for the engine's tests.

## What each commit did

### `8cbd1073` — noteflow (`noteflow.ts`, `notedelete.ts` deleted)

- `notenav.ts` is the client half: which box shows a note, which box the caret
  came from, and the two keys. `deleteIntoNote` asks `noteflow delete-into`
  (selection + first words for `twoStep`, the deletion with its `change`,
  `hold` at a formatting edge) and applies it; `followIntoNote`/`followMarker`
  await `noteflow at`; `returnFrom` reads the shelf for the caret.
- `notes.ts` loses `canParaInNote`/`paraInNote`; the registry's
  `note.paraInNote` asks `noteflow para-in-note` through the shelf (so it is
  async underneath while the registry keeps its synchronous two questions).
- Tests: `test/fakeedits.mjs` (a stub backend that records the asks and answers
  in the engine's shapes), `writer.test.mjs` and `noteflow.test.mjs` rewritten
  to assert the request and the dispatch.

### `d3c8ecec` — commandedit (`editorcommands.ts`, `entity.ts` deleted)

- `editoracts.ts` replaces `editorcommands.ts`: fold, hide-block, hide-lines,
  make-a-list, add-contents, fold-sections, fold-lists, entity select/unwrap/
  remove and the hidden break each ask `commandedit` (or `listedit make`) and
  dispatch the answer. A refusal still says why on the status line.
- `hiding.ts` keeps only the three marks (`//`, `/* */`, `//{ //}`) the view
  draws and folds by; `ksav-lang.ts` still imports two constants from it.
- `editorstate.ts`'s `{` input handler asks `commandedit fold-closer` and edits
  only while the document is still the one it asked about.
- `adoptPageSetupAsDefault` moved to `main.ts`, its only caller.
- Tests: `editoracts.test.mjs` (renamed from `editorcommands.test.mjs`),
  `entity.test.mjs` deleted, `panelede.test.mjs` reads `editoracts.ts`.

### `e64c95e4` + `452194ff` — insertedit (`insert.ts` deleted)

- `insertion.ts` is the view's half: `insertSnippet` (**now async**; it returns
  whether anything went in so a refusal is not wiped by a compile), the tiered
  note, `docLang()`, `dirLang()`, the snippet map and Tab, and `insertCommand`.
  `docLang()` and `commandOf()` are shelf-backed because a dozen call sites are
  synchronous; until the answer lands `docLang()` answers the page direction —
  the same `whenSilent` tiebreak the engine is handed.
- Every `insertSnippet` call site was updated: `.then(...)` where the result
  decides whether to `scheduleCompile()` (sectionsetup, smartnav, assets,
  reviewpanel, girsa), `void` where it does not (ribbon, macros, shellmenu,
  formulas, stylespanel, destinations, rowlists, actionsurface), each listed in
  the asyncaction inventory.
- The three fixture generators (`emit-insertion-fixtures.mjs`,
  `emit-note-insertion-fixtures.mjs`, `emit-structure-fixtures.mjs`) are deleted
  and dropped from `test/run.mjs`'s generator list.
- Tests: `insert.test.mjs`, `align.test.mjs` deleted; `language.test.mjs`,
  `notelangs.test.mjs`, `smartnav.test.mjs`, `chrome.test.mjs`,
  `coverage.test.mjs` updated; new gate check `test/rules/editrules.mjs`
  (`editor-editrules`, latex group, needs the release binary) asks `noteflow`,
  `commandedit` and `insertedit` over the loopback — 30-odd assertions on the
  argument the view sends and the answer's shape.

### Fences lowered (each in its own commit)

| fence | before | now |
| --- | --- | --- |
| `owners.mjs` UNOWNED | 21 | 18 |
| `owners.mjs` UNOWNED_MODULES | 15 | 11 |
| `readers.mjs` MODEL_OF_VIEW | 15 | 11 |
| `readers.mjs` READERS | 41 | 39 |
| `boundary.test.mjs` READERS | 83 | 80 |
| `CONTRIBUTING.md` / `ksav/README.md` gate checks | 76 | 77 |

`expected.mjs` lost the three rows (`edit-note-flow`, `edit-commands`,
`edit-insert`). `ownership.mjs` reclassified `notenav`, `editoracts`,
`insertion` as `transport` and dropped the deleted model modules.

## Where the other five stand (next session)

All five still have their TypeScript rules and still ship a non-empty `view` in
`ownership.mjs`. The shelves and the command pattern are in place; what each
needs:

1. **`brackets`** (`brackets.ts`, `bracket-lint.ts`, `view` names both).
   - `analyze` is called synchronously on the **compile path**
     (`compile.ts::planFor`, `bodyOnScreen`) and in `ksav-lang.ts`'s fold
     placeholder; `exports.ts::warnIfHealed` is already async and
     `healedCount()` is not. Making `planFor` async ripples through
     `runCompile`/`bodyOnScreen` — that is the real work of this commit.
   - `bracket-lint.ts` is a CodeMirror linter: `scanLinter`'s function may be
     made async (check `lintkit.ts`), or the diagnostics read the shelf.
   - `pairedDelimiters` is the two settings switches, not a rule: keep it
     (a small settings helper) and say so in `ownership.mjs`.
2. **`headings`** (`headings.ts`) — `headingedit` answers promote/demote/
   set-level/move/delete/unwrap/make/level-under/in-contents/toggle/depth/can;
   the outline questions (`headings`, `headingAt`, `sectionAt`, `sectionEnd`,
   `sectionsToFold`) are the engine's `outline` service, not `headingedit`, so
   that door is needed too. Consumers: `structure.ts`, `ribbon.ts`,
   `shellmenu.ts`, `actionsurface.ts`, `boot.ts`, `narrowing.ts`,
   `numbering.ts`, `deferred.ts`, `stylespanel.ts`.
3. **`listedit`** (`lists.ts`) — `edits.listEdit` is already there; the list
   actions in `structure.ts` and `contextbar.ts` can call it, `LIST_DEPTHS` and
   `canAddItem`'s constant `true` are presentation.
4. **`tableedit`** (`table.ts`) — only `structure.ts` reads it. The engine's
   `can` takes `action`/`row`/`col`/`by`/`width`, and `at` returns the table,
   the grid row/col and the cell index; `structure.ts`'s table actions have to
   become `tableedit` asks.
5. **`structure`** (`structure.ts`, the hub, + the `available` gap the previous
   session named). The registry should keep only presentation (`id`, `glyph`,
   `label`, `why`, `group`, `primary`, `moves`) and carry the engine operation
   each id maps to; `structureAt`/`structureNear` become the `structure` service
   (`at`/`near`), and enablement becomes `listedit can` / `tableedit can` /
   `headingedit can` / `noteflow para-in-note` reads of the shelf. Until the
   engine grows `structure available` this is one ask per answered action.

### Known leftovers inside the three finished services

- `mode.ts` still holds `insertionAt` / `legalAt` / `docLang(doc,pos,silent)`
  and `alignment.ts` still holds `alignPlan` / `edgeOf`. They are the rules the
  engine's `insertedit plan` now applies, and the view calls them from a few
  places (`language.test.mjs`, `notes.ts`, `destinations.ts`, `ribbon.ts`,
  `alignment.ts` callers). They are the same kind of copy the three commits
  deleted and should go in the `insertedit` commit's follow-up.
- `notes.ts::noteAt` (the innermost-note rule) is still TypeScript: it belongs
  to `noteflow at`, but `notes.ts` is #443's module and gutting it touches more
  than this issue's rows.
- `test/rules/editrules.mjs` has no `brackets`/`headings`/`listedit`/
  `tableedit`/`structure` sections yet — add them as those commits land.

## UI needed (no screen or button changed here)

1. **Enablement arrives a frame late.** The ribbon, the hydra and the context
   strip ask their predicates synchronously; an answer that has not landed yet
   reads as "not enabled". For the note paragraph action this is the first time
   it is visible. Either the surfaces redraw when the shelf's answer lands (the
   `announce` hook I removed from `edits.ts` is the shape: one
   `onEditAnswer(() => updateContextBar())` per surface) or a kicked-off ask
   should be awaited before the control is drawn. Pick one before the rest of
   the registry is moved.
2. **A refused insertion is now reported after the key.** `insertSnippet` is
   async: a refusal (`illegalInHeading`, …) lands on the status line a few
   milliseconds after the click. Nothing on screen changes until then.
3. **`docLang()`'s first answer after a caret move is the page direction.**
   A generated command name or ribbon tooltip can be in the wrong language for
   one frame after a document opens. If that flicker is unacceptable the answer
   has to be prefetched on document open.
4. **A dropped editing ask** (transport failure) logs to the console and
   changes nothing; there is no status-line sentence for it, unlike a refusal.
   The existing `setStatus(..., "warn")` path is the place for it once an i18n
   key is chosen.

## Checks

- **Run:** `node --check` over every `.ts` in `app/src` and every `.mjs` in
  `app/test` and `app/tools` (all touched files pass; `dom.ts`, `i18n-en.ts`,
  `icons-ksav.ts` and `vite-env.d.ts` fail it on HEAD too — pre-existing, not
  touched here). `node test/rules/readers.mjs`: 7 checks, 0 red, 39 readers, 11
  model.
- **Not run, by the rule:** `cargo test`, `cargo build`, `cargo clippy`,
  `npm test`, `tsc`, `eslint`, `node tools/doc-counts.mjs`, `test/rules/owners.mjs`
  (needs esbuild). So the new Rust-facing tests, the rewritten JS tests and the
  TypeScript edits are **unverified by a compiler**; the `owners` fence was
  edited by hand and its numbers were derived by a `node` read of the two tables,
  not by running it.
- **Tests written (unrun):** `test/fakeedits.mjs`, `test/writer.test.mjs`,
  `test/noteflow.test.mjs`, `test/editoracts.test.mjs`,
  `test/rules/editrules.mjs` (gate entry `editor-editrules`).

## Files touched

- deleted: `noteflow.ts`, `notedelete.ts`, `editorcommands.ts`, `entity.ts`,
  `insert.ts`, `tools/emit-insertion-fixtures.mjs`,
  `tools/emit-note-insertion-fixtures.mjs`, `tools/emit-structure-fixtures.mjs`,
  `test/entity.test.mjs`, `test/editorcommands.test.mjs`, `test/insert.test.mjs`,
  `test/align.test.mjs`
- new: `src/edits.ts`, `src/notenav.ts`, `src/editoracts.ts`, `src/insertion.ts`,
  `test/fakeedits.mjs`, `test/editoracts.test.mjs`, `test/rules/editrules.mjs`
- rewritten: `src/hiding.ts` (constants only), `src/notes.ts` (rule removed),
  `src/structure.ts` (the note action)
- rewired: `actionsurface.ts`, `assets.ts`, `compartments.ts`,
  `customstyles.ts`, `destinations.ts`, `editorstate.ts`, `formulas.ts`,
  `girsa.ts`, `macros.ts`, `main.ts`, `noteschooser.ts`, `reviewpanel.ts`,
  `ribbon.ts`, `rowlists.ts`, `sectionsetup.ts`, `shellmenu.ts`, `smartnav.ts`,
  `stylespanel.ts`
- fences/docs: `test/rules/ownership.mjs`, `owners.mjs`, `expected.mjs`,
  `readers.mjs`, `test/boundary.test.mjs`, `test/asyncaction.test.mjs`,
  `test/panelede.test.mjs`, `test/chrome.test.mjs`, `test/coverage.test.mjs`,
  `test/language.test.mjs`, `test/notelangs.test.mjs`, `test/smartnav.test.mjs`,
  `test/structure.test.mjs`, `test/run.mjs`, `tools/gate.mjs`,
  `CONTRIBUTING.md`, `ksav/README.md`

Shortcuts taken that would be costly to reverse: the `emit-*` fixture generators
for structure, insertion and note-insertion are deleted (their JSON fixtures
stay checked in, but nothing in the view regenerates them any more); the
`mode.ts` insertion half and `alignment.ts` are left as TypeScript copies for a
follow-up inside `insertedit`.
