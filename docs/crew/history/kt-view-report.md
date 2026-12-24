# kt-view report — view and layout test failures

Worktree: `~/.cache/ksav-crew/w-kt-view` (branch `work/kt-view`).

## Real bugs found

None. Every runnable failure in the assigned files was a test left stale by the
deliberate engine move (#442/#443/#444): the tests still asked the view to walk
the old TypeScript rules instead of stubbing the engine's answer, and two
assertions had stale offsets / stale source expectations. No product code was
changed, and no assertion was weakened or removed.

## What was wrong, per file

All decisions are proven from git log; none is a weaker replacement assertion.

- **contextualtabs.test.mjs** (1 failure) — `structureNear` for the table asked
  for the engine's `structure at`/`near` answer, introduced by `ef24a1f4`
  ("which structure holds the caret is the engine's `structure` service (#444)").
  The node suite has no engine, so the test now installs a `stubEdits` structure
  answer for its one table document, the same way `structure.test.mjs` does.
- **layouts.test.mjs** (11 failures) — `layoutFor` reads the engine note index
  through `notesIn`, which is empty without installed rows since `03a1e299`
  ("the note index is the engine's; the TypeScript walk is deleted (#238,
  #443)"). Each document is now given its `noterows` rows before asking about
  its layout.
- **modeline.test.mjs** (3 failures) — `thisNoteScope` reads `noteAt` from the
  same engine index (`03a1e299`). The two notes in the test document now have
  their `noterows` rows installed before asserting the pinned note.
- **language.test.mjs** (4 failures) — `applyPick`/scaffold ask `insertedit
  doc-lang` and `insertedit plan`, moved by `e64c95e4` and `6fab3c69` (#444).
  A stub answers `doc-lang` from the text and `plan` with the unchanged snippet,
  and the pick is repeated until the shelf answers have landed.
- **macros.test.mjs** (1 failure) — `describe`'s snippet step asks
  `insertedit command-of`, moved by `e64c95e4` (#444). A stub answers
  `command-of`, and `commandOf` is asked once before the description read.
- **panelede.test.mjs** (1 failure) — the source assertion expected the old
  TypeScript list-nesting loop `for (let p = n.parent; ...)`. Commit `d3c8ecec`
  moved list folding to `commandedit fold-lists` (#444). The assertion now
  requires `commandEdit(doc, "fold-lists", { depth })` and that the deleted
  TypeScript walk is not back.
- **saying.test.mjs** (3 failures) — `whyNot` now asks the engine's `structure`,
  `listedit` and `tableedit` answers (`ef24a1f4`, #444). A stub supplies those
  answers for the table/list/heading documents; the sweep warms the shelf per
  caret because the shelf holds a bounded number of answers.
- **tagselect.test.mjs** (2 failures) — the test's wire-tag helper builds an
  exclusive end (`body.to = close`, `whole.to = doc.length`), matching
  `docmodel.rs::tags_request` (`body.to = frame_close.min(doc_len)`), but the
  assertions expected one past that (`16`/`17` instead of `15`/`16`). The
  assertions were correct in principle but off by one; they now assert the
  exclusive ends the helper and engine produce. (`0f53a2c7`, #442.)

## Not fixed here / blocked by environment

- **splitterdrag.test.mjs** — skipped (`SKIPPED splitterdrag: no Chromium would
  start`), so the suite records it as "asserted nothing". It is a real-browser
  pointer-drag test (`openApp()` / `page.mouse`), and this task forbids browser
  runs. No code or test change was made; it needs a browser-enabled environment.

## Checks run

`node test/run.mjs layouts modeline language panelede contextualtabs tagselect
saying macros` (app dir):

- 9 files, 340 passed, 0 failed (includes `uilanguage.test.mjs`, matched by the
  `language` filter).

No cargo, builds, full suite, browser, push, or subagents were run.

## UI needed

None. No new buttons or screens are needed.
