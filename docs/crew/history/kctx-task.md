# Task: ConTeXt parallel texts that break across pages and carry footnotes

Work only in ~/.cache/ksav-crew/w-kctx (branch work/kctx). Read ~/.cache/ksav-crew/pi/keng2-report.md, "Findings not fixed" 1 and 2.

1. model/context.rs emits one \startksavpair (defineparagraphs, model/ksav-env.tex) per chunk. That is one box: it cannot break across a page and a note inside it may be lost. Confirm with a small TeX probe (TeX is at ~/.cache/ksav-crew/texlive; see how spike/backends/survey does it — running context on a small probe file is allowed here, cargo is not). Then find the native ConTeXt construct that breaks across pages and keeps footnotes at the page foot with the two texts in step (read the ConTeXt sources in the TeX tree: streams/columnsets/page columns), probe it, and implement it in the writer with tests. If none works, keep all text, make the capability sentence state the limit truthfully, and regenerate ksav/engine/facts.gen.json and app/src/engine.gen.ts only if that can be done without a cargo build; otherwise list it for the build pass.
2. Then finding 2: the stream scan should read a channel declaration for the names stream commands write into, so such a body is no longer kept whole as Raw. Keep the pinned reserve tests consistent.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/kctx-report.md; when finished, create ~/.cache/ksav-crew/pi/kctx-done.
