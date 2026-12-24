# xcheck: make sure the new .docx, ODT and EPUB exports would really open
Worktree: ~/.cache/ksav-crew/w-xcheck, branch work/xcheck (from work/kmerge). The export writers were written and never run or opened in any program. Audit them against the OOXML, ODF and EPUB 3 specs (zip entry order and mimetype storage, content types, relationships, namespaces, XML escaping and illegal characters, footnote parts, RTL/bidi properties for Hebrew, OPF/nav). Fix what a strict reader would reject or render wrong, with tests. Also write a script test/rules/exportopen.mjs that, if libreoffice or epubcheck exist on PATH, validates sample output, and skips loudly otherwise. No UI changes.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/xcheck-report.md; when finished, create ~/.cache/ksav-crew/pi/xcheck-done.

## Resume
The machine crashed and your process died. Your commits and any uncommitted changes are still in the worktree: look at git log and git status first, continue from there, do not redo finished work. (Ksav review tasks: your branch was fast-forwarded to the latest work/kmerge, which now includes the merged editing services.)
