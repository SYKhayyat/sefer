# kfollow report

Three items, one commit each. No builds or test suites were run (only `node --check` on the two `.mjs` test files).

## 1. fold.test.mjs — the #87 `foldLength` block

Commit `ff9d6065` (`test(app): give the fold-length test the engine's bracket answer (#444)`).

`foldLength` now reads `edits.ts::bracketAnalysis`, which is `null` until the engine's `brackets analyze` answer is on the shelf. The test called `chip(...)` directly, so every measurement came back `null`.

Changes:
- Added `chipAnswered(doc, from, to, open)`, which installs the engine answer with `stubEdits({ brackets })` (same pattern as `exports.test.mjs`), calls `bracketAnalysis(doc)`, awaits `settledEdits()`, and only then asks `foldLength`.
- Every assertion in the block is kept and now supplies the problems the engine would report for that document (empty for closed notes/regions, the opener offset for unclosed ones).
- The two "refuses" assertions now also have a control: the same fold with an empty problem list returns a length. That is what makes the refusal able to fail — if `foldLength` stopped reading the engine's verdict, the refusal assertion would change.
- The two-opener document keeps both assertions, plus the same control for the unclosed opener.

Not run: the suite needs `.tmp-test` built, which was off-limits for this task. `node --check` passes.

## 2. narrowing.ts — one `LISTS` key per box

Commit `5b423ca5` (`fix(app): key a notes list on its scope and the note it hangs on (#484)`).

`notesSpan` keyed `LISTS` by `JSON.stringify(scope)` alone. Two boxes with `{ depth: 1, under: "caret" }` anchored on different notes shared one slot, so each call evicted the other and rebuilt the list (`wholeList`).

Changes:
- Added `listKey(scope, caretNote)`: the scope key plus the anchoring note's offsets (`from:bodyFrom:bodyTo`) when `under` is `"caret"`, or `away` when the caret is in no note.
- `notesSpan` now resolves the anchor note (from `notesIn(doc)`) before the lookup and uses that key. `held.caretNote === caretNote` remains the final guard, so a box can never be answered with a list made for another anchoring note.

## 3. Tests for two such boxes

Commit `e18d31b3` (`test(app): two caret-anchored notes boxes keep their own cached lists (#484)`).

Added to `test/narrowing.test.mjs` (the `under: "caret"` area):
- Two outer notes each with one child, one `{ depth: 1, under: "caret" }` scope, two caret positions. Asserts each position returns only its own child body.
- Reads both boxes in turn six times and asserts each still returns its own list.
- Asserts `wholeListCount()` does not grow during the alternating reads, i.e. the cache no longer thrashes.

Not run: both new tests are unrun (no build). `node --check` passes.

## Gates skipped

- `node test/run.mjs`: skipped because it needs `.tmp-test` built and builds were forbidden. `node --check` passed on `test/fold.test.mjs` and `test/narrowing.test.mjs`.
- `cargo`, `npm test`, `tsc`: not run, per task rules.

## UI needed

None. No new buttons or screens; this changes only the list cache and its tests.
