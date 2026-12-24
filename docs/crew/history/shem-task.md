# Task: replace shemos when printing/exporting (Ksav #44, the part not yet built)
Cwd: ~/.cache/ksav-crew/w-shem, branch work/ds6-shem. See ~/.cache/ksav-crew/pi/features-report.md (#44) and commit 184a97f1 (print_export) for what exists (nikud/taamim stripping).
Owner's decision: (1) built-in rules the writer switches on one by one, so the writer never has to type a shem: Havayah (default replacement ה׳), Adnus, the Elokim forms (default: ה replaced by ק), Shakai, Tzevakos; each rule's replacement is changeable. Ambiguous words such as אל are never touched by a built-in rule. (2) As an add-on, the writer's own replace table: "this becomes that".
Applies to print/export output only, never to the saved document. Must work with and without nikud/taamim and with attached prefixes (ו, ל, ב, מ, ש, כ, ה); list in tests what must NOT change (e.g. אלהים אחרים is a judgement call: report it, do not guess). Off by default. Engine and data layer only; describe the controls in the report.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).
- Report to ~/.cache/ksav-crew/pi/shem-report.md (per item DONE|PARTIAL|SKIPPED, commit, what is unsure to compile, decisions for the owner), then create ~/.cache/ksav-crew/pi/shem-done.
