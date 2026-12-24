# keng3: each engine's own strengths, continued (LuaLaTeX reledmac/reledpar, ConTeXt, Typst)
Worktree: ~/.cache/ksav-crew/w-keng3, branch work/keng3. The owner wants engines not only to match but to use what only they can do: parallel texts, notes on notes, several critical-apparatus series, line numbering and line-keyed notes. Read pi/features-report.md, pi/engines-report.md, pi/keng2-report.md and pi/kctx-report.md in ~/.cache/ksav-crew/pi, find the biggest remaining gaps and implement them in the engine with tests. Where an engine cannot do something, keep the text and warn. TeX is at ~/.cache/ksav-crew/texlive for small probes, one at a time.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/keng3-report.md; when finished, create ~/.cache/ksav-crew/pi/keng3-done.
