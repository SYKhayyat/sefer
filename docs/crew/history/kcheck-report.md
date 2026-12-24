## Fixed

1. **`ksav/app/src/edits.ts` — missing edit-service doors**  
   The merge left `headings.ts` importing `headingEdit` and `structure.ts` importing `tableEdit` from `edits.ts`, but `edits.ts` had no such exports, no conservative defaults, or type imports. Added:
   - `headingEdit(text, pos, op, args)` wrapper over `Backend.headingEdit`
   - `tableEdit(text, op, args)` wrapper over `Backend.tableEdit`
   - `HeadingEditAnswer`, `HeadingEditOp`, `TableEditAnswer` imports and `NOTHING` defaults

   Commit: `6874cee4 fix(editor): restore the heading and table edit doors in edits.ts`

2. **`ksav/app/test/hiding.test.mjs` — stale test importing deleted rules**  
   The test imported `blockAround`, `foldAround`, `foldCloser`, `hideBlock`, `hideLines`, and `isFoldMark` from `src/hiding.ts`. Those rules moved to the engine's `commandedit` service (and `hiding.ts` now only contains the three mark constants). Deleted the stale test, since the rules are covered by the engine's `edits.rs` tests and `test/rules/editrules.mjs`.

   Commit: `dcafb7bf test(editor): drop hiding.test.mjs whose rules moved to commandedit`

## Unsure / not checked

- I did not run `cargo build`, `cargo check`, `cargo clippy`, `cargo test`, `npm test`, `tsc`, or any build, per the writer-only rule.
- I used static checks over TS imports/exports, deleted-module references, stale `.tmp-test` imports, and Rust top-level symbols/imports. Rust type mismatches, borrow errors, and `clippy -D warnings` items were not verified against a compiler.
- No UI changes are needed for these fixes.

## UI needed

None.
