# Task kfnwys

Work only in ~/.cache/ksav-crew/w-kfnwys (branch work/kfnwys).
The owner reports, repeatedly, in the writing view with footnotes: a note box that shows only the first line of a note and is not WYSIWYG, plus a base box that is WYSIWYG but still has part of the footnote's text at the bottom (Ksav #480). Earlier fixes exist; assume it still happens. Read the whole path (ksav/app/src: what hides note bodies in the main editor, how the notes box builds and sizes its editors, multi-line and nested and deferred notes, note bodies with blank lines, lists, tables, note boxes inside note boxes, and what happens before the engine's answer arrives or after it goes stale). Find every input or timing for which body text stays visible in the main box or the notes box shows markup or truncates. Fix the family. Extend ksav/app/test/rules/noteswriter.mjs and the node tests with each case. Do not add new UI controls.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

Write your report to ~/.cache/ksav-crew/pi/kfnwys-report.md
