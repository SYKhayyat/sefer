# Task: the rest of the gfix findings (no new UI or wording)

Work only in ~/.cache/ksav-crew/w-gfix (branch work/gfix). Read ~/.cache/ksav-crew/pi/gfix-report.md. One commit each, with a test.

1. Sefer names must follow the window's language everywhere the window shows them: search facets (girsa-search facets::Catalogue, SeferTotal), the OCR gap list (girsa-app reading::gap_over), and Covered.title from girsa-nearby. Thread the language or look up at the command layer, whichever is smaller.
2. Find (inside::find, where_marked) cannot match a phrase across <br> because Shown counts a break as 0 characters. Search over text where a break is a space and map hits back to Shown offsets, so highlights and corrections do not move.
3. girsa-corpus lexicon::without_markup and import/otzaria::strip_tags glue words across <br>: a break becomes a space.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/gfix2-report.md; when finished, create ~/.cache/ksav-crew/pi/gfix2-done.
