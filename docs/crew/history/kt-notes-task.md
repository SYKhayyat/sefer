# Fix the notes-box test failures

Worktree: ~/.cache/ksav-crew/w-kt-notes (branch work/kt-notes). Work only there, in ksav/app.

The batch merge was never run; the node suite now has failures. The full log is ~/.cache/ksav-crew/pi/knode.log. Yours are these test files: drawcost notesboxcost notebox notesbox notesbox-writer narrowing notewriting notelangs

For each failure decide which is wrong: the code (behaviour lost or broken by a merge or a later commit) or the test (left stale by a deliberate change, e.g. #442/#443/#444 moved headings, notes and editing rules into the engine, so a node test must install or stub the engine's answer, see test/noterows.mjs and test/fakeedits.mjs). Prove it from git log before changing a test. Never weaken or delete an assertion to get green; a file that asserts nothing is a failure too. These cover the owner's top complaint (#480: the second editing box shows notes wrongly), so look hard for real bugs, especially in commits 783cd7e8 and 65c2383d (notes.ts carryIndex, ksav-lang.ts sameOutside).

You MAY run your own files only: `node test/run.mjs <name> ...`. No cargo, no builds, no full suite, no browser. Commit each step (never add node_modules or src/lexpkg). Never push, gh, web or subagents. Never bare git stash, pkill or killall. No new buttons or screens: list UI needed in your report.

- Report to ~/.cache/ksav-crew/pi/kt-notes-report.md (real bugs found first); when finished, create ~/.cache/ksav-crew/pi/kt-notes-done.
