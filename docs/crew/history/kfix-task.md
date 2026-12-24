# Task kfix: make the combined branch pass its checks

Work only in ~/.cache/ksav-crew/w-kint (branch work/kint). Commit per fix, by path. Results of the full check are in
~/.cache/ksav-crew/gate-kint/ (test.log, node.log, status).
Failing: cargo tests in tests/berech.rs, tests/context.rs, tests/latex.rs (golden files), tests/model.rs (5: written from the model
must give the same pages / same text); node test/run.mjs stops at once because src/engine.gen.ts is stale (run node tools/emit-engine.mjs,
and check the other generated files too).
For each failure decide whether the code is wrong or the expected output is stale. Do NOT regenerate a golden file or weaken a test
without reading the diff and being sure the new output is right; a real regression gets fixed in the code.

You are the only one allowed to build here. Always run cargo like this (other sessions share the lock, so it may wait):
  export PATH=$PATH:/nix/store/046k2nb63mdrjza2igyv9dzg5mlbmjv4-lld-21.1.8/bin
  flock ~/.cache/ksav-crew/build.lock env CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 \
    CARGO_TARGET_DIR=~/.cache/ksav-crew/w-kmerge/ksav/engine/target cargo test -j 2 --test model
Run only the test files you touch; when they all pass, run clippy --all-targets -- -D warnings, then the whole
cargo test --no-fail-fast once, then in ksav/app: npm run build:lex, npx tsc --noEmit, npx eslint src, and
KSAV_CHROMIUM=/etc/profiles/per-user/shaul/bin/google-chrome node test/run.mjs. Fix what these find.
Never push, gh, web, subagents, bare git stash or pkill.
Report to ~/.cache/ksav-crew/pi/kfix-report.md (per failure: cause, and whether code or expectation changed).
