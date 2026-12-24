# Task: wire the real Word export into the app, then add ODT and EPUB (branch work/ds14-docxout, this worktree)
Read ~/.cache/ksav-crew/pi/docxout-report.md (its wiring steps and known gaps) first.
1. Export Word writes the real .docx through the new engine service; remove the HTML .doc path; label "Word (.docx)"; map the service's warnings to the status line; update both dictionaries and tests. Keep the clipboard copy-for-Word as an HTML paste and say so.
2. Then add ODT and EPUB export from the document model, same way, with menu entries following the existing ones and tests.
You may compile and test the crate (use the build lock). Commit each step. Report to ~/.cache/ksav-crew/pi/docxout2-report.md.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

## RESUME (the machine froze mid-run)
Step 1 is committed. The uncommitted files are your ODT/EPUB work in progress: finish it and commit. Do NOT run cargo now (memory is short); it is compiled in a later batch.
