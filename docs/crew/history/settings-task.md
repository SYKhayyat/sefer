# Task: Ksav #314, the parts that change no UI
Cwd: ~/.cache/ksav-crew/w-settings, branch work/ds14-settings. (1) `SettingsWiring` and `ValueOf` are each defined twice (settings.ts and settingsdrawer.ts): keep one in settings.ts and import it; fix any drift between them. (2) The pane split tree stays (no behaviour or UI change); say in ksav/FRONTENDS.md why it is kept (Emacs-like windows are a stated want, #138), and remove only pane code that nothing reaches, with proof.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).
- Report to ~/.cache/ksav-crew/pi/settings-report.md, then create ~/.cache/ksav-crew/pi/settings-done.
