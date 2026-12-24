# Task: every UAT complaint is either fixed and watched, or tracked

You work in ~/.cache/ksav-crew/w-uat, a git worktree of Ksav on branch work/ds10-uat.

A footnote complaint from the owner's acceptance test was never filed as an issue (now #480, being
fixed by someone else in ~/.cache/ksav-crew/w-notes; do not work on it). The owner wants to know what else slipped,
and reminds us that Ksav has an extensive set of checks that found many issues the day they were
written (see TEST-PLAN.md, TEST-STAGES.md, ksav/app/test/rules/, tools/gate.mjs; #365-#372).

1. Go through EVERY line of UAT.org and UAT.ksav. For each complaint record: the check that watches
   it (or none), the issue that tracks it (or none; the text of all issues is in ~/.cache/ksav-crew/pi/all-issues.json),
   and whether it happens today. Verify by running: a check that exists, or a short headless-browser
   reproduction. A closed issue is not proof. uat.mjs and uatlive.mjs are a starting point; check that
   their claims of "covered" are true and that each check can fail.
2. Run the existing finding checks (the rule checks, random-action and generated-document checks,
   mutants as far as practical) on this tree and list every failure.
3. Do not fix product code here. Add or strengthen checks for complaints nobody watches, one commit each.
4. You cannot use gh. Write each missing issue (title, then body: what happens, what should happen, how
   to reproduce) as a section of ~/.cache/ksav-crew/pi/uat-issues.md, so they can be filed.

You MAY run npm, node, the dev server, headless Chromium
(KSAV_CHROMIUM=/nix/store/b3zmxxdfbv1q13fy1vkgxaszmnkwkf0z-chromium-151.0.7922.137/bin/chromium)
and cargo builds. Wait while another cargo or ld process is running or less than 3G is free; cargo uses
CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=~/.cache/ksav-crew/target nice. Stop if disk free < 20G.
Stop only processes you started, by their pid.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- Report to ~/.cache/ksav-crew/pi/uat-report.md (a table: complaint, check, issue, happens today; then the failures).
