# kexport3: hunt lost or wrong content in exports (docx, HTML, Org, Markdown, plain text)
Worktree: ~/.cache/ksav-crew/w-kexport3, branch work/kexport3. The owner wants export to the normal formats to be complete. For each exporter in the engine, check every construct the language has (all note streams, notes on notes, parallel texts, headings, tables, lists, Hebrew/nikud, bidi mixed runs) and find what is silently dropped or garbled. Read pi/kexport-report.md and pi/ds14-docxout-report.md in ~/.cache/ksav-crew/pi first so you do not repeat them. A failing test and a fix per bug; where a format cannot carry something, keep the text and warn.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/kexport3-report.md; when finished, create ~/.cache/ksav-crew/pi/kexport3-done.
