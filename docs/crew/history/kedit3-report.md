# kedit3 — #444 finished: the last five services and the two leftovers

Worktree `work/kedit` (branch `work/kedit`), seven commits on top of `0fa40550`.
All eight editing services now have their rules in the engine and no TypeScript
copy: `noteflow`, `commandedit`, `insertedit` (previous session), plus
`brackets`, `listedit`, `tableedit`, `headings`, `structure` and the
`mode.ts`/`alignment.ts` leftovers (this session).

Nothing was built: no `cargo`, no `npm test`, no `tsc`, no `eslint` (the rule).
Run were `node --check` over every `.ts` in `app/src` and every `.mjs` in
`app/test` and `app/tools` (only `dom.ts`, `i18n-en.ts`, `icons-ksav.ts`,
`vite-env.d.ts` fail, as on HEAD), `node test/rules/readers.mjs` (7 checks, 0
red, 35 readers, 5 model) and a node script that recomputes the
`asyncaction` bare-`void` inventory. Every Rust change, every rewritten JS test
and every TypeScript edit is **unverified by a compiler**.

## The commits

| commit | what it does |
| --- | --- |
| `49d6cb5c` | **brackets**: `brackets.ts` deleted. `edits.ts` gains `brackets()`, `bracketAnalysis()` (shelf) and `bracketAnalysisNow()` (awaited, and keeps the answer on the shelf). `compile.ts::planFor` is an ask, so it and `bodyOnScreen` are async; `exportBody()` is what the emitted view and `jumpToSourceOffset` read. `bracket-lint.ts` draws the engine's `analyze` answer, `scanLinter` stands down after an async build. `pairedDelimiters` moves to `compartments.ts`. |
| `790ba33c` | **listedit**: `lists.ts` deleted. The registry's list actions are one `listedit` operation each; the `StructureContext` resolves the list and the item from one `listedit at`; `bracket-lint.ts` asks `listedit bracket-lists`; `contextbar.ts`'s `canMakeList` is `listedit can`; `LIST_DEPTHS` moves to `actionsurface.ts`. `edits.ts` gains `onEditAnswer` (the announce hook). |
| `dc2b9056` | **tableedit**: `table.ts` deleted. Every table action is one `tableedit` operation; the caret is the engine's second answer (`tableedit caret-in` against the text the edit produced), with the `moves` map naming the cell the writer's own went to. The four navigation actions are `step-cell` / `step-grid`. |
| `badd69ed` | **fix**: enablement and the edit are **one** shelf answer. Asked under two keys, pressing a control whose `can` had landed was a miss for the edit, and a miss reads as "no edit" — a button that does nothing on the first press. Found while writing the headings commit; fixed for lists, tables and the navigation entries. |
| `cff9689d` | **headings**: `headings.ts` is the client half of `headingedit` (engine gains `headingedit headings`). `headings`, `headingAt`, `sectionAt`, `sectionEnd`, `sectionsToFold` are shelf reads and two `find`s over the engine's rows; every edit is an await; `asked(...)` is the registry's one-key pair. `continueLevel` is gone (`insertedit plan` continues a snippet's level). `ribbon.ts` awaits `unwrapHeading` and the contents-depth change. |
| `ef24a1f4` | **structure**: the innermost-wins rule is the engine's `structure` service. `structureAt`, `structureNear` and `whereAmI` are shelf reads of `structure at` / `near`; `availableAt` and `whyNot` ask which structure holds the caret. The context loses `note()` and `line()`, and with them the last grammar import: `structure.ts` is now the registry (presentation) and the asks. |
| `6fab3c69` | **leftovers**: engine gains `insertedit edge-at`. `mode.ts` loses `insertionAt`, `legalAt`, `docLang`, `prosePart`, `withMode`, `snippetAt` and the legality tables; `alignment.ts` keeps only `edgeAt` (the shelf read). `shellmenu.ts` greys a command from `insertedit plan`'s refusal; `compartments.ts`'s `#` completion dispatches the plan's answer; `notes.ts`/`apparatus.ts` use `docLangAt`. |

## Engine changes (uncompiled)

- `docmodel.rs`: `headingedit` gains `"headings"` — the full heading list (range,
  title range, level, `levelFixed`, name, lang, `nameTo`, `argsFrom/To`), plus a
  Rust test (`heading_edit_lists_the_headings_with_their_ranges`).
- `edits.rs`: `insertedit` gains `"edge-at"` (the alignment of the paragraph at
  a caret, from the wrapper reader `align_plan` uses), plus a Rust test
  (`insertedit_reads_the_edge_a_paragraph_is_aligned_to`).

## Fences lowered (each in its commit)

| fence | before | now |
| --- | --- | --- |
| `owners.mjs` UNOWNED | 12 | 7 |
| `owners.mjs` UNOWNED_MODULES | 8 | 5 |
| `readers.mjs` MODEL_OF_VIEW | 8 | 5 |
| `readers.mjs` READERS | 38 | 35 |
| `boundary.test.mjs` READERS | 80 | 75 |

`expected.mjs` lost the five owner rows (brackets, list, table, heading,
structure). `CONTRIBUTING.md` / `ksav/README.md` gate-check count unchanged (77):
no gate entry was added or removed; `editor-editrules` now carries five more
sections.

## Deleted files

`app/src/brackets.ts`, `app/src/lists.ts`, `app/src/table.ts`;
`app/test/brackets.test.mjs` → rewritten (pairing switches + wiring only),
`app/test/lists.test.mjs`, `app/test/table.test.mjs`, `app/test/headings.test.mjs`,
`app/test/mode.test.mjs` → deleted.

## Tests written (unrun)

- `test/rules/editrules.mjs`: five new sections over the loopback — `listedit`
  (at, can, add, split, break, para, indent, delete, move, set-kind, make,
  bracket-lists), `tableedit` (at, can, insert-row, move-row, delete-column,
  merge, split, toggle-header, set-width, equal-columns, auto-columns, delete,
  step-cell, step-grid, caret-in), `headings` (promote, demote, level-under,
  move, delete, unwrap, make, toggle-in-contents, contents depth, can),
  `structure` (at, near, innermost-wins, table row/col, the blank line that is
  not a heading) and `brackets` (analyze, move-out, enclosing, **and the
  invariant that healing moves no line**, which `diagview.test.mjs` used to
  assert against the client's own analysis).
- `test/structure.test.mjs` rewritten: registry shape, the asks, the note
  paragraph action, the "no surface decides `enabled` by running the operation"
  source fence. The corpus sweeps it ran (every action × every caret of 28
  documents, `enabled` against `run`, the caret left in a body) were sweeps over
  rules that are no longer in the view; they are not reproduced against the
  loopback because that would be thousands of HTTP requests per gate run.
- `brackets.test.mjs`, `lints.test.mjs`, `compile.test.mjs`, `exports.test.mjs`,
  `spans.test.mjs`, `renumber.test.mjs`, `language.test.mjs`, `coverage.test.mjs`,
  `mutants.mjs`, `fakeedits.mjs` consumers updated to the engine's answers.

## What I could not verify — read this before trusting the batch

- Every TypeScript edit is **uncompiled**. The riskiest shapes: `api.ts`'s new
  answer interfaces (`ListEditAnswer`, `TableEditAnswer`, `HeadingRow`,
  `StructureWhere`, `BracketProblem`), the `remembered<Asked>` combined asks in
  `structure.ts`, and the three rewritten async call sites in `ribbon.ts` /
  `compartments.ts` / `shellmenu.ts`.
- The two new engine ops are **uncompiled Rust**.
- `structure.test.mjs`'s stubs are hand-written engine answers; if a field name
  in `api.ts` is wrong in both, the pair agrees and the gate still passes.

## Pre-existing red found (not mine, from the merged batch)

`test/asyncaction.test.mjs`'s INVENTORY has no entry for two bare `void` calls
that the merged #442 commits added: `src/main.ts:renderOutline` (three call
sites) and `src/tagselect.ts:askTag` (two). `node test/mutants.mjs` also reports
`writer-note-typed-collapses` as out of date. Both were there before this
session's first commit; I left them alone (they belong to those issues) — the
batch will fail that test until two INVENTORY lines are added.

## UI needed (no screen or button changed here)

1. **Enablement arriving a frame late — partly removed.** `edits.ts` now has
   `onEditAnswer`, and two surfaces are wired: `contextbar.ts` redraws the strip
   and `hydra.ts` redraws an open hydra, and `structure.ts` drops its resolved
   caret so the redraw asks again. **Not wired**: the ribbon's alignment buttons
   (`refreshAlignState` reads `alignment.edgeAt`), its paragraph-style box
   (`ribbon.paragraphStyleAt` reads `headings.headingAt`) and the font boxes.
   Each is now a shelf read that answers `null`/`0` for the frame before the
   answer lands. One `onEditAnswer(() => refreshAlignState())` and the same for
   the paragraph box would close it; I left them out to keep this batch a
   behaviour-preserving change. **This is the one decision to make in the design
   pass.**
2. **The print banner's repair count is a shelf read.** It is right whenever the
   document has compiled (the compile itself asks `brackets analyze` and keeps
   the answer, which is what `exports.test.mjs` now stands in for); a document
   that has never compiled prints without the banner, and `warnIfHealed` refines
   the status bar a frame later.
3. **A note marker's snippet is the raw snippet for one frame.**
   `insertion.ts::snippetAt` (the note path's marker, which is built by a pure
   function) answers the untranslated, unseparated snippet until `insertedit
   plan` lands. In practice the transform has landed by the time a writer can
   click.
4. **A refused `#` completion now says so a frame after the key**, like the
   other refusals; a completion that turns out to be a note hands off to
   `insertSnippet`.
5. **A dropped editing ask** (transport failure) still logs to the console and
   changes nothing; there is no status-line sentence for it, unlike a refusal —
   left as instructed.

## Files touched

- engine: `engine/src/docmodel.rs`, `engine/src/edits.rs`
- deleted: `src/brackets.ts`, `src/lists.ts`, `src/table.ts`;
  `test/brackets.test.mjs` → rewritten (rewritten file listed under "rewritten"),
  `test/lists.test.mjs`, `test/table.test.mjs`, `test/headings.test.mjs`,
  `test/mode.test.mjs`
- rewritten: `src/alignment.ts` (30 lines), `src/headings.ts` (client half),
  `src/mode.ts` (vocabulary only), `src/bracket-lint.ts`, `test/structure.test.mjs`,
  `test/brackets.test.mjs`
- edited: `src/actionsurface.ts`, `src/api.ts`, `src/apparatus.ts`,
  `src/compile.ts`, `src/compartments.ts`, `src/contextbar.ts`, `src/deferred.ts`,
  `src/edits.ts`, `src/emitted.ts`, `src/exports.ts`, `src/hydra.ts`,
  `src/insertion.ts`, `src/ksav-lang.ts`, `src/lintkit.ts`, `src/notes.ts`,
  `src/numbering.ts`, `src/panehost.ts`, `src/panescroll.ts`, `src/reveal.ts`,
  `src/ribbon.ts`, `src/shellmenu.ts`, `src/structure.ts`
- fences/docs: `test/rules/ownership.mjs`, `owners.mjs`, `expected.mjs`,
  `readers.mjs`, `editrules.mjs`, `test/boundary.test.mjs`,
  `test/asyncaction.test.mjs`, `test/coverage.test.mjs`, `test/language.test.mjs`,
  `test/renumber.test.mjs`, `test/spans.test.mjs`, `test/mutants.mjs`,
  `test/compile.test.mjs`, `test/diagview.test.mjs`, `test/exports.test.mjs`,
  `test/lints.test.mjs`

Shortcuts taken that would be costly to reverse: the corpus sweeps in
`structure.test.mjs` (every action over every caret, `enabled` against `run`,
and the caret-left-in-a-body sweep) are gone and are not reproduced against the
engine — they would be thousands of loopback requests per gate; the engine's own
Rust tests and the new `editrules.mjs` sections cover the rules they tested.
`structure.ts` still carries `stepWidth` (one notch of `fr`) and the `moves`
map (which cell the writer's own went to) as view-side arithmetic because
`tableedit` answers only `caret-in` for a row/column named by the caller.
