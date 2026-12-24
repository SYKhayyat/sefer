# Task: Girsa #45, #47, #46 (quoted sources as live refs, parallels relation, commentators register): the data and engine layers only
Cwd: ~/.cache/ksav-crew/w-grefs, branch merge-grefs. The repo holds girsa/, ksav/ and sefer-crates/; this task is Girsa. Issues with comments: ~/.cache/ksav-crew/pi/grefs-issues.md.
First check what already exists; skip what is done. Implement the parts that need no owner decision and no new network-fetched data; never invent library content, biographies or attributions (schema, loader and tests with clearly fake fixtures only, where real data is missing). List what needs real data or a decision.
Another task (branch merge-bugs) is editing sefer-crates and Girsa's Source Packet code (#64); stay out of that.

## Rules (writer-only task)
- Work only in this worktree. You write code now; builds are done later in one batch by someone else. Do NOT run cargo build/check/clippy/test, npm test, tsc, or any compile. 'cargo fmt' and grep/reading are fine. Read the real types and signatures before using them, since nothing will catch a mistake for you until later.
- Write tests alongside the code (unrun is fine; say so).
- One commit per issue or per step. Never push, never gh, web or subagents. Never bare git stash. Never pkill or cargo clean.
- Do not change the user interface (new buttons, panels, layout): describe the UI change needed in the report instead.
- Report to ~/.cache/ksav-crew/pi/grefs-report.md: per item DONE|PARTIAL|SKIPPED, commit, what is left, anything you are unsure compiles, UI changes needed, decisions the owner must make. Then create ~/.cache/ksav-crew/pi/grefs-done.
