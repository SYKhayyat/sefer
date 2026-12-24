# Task: regular / semantic / hybrid search (Girsa #19), engine layer
Cwd: ~/.cache/ksav-crew/w-gsearch, branch merge-search. Issue: ~/.cache/ksav-crew/pi/gsearch-issues.md. Owner's decision: every search lets the user pick regular, semantic or hybrid; hybrid shows the two result groups separately, never blended. Semantic-only results must never pass as lexical, and the answer states its coverage and why it fell back. Build on what exists; download no model.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).
- Other tasks are editing sefer-crates and Girsa's Source Packet code (#64): stay out of those.
- Report to ~/.cache/ksav-crew/pi/gsearch-report.md (per item DONE|PARTIAL|SKIPPED, commit, what is unsure to compile, decisions for the owner), then create ~/.cache/ksav-crew/pi/gsearch-done.
