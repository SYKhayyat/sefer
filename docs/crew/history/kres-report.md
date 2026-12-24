# kres — merge of work/kedit into work/kmerge resolved

Worktree `~/.cache/ksav-crew/w-kmerge`, merge commit `63ae6f13`
(`Merge branch 'work/kedit' into work/kmerge`). All 13 conflicted files resolved
keeping both sides' intent; no deleted TypeScript copy was brought back.

## Resolutions

| file | resolution |
| --- | --- |
| `src/actionsurface.ts` | kedit side: `void healAll(v).then(...)` (engine-backed async heal), matching the `src/actionsurface.ts:healAll` inventory row. |
| `src/api.ts` | merged: kedit's documented `BracketProblem`, plus the batch's `BracketList` and `BracketOrphan` (used by the merged `BracketsAnswer`). |
| `src/bracket-lint.ts` | kedit's async rewrite over `edits.ts::brackets` (`analysis()`, `healOne`, `healAll`, `applyBracketList`, async `scanLinter`), but orphans and bracket lists are read from the same `brackets analyze` answer the batch moved into the engine (#442/#443) instead of the client scan (`orphanChildren`) or a second `listedit bracket-lists` ask. No client-side model left. |
| `src/lintkit.ts` | kedit side: async `build` and the post-await document stand-down. |
| `src/numbering.ts` | batch side (ours): the whole model is the engine's `numbering` service (#442); kedit's only changes there were to the old client copy, which the batch deleted. |
| `test/asyncaction.test.mjs` | kedit's bracket-lint/healAll inventory rows kept, plus the two missing rows the report named (`src/main.ts:renderOutline`, `src/tagselect.ts:askTag`) and a wording fix on `applyBracketList` (now the `brackets analyze` answer, not `listedit`). |
| `test/lints.test.mjs` | kedit side (rewritten over `stubEdits`; no import of the deleted `brackets.ts`). |
| `test/renumber.test.mjs` | batch side for the section-counting block (engine `numbering` stubs), kedit's comment for the deleted `levelUnder`/`continueLevel` block. |
| `test/rules/expected.mjs` | the seven now-fixed owners rows dropped; one row added for `edit-note-flow` (`deferred.ts`, issue 444), which was the only remaining unowned model row and had no expected entry on either side. |
| `test/rules/owners.mjs` | fences recomputed: `UNOWNED = 4`, `UNOWNED_MODULES = 3` (computed from the merged `ownership.mjs` QUESTIONS/CLASSIFIED). |
| `test/rules/ownership.mjs` | merged CLASSIFIED/QUESTIONS: `notes`/`numbering` dropped (engine's now), `lists`/`headings` dropped (deleted or client half), `bracket-lint` is a pure linter with `issue: null` over the engine's answer, `edit-brackets` and `diagnostics` views empty. |
| `test/rules/readers.mjs` | fences recomputed: `MODEL_OF_VIEW = 3`, `READERS = 33`. |
| `test/structure.test.mjs` | kedit's imports (`stubEdits, settledEdits`); the deleted `table.ts`/`lists.ts`/`notes.ts` imports are gone. |

Also fixed (not conflicts): `test/mutants.mjs` `writer-note-typed-collapses` — its
`from` string no longer matched `src/ksav-lang.ts`; it now targets the current
guard ` && !around.typing(s.from, nb.closed ? nb.to : text.length + 1)) {`.

## Checks run

- `node test/rules/readers.mjs`: 7 checks, 7 pass, 0 red — 33 readers, 3 model.
- `node --check` over every added/modified `.ts` and `.mjs` in `ksav/app`: all pass.
- Import sweep: no import in `src/`, `test/`, `tools/` names the deleted
  `brackets.ts`, `lists.ts` or `table.ts` (the only `mode.mjs` imports point at
  the still-existing `mode.ts`).
- `owners.mjs` was not executed (esbuild is not installed in this worktree).
  Its fences and expected rows were recomputed with a script that imports
  `ownership.mjs` and `expected.mjs` and parses `engine/src/services.rs` for the
  service names: 4 failing decisions today, all covered by `expected.mjs`.
  `boundary.test.mjs` READERS (75) was verified by reproducing its grammar-import
  filter with grep (75 files).

## Not run (per writer-only rules)

- No `cargo`, `npm test`, `tsc` or build. `lints.test.mjs`, `renumber.test.mjs`,
  `structure.test.mjs`, `asyncaction.test.mjs`, `owners.mjs` and the mutant are
  unverified beyond `node --check` / import sweep.

## UI needed

- No screen or button changed. The editing services are engine-backed exactly as
  both branches intended; nothing here needs new UI. (The kedit3 report's design
  note about wiring `onEditAnswer` into the ribbon's alignment buttons, paragraph
  style box and font boxes still stands, unchanged by this merge.)

Shortcuts taken that would be costly to reverse: none.
