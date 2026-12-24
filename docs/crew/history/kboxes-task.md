# Task: one notes box per nesting level, without limit (GitHub #484)

Worktree: ~/.cache/ksav-crew/w-kboxes (app in ksav/app). Branch work/kboxes.

The owner has decided the design, so this UI change IS approved:
- The derived window has one notes box for EVERY nesting level that exists in the document, with no upper bound. Level 1 boxes stay as they are today (one per series). Level 2 gets its own box, level 3 its own, and so on.
- Each deeper box follows the box of the level above it: its link leader is that box (mode "scroll"), not the body. So the caret moving in level 2 moves level 3.
- Jumping to a note at depth N (app/src/notenav.ts opens `{part:"notes", depth:2}` for any sub-note) opens or uses the box for depth N.
- When a new, deeper level appears or the last note of a level goes, the derived window follows. A window the writer saved by hand is not rewritten.

Start at app/src/layouts.ts (LayoutFacts.nested is a boolean; it has to carry the depths), app/src/views.ts (Scope.depth, links: check that a box can follow a non-body leader and that chains work, including "under"/"caret" scope so level 3 shows the notes of the level-2 note in view), app/src/notenav.ts and app/src/panes.ts. Do not add a cap anywhere; do not list levels by name. Many levels must still leave a usable window (think about how the sizes divide, and say in the report what happens at 8 levels).

Tests: layouts, notenav and the nested-box case in test/rules/noteswriter.mjs, with 4 levels.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Check what the tree already has, do not redo it. Commit each step. The UI described above is approved; nothing beyond it.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No UI changes beyond the ones above: describe any other in the report.

- Report to ~/.cache/ksav-crew/pi/kboxes-report.md (what changed, commits, what is unbuilt, what is unsure).
