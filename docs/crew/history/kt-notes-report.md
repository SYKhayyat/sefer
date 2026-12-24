# Notes-box test failures — report

Worktree: `~/.cache/ksav-crew/w-kt-notes` (branch `work/kt-notes`).

## Real bugs found (code)

1. **`narrowing.ts::listAfter` dropped `Span.pending` on a list its edit left empty**
   (`ksav/app/src/narrowing.ts`, fixed in `00c8fcc0`).
   `wholeList` marks an empty span `pending` while `!indexDescribes(doc)`, so the
   writer can type through the round trip in which the engine's note index has
   not described the text yet (#480). `listAfter` built its span with
   `spanOfPieces(pieces)` and never marked it. A box that had pieces and whose
   edit emptied them before the index answered therefore became an *empty* list,
   and `reaches` refuses every edit in an empty list. This is the exact #480
   failure commit `783cd7e8` set out to fix, left in the incremental path.
   `drawcost.test.mjs` caught it as `pending` present on the list from nothing
   and missing from the edited list. `listAfter` now takes `doc` and marks the
   empty result `pending` when `!indexDescribes(doc)`.

   Verified: `node test/run.mjs drawcost` — 79 passed (was 73 passed, 6 failed).

2. No other real bug was found in `783cd7e8`'s `sameOutside` / `carryIndex` or
   in `65c2383d`'s `withoutTyping`. `noteshift.test.mjs` (unchanged) still holds
   `shiftIndex`/`carryIndex` to the oracle, and the drawing tests in `drawcost`
   and `notewriting` are green with the changed `sameOutside`.

## Stale tests (test-side only; each proven from git log before changing)

The batch merge moved headings, the note index and editing rules into the
engine (#442, #443, #444), and commits `03a1e299` / `783cd7e8` rewrote or added
node-test setups that were "written but unrun". All failures below are those
tests not installing/stubbing the engine's answer, or one malformed fixture
call.

- **`narrowing.test.mjs`** (`b691e2cb`): sections read the engine's
  `headingedit headings` through the synchronous `headings()` shelf, which is `[]`
  until an answer lands; the test had no heading backend. Added
  `test/fakeheadings.mjs` (a stub headingEdit handler over the fixture's
  `#כותרת` marks + `settleHeadings`), prefetched each document before its
  synchronous section read, and restored the fixture's note rows before reading
  an older state's text again (the note index holds one text at a time). Also
  two section blocks read the old and new document in one expression after the
  shelf had moved to the new text; the old span is now read first.
- **`notesboxcost.test.mjs`** (`ec28fbd6`):
  - section scope (`within`) and `spanAt` needed the same heading stub settled
    before use;
  - two edited scenarios read the fixture text again after earlier edits had
    installed the index for the edited text (#443); the fixture rounds are now
    reinstalled before those reads;
  - the incremental list requires the scan of the edited text to be an edit of
    the scan before (`spans.ts::editBetween`). The #443 rewrite shrank the
    fixtures below the 16 KB `rescan` threshold, so `scan()` made a fresh scan
    and `listAfter` always returned null (`wholeListCount` 24 instead of 0). The
    test now supplies the engine's line-window scan answer through
    `test/fakescan.mjs::installScanEdit` (the same rule `scanincremental.test.mjs`
    drives the fake engine with), before the state update;
  - the deferred-body test expected 3 pieces for a note written inside a
    deferred body's prose, but `notesSpan`'s documented rule is that a note
    inside another taken note is part of its parent's piece (already on screen);
    the rows give 2 pieces, labels `הערה 1`, `הערה 2`;
  - the rewritten four-shape fixture produced 9 several-note lists against a
    `> 10` assertion. Added a fifth shape (three notes side by side) so the
    assertion is kept and now exceeded (18 lists).
- **`notewriting.test.mjs`** (`26bcbaee`): one `inline()` call passed the whole
  marker (`#הערה[חיצונית`) instead of the `#name[` head `noterows.mjs` takes,
  so it threw locating the body; and the "typing in a shown note draws nothing
  whole" case needed the engine scan answer spliced onto the previous scan for
  the same reason as `notesboxcost`. Added `test/fakescan.mjs` for that.
- **`notelangs.test.mjs`** (`95c2a20d`): after #444 `docLangAt` is the engine's
  `insertedit doc-lang`, read synchronously from the shelf; `applyPick` and
  `unrendered` were called with no answer installed, so English fixtures fell
  back to the page direction (`he`). Added an `insertEdit` doc-lang stub, a
  `useLang` page-direction tiebreak for the prefetch, and settling of the
  positions asked about before each synchronous read. Also fixed one
  `inline(doc, marker, …)` that passed the full `#fnote[a note]` instead of the
  `#fnote[` head.

## Verification

`node test/run.mjs drawcost notesboxcost notebox notesbox notesbox-writer narrowing notewriting notelangs`:

- 465 passed, 0 failed across `drawcost` (79), `notesboxcost` (134),
  `narrowing` (83), `notelangs` (123), `notewriting` (46).
- `notebox.test.mjs`, `notesbox.test.mjs`, `notesbox-writer.test.mjs` were
  skipped by the runner with `no dist/ — run npm run build first` (these are
  browser tests; the task forbids builds and browser runs). They were read for
  staleness and left unchanged; they were **not run**.

## UI needed

None — no new buttons or screens are needed for these fixes.
