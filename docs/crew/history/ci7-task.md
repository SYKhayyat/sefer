# Task: make this branch green (CI + local gate)

Cwd: ~/.cache/ksav-crew/w-ruled, branch work/ds4-ruled, based on work/overnight b6e44178. One commit per cause. Never push, never gh, web or subagents.

A. CI failed on the base (log: ~/.cache/ksav-crew/pi/ci7-ci.log):
 1. enginefacts.test.mjs: "the panel offers exactly what the engine accepts per headings" and "per lists" (#69 added keys). Find which side is wrong: a key a writer can set should be offered in the panel (en+he labels); one that makes no sense there should be excluded with a stated reason. Do not just weaken the test.
 2. test/rules/typfile.mjs: prelude is 538953 bytes, budget 534000. First cut anything wasteful that #69/#277 added to engine/typst/ksav.typ; then raise PRELUDE only as far as needed, with a comment saying why.
 3. test/rules/marksprint.mjs: template kesubah, bold words בן, בת, והכל print upright or not at all. A real printing regression: find the cause and fix it. Do NOT list it in expected.mjs.
B. Local gate on this branch failed (summary: ~/.cache/ksav-crew/pi/ci7-gate.txt): cargo fmt --check; clippy (3 errors); cargo test --test fuzz (find the real cause); --test product_words (cargo run --example emit-product-words); node test/run.mjs documentation (8 failures, stale counts/claims in docs).

Gate (from ksav/; all must pass): in engine: cargo fmt --check, cargo clippy --all-targets -- -D warnings, cargo test --no-fail-fast, cargo build --release (IMPORTANT: typfile and marksprint use the release binary; a stale one hides failures). In app: npm run fixtures; node tools/emit-emacs.mjs (git status must stay clean); npx tsc --noEmit; npx eslint src; node test/run.mjs (the whole suite, not filtered); node test/rules/typfile.mjs; node test/rules/marksprint.mjs; then node tools/gate.mjs editor --require if the tools are there.

Env: export CARGO_TARGET_DIR=~/.cache/ksav-crew/target CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_PROFILE_RELEASE_LTO=false PATH=~/.cache/ksav-crew/texlive/bin:$PATH KSAV_CHROMIUM=/nix/store/b3zmxxdfbv1q13fy1vkgxaszmnkwkf0z-chromium-151.0.7922.137/bin/chromium ; use nice. Write all code before building. Wait while another cargo/ld runs or under 3G RAM free. Check df -h / before builds; stop and report if under 20G. Never cargo clean or pkill.
Report to ~/.cache/ksav-crew/pi/ci7-report.md (per item FIXED|PARTIAL|GAVE-UP, cause, commit, what ran with counts), then create ~/.cache/ksav-crew/pi/ci7-done.

## Restart note
The computer restarted while this task was running. Uncommitted changes and recent commits in your tree are your own earlier work: read git status and git log, keep what is good and continue. /tmp was cleared, so put temporary files and build output under ~/.cache/ksav-crew (Girsa builds: ~/.cache/ksav-crew/target-girsa).

## Restart note (23 Dec)
Your previous run hit its time limit, mostly waiting on builds. Its commits and edits are yours: read git log and git status and continue.
A cargo process it started may still be running (check ps) - read its log rather than starting a duplicate.
Start every new cargo build/test/clippy as `flock ~/.cache/ksav-crew/build.lock <command>`, so builds run one at a time (11G of RAM).
Write the report early and keep updating it; create the done file as your last step.
