# kperf report — typing-path and engine cost hunt

Branch: `work/kperf` (4 commits, nothing pushed).
Writer-only: no cargo, npm, tsc or build was run. `node --check` was run on
`ksav/app/test/indent.test.mjs`. Rust tests below are written but unrun.

## What was already moved (checked before changing anything)

- `#443`: the engine owns the note index (`noteindex.rs`, incremental Typst tree)
  and the scan (`scandoc.rs`); `indexmirror.ts` and `scanmirror.ts` send edits,
  install the answers, and carry the last answer across a keystroke while the
  next one is on the wire. Notes in the view are read from the installed index,
  not rebuilt.
- `#373`: `/words` is the one plain-text answer; `plaintext.ts` is gone.
- `#444`: `structure`, `listEdit`, `tableEdit`, `noteFlow`, `insertEdit`,
  `headingEdit`, `brackets` are engine services, shelf-cached per text and pos
  in `edits.ts::remembered`.
- `spans.ts::nodesNamed` already keeps the scan's calls indexed by name.
- The plan `docs/PLAN-2026-12-01-perf.md` records the typing path at 6.45 ms at
  634 KB; the remaining open items there are O1, O5, O6, O7, O8, O9, O12 and
  item 7's footnote/side-column square in the Typst prelude.

## Fixes in this task

### 1. Engine `structure` — section ends were quadratic (`a5cc65de`)

`edits.rs::headings_list` asked every node in the document for a closer for
each heading: `O(headings × nodes)`. `structure` is the context strip's service
and is asked on every keystroke and caret move, so a sefer with thousands of
simanim paid the square on the typing path.

Now the headings are sorted once and a stack closes each heading at its first
later heading at its level or above (`O(headings log headings)`).

Counted test: `a_heading_list_costs_one_visit_per_heading` (in `edits.rs`).
It builds 2,000 headings at three levels and asserts the visit counter stays at
most twice the heading count, then checks every end against the definition.

### 2. Engine `misplaced_notes` — marker pairing was quadratic (`f99b4289`)

`notepages.rs` walked the note calls backwards for every printed marker, so a
sefer of thousands of notes paid the square of the note count on every compile
(every pause schedules a compile). The last call before a marker is now found
by bisection (`last_call_before`), same result by construction.

Counted test: `pairing_a_marker_with_its_call_costs_a_bisection` (in
`notepages.rs`). It checks six lookups in 8,192 calls against the linear scan
and asserts the step count is logarithmic (≤ 6 × 2 × 13).

### 3. Engine `linked`/`note_plan` — unit and anchor lookup were quadratic (`959ac5f0`)

`linked.rs::note_plan_with` asked every commentary unit for every note
(`keyed.iter().position`) and `parse_units` asked every anchor for every unit
(`anchor_nodes.iter().find`). Both lists are already in document order; both
are now bisected (`unit_at`, `anchor_in`), with anchors sorted explicitly first.

Counted test: `a_commentary_lookup_costs_a_bisection` (in `linked.rs`). On 300
units and 300 notes it asserts the step counter stays in the low thousands
(the old walks would be 180,000).

### 4. App indent view — levels were cubic and word counts quadratic (`d42204d0`)

`app/src/indent.ts::planIndent` runs on every document change while the indent
view is on. `depthAt` walked every qualifying bracket for every planned line
with a linear `structural.find` inside it, and each frame's word count ran a
regex over its whole body (re-reading nested text once per enclosing bracket).

Now:
- levels come from one range addition per qualifying frame and a prefix sum
  over the line starts;
- word counts come from one pass of word starts and a bisection per body;
- frame lookup is direct (`qualifying` frames carry their closers).

Counted test: added block in `ksav/app/test/indent.test.mjs`. It plans a
30-deep nested document with a `PlanWork` step counter and asserts the steps
stay bounded, and it checks every planned level against the old definition
written out longhand in the test.

## What still needs measuring (not fixed here)

- **No bench was run** (writer-only). The typing-path budget ruling (plan item
  3) is still the owner's; re-measure `bench-keystroke.mjs` on a quiet box after
  these commits, especially `/structure` latency.
- **`structure_request` still rebuilds the whole note index and scans the whole
  text on every keystroke** (`noteindex::Doc::new(text).notes()` and
  `scan_bytes`/`nodes` in `edits.rs`). Linear in document size, not superlinear,
  but it is the largest per-keystroke engine cost left here. It wants a kept
  per-document scan/index keyed by the editor's document key, or a lighter
  `note_at`, and a bench before/after. Not done because it changes the service
  contract (no doc key on `structure` today).
- **Plan item 7's prelude square**: foot and side apparatus walks remain
  superlinear (`docs/PLAN-2026-12-01-perf.md`; foot 636 → 2,278 ms for 80 →
  160 pages after the one cut). Needs the design ruling already recorded there.
- **Open findings from `NOTES-PERF-FINDINGS.md` still unmeasured/unfixed**:
  O1 (scan 2.0 ms), O5 (CodeMirror `RangeSet.compare` walk), O6 (count makes
  the whole plain text on every pause), O7 (failed spell check retries on every
  pause), O8 (tag index per version), O9 (lint passes over nodes; `nodesNamed`
  helped but the pause bench is still owed), O12 (pinned note lookup).
- **App `noteDepthAt`** walks all notes on every keystroke via
  `updateContextBar` (`notes.ts`). Measured at ~0.33 ms in the plan; no count
  test was added and it was not changed.
- **App `apparatus.ts`** channel-note `shown.some` and dump `dumps.some` can be
  O(notes × regions/dumps) on the lint pause; likely small for ordinary
  documents, unmeasured for a sefer of many channel notes.
- **App `review.ts::decideAll`** has an `outermost` O(M²) pass repeated up to
  64 times; it is an explicit action, not the typing path, so it was left.
- **Engine `docmodel::outline_request`** calls `starts_its_line` per call, which
  scans back to the previous newline; quadratic only on a huge single-line
  document. Left unmeasured.
- **Engine `subrange.pinnedNote`/`narrowing` note pin lookup** still scans the
  note list; the app's `subrange.ts::pinnedNote` does too (O12).

## UI needed

None. No buttons, panes or visible behaviour were changed. The indent planner
keeps the same rules and the same levels (held by the new test's longhand
definition).

## Notes for the next batch

- Rust tests added are unrun: `a_heading_list_costs_one_visit_per_heading`,
  `pairing_a_marker_with_its_call_costs_a_bisection`,
  `a_commentary_lookup_costs_a_bisection`.
- The new TS count test requires the normal `.tmp-test` build from
  `npm test`/`run.mjs`; only syntax was checked with `node --check`.
- No `.comtai/` files or other tool files were committed.
