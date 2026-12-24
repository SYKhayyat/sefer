# Task: move the whole-document scan out of TypeScript into the Rust engine (ksav #238, #443; owner approved)
Cwd: ~/.cache/ksav-crew/w-scan, branch work/ds5-scan. Issues: ~/.cache/ksav-crew/pi/scan-issues.md. Measurement record: ~/.cache/ksav-crew/w-measure/ksav/decisions/2026-12-22-typing-path-measurement.md; prototype: ~/.cache/ksav-crew/w-measure/ksav/engine/examples/measure-typing-path.rs.
Decision: design (a). The editor sends only the changed part to the engine; a stateful scan service rescans a window and splices; the client applies the splice (the same way spans.ts does). A parity check proves incremental equals full scan.
Order: 1) the scan service plus client mirror, delete the TypeScript scanner it replaces. 2) Then the note index the same way (noteindex.rs Doc::answer / indexmirror.ts), returning changed rows only. Delete each TypeScript copy in the same commit that switches to the engine; never leave two answers.
Another task is at this moment editing scan.rs/services.rs/docs on branch work/ds4-ruled; keep edits to existing lines there small and put new code in new files so the merge is easy.

## Rules (writer-only task)
- Work only in this worktree. You write code now; builds are done later in one batch by someone else. Do NOT run cargo build/check/clippy/test, npm test, tsc, or any compile. 'cargo fmt' and grep/reading are fine. Read the real types and signatures before using them, since nothing will catch a mistake for you until later.
- Write tests alongside the code (unrun is fine; say so).
- One commit per issue or per step. Never push, never gh, web or subagents. Never bare git stash. Never pkill or cargo clean.
- Do not change the user interface (new buttons, panels, layout): describe the UI change needed in the report instead.
- Report to ~/.cache/ksav-crew/pi/scan-report.md: per item DONE|PARTIAL|SKIPPED, commit, what is left, anything you are unsure compiles, UI changes needed, decisions the owner must make. Then create ~/.cache/ksav-crew/pi/scan-done.
