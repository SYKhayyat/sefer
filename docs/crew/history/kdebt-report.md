# kdebt: engine-move debt in ksav/app and ksav/tools

## What was done
- Removed the dead exports the `headingedit` move left in `src/headings.ts` (`levelUnder`, `setLevel`, `deleteSection`, `makeHeading`, `toggleInContents`), the dead `SPELLING` table, `MAX_NAMED_LEVEL`, `nodeAt` and `childrenOfRole` in `src/spans.ts`, and `CommentSpan` in `src/ksav-lang.ts`; none had an importer in `src/`, `test/` or `tools/`.
- Removed the now-unused `COMMAND_EN` import in `src/spans.ts` and the unused `Edit` type import in `src/notes.ts`.
- Deleted the two tracked scratch scripts with hard-coded paths, `ksav/app/tmp-scan.mjs` and `ksav/app/where.mjs`.
- Fixed the stale `fixtures` script in `ksav/app/package.json`: it called `emit-structure-fixtures.mjs`, `emit-insertion-fixtures.mjs` and `emit-note-insertion-fixtures.mjs`, all deleted after #444.
- Updated comments that still placed current behaviour in deleted TypeScript modules (`insert.ts`, `brackets.ts`, `table.ts`, `entity.ts`, `editorcommands.ts`) across `girsa.ts`, `smartnav.ts`, `sourcenote-lint.ts`, `numbering-lint.ts`, `tagselect.ts`, `styles.css`, `errorlines.ts`, `editorstate.ts`, `settings.ts`, `indent.ts`, `actionsurface.ts`, `deferred.ts`, `main.ts`, `spans.ts`, `structure.ts`, `test/panelede.test.mjs` and `test/rules/grammarwalk.mjs`.
- De-duplicated shelf key building: `tableedit:at:<pos>` is now built in one helper (`tableAtAnswer`) used by both `makeContext` and `contextAnswer` in `structure.ts`, and the `brackets:analyze` key is one constant shared by `bracketAnalysis` and `bracketAnalysisNow` in `edits.ts`.
- Removed unused imports left in test and tool files after the move (`tools/card.mjs`, `test/bindings.test.mjs`, `test/deferrededitor.test.mjs`, `test/minimap.test.mjs`, `test/opening.test.mjs`, `test/pageserve.mjs`, `test/panelede.test.mjs`, `test/renumber.test.mjs`, `test/rules/engines.mjs`, `test/rules/notepages.mjs`, `test/settings.test.mjs`, `test/shell.test.mjs`, `test/styleediting.test.mjs`, `test/toolchain.test.mjs`, `test/uilanguage.test.mjs`, `test/writer.test.mjs`).

## Checks
- Checked every removed export against all importers in `ksav/app/src`, `test` and `tools` before removal.
- Ran `node tools/imports.mjs`: acyclic, 187 modules, no forbidden names.
- Ran `node --check` on every edited `.mjs` file; parsed `package.json` with node.
- Did not run `tsc`, `npm test`, `cargo` or any build, per the writer-only rule. The later batch build/typecheck still has to verify the TypeScript edits.

## Fences and ceilings
- Measured `boundary` readers = 75 and `readers` = 33, 3 model: both ceilings are still exact, so neither could be lowered.
- Measured `as unknown as` casts = 13, still matches `TOTAL_CASTS`; the other ceilings are unchanged.

## UI needed
- None.
