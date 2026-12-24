# Task
Cwd: ~/.cache/ksav-crew/w-watch, branch work/ds11-watch. Two missing test watchers in Ksav (GitHub issues, you cannot read them; summary here):
- #483: UAT.ksav once ended with a shell heredoc footer (`EOF` and a command line) that printed into the acceptance PDF. It is fixed. Add a test that fails if UAT.ksav (and UAT.org) carry shell leftovers like that; prove it fails on the old text (git show the parent of the fix).
- #481: UAT row 28 (the installed desktop shortcut) has no test watching it. See UAT.org, test/rules/uat.mjs and pi report ~/.cache/ksav-crew/pi/uat-report.md. Add a watcher that checks what can be checked without installing on this machine, and say in the report what stays manual.
## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Running single node test files is allowed (node test/run.mjs <name>); symlink node_modules from ~/ksav/ksav/app and remove it after.
- Report to ~/.cache/ksav-crew/pi/watch-report.md, then create ~/.cache/ksav-crew/pi/watch-done.
