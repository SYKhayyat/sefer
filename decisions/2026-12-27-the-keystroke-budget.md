# The keystroke budget

**2026-12-27.** The owner's ruling, recorded where item 3 of
[`docs/PLAN-2026-12-01-perf.md`](../docs/PLAN-2026-12-01-perf.md) drafts it,
and what the bench read when this record was written. The measurement, not a
migration: nothing here decides the shape of the application.

## The ruling

**Under 8 ms per keystroke at 634 KB, in every window
`ksav/app/tools/bench-keystroke.mjs --window all` types in, on the machine that
measures, medians of five alternated rounds.** Half a frame at 60 Hz is 8.3 ms,
which is where the number comes from. Typing-path work stops when the bench
reads under it; a window that reads over it is owed a fix before anything else
on the typing path.

The windows the bench types in — `default`, `two-lists`, `one-of-two`,
`section`, `section-notes`, `note`, `source`, `far-notes` — are held to the
budget one by one. The size is 634 KB (`sefer(810)`, 649,491 characters) and the
instrument is the one every figure in the performance findings was taken with:
an unminified build, headless Chromium, a keystroke as one `view.dispatch` and
the microtasks it queues.

## Where the typing path stands

**The budget is not met yet on this machine.** What the branch `work/kbudget`
brought the bench to, at 634 KB, a window, 200 keystrokes a round:

| reading | load | `default` median | `default` quickest |
|---|---|---|---|
| before this branch (issue #94, `bench-keystroke.mjs` default window) | shared | 78–121 ms | — |
| after the scan, mirror, numbering and transport fixes | 1 % | **12.50 ms** | 11.11 ms |
| the same build | 13 % | **15.59 ms** | 13.36 ms |

The other windows, one round of 100 keystrokes each, on the same build (the
machine was shared — 85 % CPU busy with other work — so the figures are a
reading, not the budget's five-round median):

| window | median |
|---|---|
| `default` | 25.20 ms |
| `two-lists` | 25.70 ms |
| `one-of-two` | 29.46 ms |
| `section-notes` | 29.36 ms |
| `source` | 15.93 ms |
| `far-notes` | 24.92 ms |

Two of the eight windows the budget names could not be typed in at all on this
tree, because the bench cannot arrange them any more (both are defects in the
report of this work, not measurements): `section` (the pane menu's narrow row
appears only for source boxes since #351) and `note` (the "this note" picker
finds no note when no engine holds the note index, so its second stage never
opens).

### What closed nothing, and why

The draft said a ruling that is met "would close item 6 and the *Debt* line for
#238 as not owed". **It is not met, so nothing is closed by it.** Item 6 (fewer
replaced ranges in the body's box) stays open and is now the largest cost left
on the typing path; the *Debt* line for #238 stays open. The numbers below say
where the remaining time is.

### What the branch fixed (each in its own commit)

- **One scan per text.** With no engine behind the page (a static build) no
  scan was ever installed, so every keystroke fell to the windowed rescan; and
  the scan mirror carried the same edit the drawing's state field had already
  carried, installed a second scan of one text, and broke the lineage the next
  drawing needs — every keystroke then drew the whole sefer again (44 ms of
  the 78–121 ms).
- **The note numbering is carried, not walked.** `drawStretch` walked every
  node of the sefer to number the one paragraph it was drawing; the numbering
  is now sorted positions per family, spliced with the scan.
- **An unreachable server is not asked whole-document questions on every
  keystroke.** The structure, tag and word questions carry the whole text and
  are asked per keystroke; with no engine each one encoded the 634 KB document
  and posted it (114 requests and 112 MB of JSON in 200 keystrokes). A failed
  request (or a 404) now holds the next one off for a wait, and a probe in
  flight blocks the next probe — a hanging request had been re-issued every
  keystroke before it failed (`section-notes` read 62–74 ms before that).
- **A moved node no longer allocates a closure per node.**

### What is left, largest first (profile of a keystroke, quiet box)

1. **CodeMirror walks the whole drawing twice per keystroke** — its height
   oracle and its changed-decoration comparison, about 44 % of what is left.
   The drawing is about 31,000 decorations at 634 KB; 24,000 of them are
   replace decorations, and a range set chunk that holds a replace decoration
   is never treated as shared by CodeMirror's comparison, so both walks visit
   every decoration in the tail. This is item 6 of the plan (shape 3: a box
   pays for what it holds). Cutting it means fewer replaced ranges or
   viewport-only decorations; the latter changes how hidden markup is drawn and
   wants the ruling item 6 asks for.
2. **The scan splice** — moving every node after the edit (about 7,700 in a
   mid-document keystroke at 634 KB), re-containing the moved forest, and
   finding the edit.
3. **The other view plugins** — tag dimming (one pass over the frames per
   scan), per-line direction, the fold gutter.
4. **The selection update and the collector.**

## Keeping it honest

The fences that keep the typing path from regressing are the call-count ones
already in the fast suite (`drawcost.test.mjs`: no keystroke draws the sefer;
`scanincremental.test.mjs`: facts touched per keystroke, the mirror keeps one
scan per text; `services.test.mjs`: an unreachable server is not asked again
inside the wait). The budget itself is measured with the bench and not in CI:
`test/budget.test.mjs` only holds this record and the bench together — every
window the bench types in must be a window this record names, so adding a
window to the bench fails a fast test until the budget record is updated for
it.
