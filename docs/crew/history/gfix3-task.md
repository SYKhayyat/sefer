# Concordance across <br>, and the same bug elsewhere (Girsa)

Work in ~/.cache/ksav-crew/w-gfix (branch work/gfix). Read ~/.cache/ksav-crew/pi/gfix2-report.md, "Found along the way".
1. inside::said (concordance) tokenizes Shown::text(), so words either side of a <br> are one token.
   Tokenize Shown::spaced() and map offsets back, as find does.
2. Then look for every other place that tokenizes, counts, indexes or copies drawn text or strips
   tags by hand (search indexing, word counts, export, quoting, links) and has the same <br> glue.
   Fix each with a test.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/gfix3-report.md; when finished, create ~/.cache/ksav-crew/pi/gfix3-done.

## Resume
The machine crashed and your process died. Your commits and any uncommitted changes are still in the worktree: look at git log and git status first, continue from there, do not redo finished work. (Ksav review tasks: your branch was fast-forwarded to the latest work/kmerge, which now includes the merged editing services.)
