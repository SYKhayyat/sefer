# Task: a converter that fills Girsa's existing dictionaries (SYKhayyat/girsa #22 items 1-2)

Work in this worktree (branch work/gdict). The lookup ALREADY EXISTS: MCP tools
`aramaic` and `rashei_tevot`, `girsa/crates/girsa-corpus/src/dictionary/` (commit
fa1d096e). Do not build another, and do not add prefix or near-spelling matching:
the tools deliberately try no nearer spelling. No dictionary ships or can be
produced today. Write only that missing piece:

- A converter from the OpenScriptures BDB XML at ~/.cache/ksav-crew/data-bdb/BrownDriverBriggs.xml to the shelf's existing
  `aramaic.json` format (read the loader for the format). Take the Aramaic entries
  only. Each entry's `source` carries: Brown-Driver-Briggs (public domain), XML
  CC BY 4.0, "Open Scriptures Hebrew Bible Project". Read the XML as data only.
  Do not commit the whole file; a few entries as a fixture is fine.
- Expose it the way the repo exposes its other importers. No UI.
- A test that the converted file is answered by the existing lookup.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/gdict-report.md; when finished, create ~/.cache/ksav-crew/pi/gdict-done.
