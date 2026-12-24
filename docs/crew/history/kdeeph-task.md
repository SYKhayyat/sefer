# Task kdeeph (repo: this worktree, Ksav under ksav/)

Issue #484, headings part. The owner ruled: nesting is unlimited everywhere, in the document and the UI. Today headings are capped at 9 (app/src/spans.ts MAX_LEVEL, engine/src/docmodel.rs, engine/src/linked.rs, and what ksav.typ and the LaTeX and ConTeXt emitters do past their own level names). Remove the cap: parse, promote/demote, set-level, outline, numbering, styles, linked or transferred headings and every engine's output must work at any depth. Menus and command lists that enumerate levels may keep listing the first nine, but nothing may refuse, clamp or silently flatten a deeper level. Where a TeX engine or Typst has a finite number of built-in levels, define the deeper ones rather than clamping. Write tests at depth 10, 12 and 30.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

Write your report to ~/.cache/ksav-crew/pi/kdeeph-report.md
