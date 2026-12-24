# Task: fix the known-but-unfixed Girsa bugs (no new UI)

Work only in ~/.cache/ksav-crew/w-gfix (branch work/gfix). Commit each fix separately, with a test.

1. girsa/crates/girsa-app/src/display.rs: `display::plain` glues words across `<br>` (feeds sending::shown and contents::titled). A line break must become a space. Check every other tag-stripping function in the crate for the same fault.
2. commands/search.rs landing_row's `called` closure and commands/lane.rs lane_embed titles use work.he_title; use session.language.title_of(he, en) with slug fallback, as commands/questions.rs folders() now does. Grep for the same pattern elsewhere.
3. bookview.ts: the `saving` flag silently drops a second edit made while the first save is in flight. Queue it (latest value per field wins); change nothing visible.
4. tocview.show(): a failed contents fetch for a different sefer leaves the previous sefer's entries and daf box on screen. Clear them when the slug changes.
5. pane.ts load(): different ranges coalesce onto one in-flight promise and goToId retries only three times, so a jump can silently not land. Make the jump wait for the load it needs.

Do not invent user-facing wording or new UI; anything needing that goes under "UI needed" in the report.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/gfix-report.md; when finished, create ~/.cache/ksav-crew/pi/gfix-done.
