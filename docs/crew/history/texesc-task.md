# Task: one escaped writer for both TeX backends (GitHub issue #329)

You work in ~/.cache/ksav-crew/w-texesc, a git worktree of Ksav on branch work/ds9-texesc.

Issue #329: both TeX writers (LaTeX and ConTeXt, under ksav/engine/src) build output by hand in
dozens of places, so escaping is a convention that a new field can forget. A `tex!` writer that
escapes already exists (see commits "#370"/"#329" in git log). Move every hand-built output site
that carries document or setting data through that writer (or a small extension of it), so an
unescaped string cannot be emitted without an explicit, named "this is already TeX" type.

- First list the sites (file:line), then convert them family by family, one commit per family.
- Output must stay byte-identical except where the old code failed to escape; name each such case
  in the report and add a test for it.
- Add one fence that fails if a new raw `format!`/`push_str` of data appears in the writers, if it
  can be done honestly; if not, say why.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/texesc-report.md (what changed, commits, what is unbuilt, what is unsure).
