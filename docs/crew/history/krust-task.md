# Task krust: make the merged engine green

Work only in ~/.cache/ksav-crew/w-kint (branch work/kint). You MAY run cargo; you are the only one. The full run is in ~/.cache/ksav-crew/gate-kint/test.log: 22 failing Rust tests (1785 pass). The merged branches were written without ever building, so each failure is either a real product bug (fix the product) or a test that is wrong (fix the test, and say why in the commit). Never delete or weaken a test to get green. tests/facts.rs means committed generated files are stale: regenerate them with the repo's own tool.

Build like this, always: cd ksav/engine; export PATH=$PATH:/nix/store/046k2nb63mdrjza2igyv9dzg5mlbmjv4-lld-21.1.8/bin CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_TARGET_DIR=~/.cache/ksav-crew/w-kmerge/ksav/engine/target; flock ~/.cache/ksav-crew/build.lock cargo test -j 4 ...
Run only the test you are fixing (--lib name, or --test file). Commit EACH fix by path as soon as it passes, so nothing is lost if you run out of time. At the end: cargo fmt, cargo clippy --all-targets -- -D warnings, cargo test --no-fail-fast, and commit. Do not edit ksav/app sources or tests (someone else is); generated fixture files are the exception. Never push, gh, web, subagents, bare git stash, pkill or cargo clean.

Write your report to ~/.cache/ksav-crew/pi/krust-report.md

## Restarted
A connection drop cut off an earlier run of this task. Any uncommitted changes in this worktree are yours from that run: read `git status` and `git diff`, then continue from them. Commit each fix as soon as it passes; do not hold them to the end.
