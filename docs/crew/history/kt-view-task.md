# Fix the view and layout test failures

Worktree: ~/.cache/ksav-crew/w-kt-view (branch work/kt-view). Work only there, in ksav/app.

The batch merge was never run; the node suite now has failures. The full log is ~/.cache/ksav-crew/pi/knode.log. Yours are these test files: layouts modeline language panelede splitterdrag contextualtabs tagselect saying macros

For each failure decide which is wrong: the code (behaviour lost or broken by a merge or a later commit) or the test (left stale by a deliberate change, e.g. #442/#443/#444 moved headings, notes and editing rules into the engine, so a node test must install or stub the engine's answer, see test/noterows.mjs and test/fakeedits.mjs). Prove it from git log before changing a test. Never weaken or delete an assertion to get green; a file that asserts nothing is a failure too. 

You MAY run your own files only: `node test/run.mjs <name> ...`. No cargo, no builds, no full suite, no browser. Commit each step (never add node_modules or src/lexpkg). Never push, gh, web or subagents. Never bare git stash, pkill or killall. No new buttons or screens: list UI needed in your report.

- Report to ~/.cache/ksav-crew/pi/kt-view-report.md (real bugs found first); when finished, create ~/.cache/ksav-crew/pi/kt-view-done.
