# Task: merge plan step 1 - one source tree

Repo (your cwd): ~/sefer-merge, branch `merge`. It holds Ksav at the root (ksav/...), Girsa in girsa/, the shared crates in sefer-crates/, all with history. Read decisions/2026-12-22-merge-plan.md (if absent: ~/ksav/decisions/2026-12-22-merge-plan.md) sections 1 and 2; do ONLY section 1.

1. Both Ksav and Girsa depend on sefer-crates by PATH (../../sefer-crates/crates/..., as fits), not by git URL + pinned rev. They pinned different revs (Ksav 826ec5ad, Girsa 7d64cba) and sefer-crates/ is newer than both: adapt the callers to the current crates; do not change crate behaviour to suit a stale caller without saying so in the report. Update both Cargo.lock files and anything that asserts a pinned rev (tests, tools, flake.nix, deny.toml, docs that would now be false).
2. One root CI: .github/workflows/ci.yml runs Ksav's jobs, Girsa's jobs and sefer-crates' jobs, each in its own working directory. Delete the nested girsa/.github and sefer-crates/.github workflows. Keep every job and check that exists today; list them before and after in the report. Root deploy.yml/release.yml stay as they are unless a path breaks.
3. Anything in Girsa or sefer-crates that assumed it was the repository root (git rev-parse --show-toplevel, relative paths, hooks, tools scripts) must work from its subdirectory.

Gate: both suites pass. Girsa: see girsa/HANDOFF.md (nix develop + tools/verify.mjs). Ksav: cargo fmt --check, cargo clippy --all-targets -- -D warnings, cargo test (in ksav/engine), npx tsc --noEmit and node test/run.mjs (in ksav/app; symlink node_modules from ~/ksav/ksav/app/node_modules if missing, do not commit it). sefer-crates: fmt, clippy, test.

Rules: only this repo. Write all code before building. CARGO_TARGET_DIR=~/.cache/ksav-crew/target-merge CARGO_BUILD_JOBS=2 nice; never cargo clean or pkill; PATH=~/.cache/ksav-crew/texlive/bin:$PATH. Small commits. NEVER push, never use gh, the web or subagents. Any UI change: stop and write it in the report instead.
Report to ~/.cache/ksav-crew/pi/merge1b-report.md (FIXED|PARTIAL|GAVE-UP, commits, what ran, what is left), then create ~/.cache/ksav-crew/pi/merge1b-done.

NOTE: a previous run made commits 6ae6655a, 15daa1b6, 27be2724 (tree clean), then died when the disk filled, before running the gate or writing a report. Do not redo that work: review it, run the gate, fix, report. Set CARGO_INCREMENTAL=0. Check df before each build and stop if under 20G free.

## Restart note
The computer restarted while this task was running. Uncommitted changes and recent commits in your tree are your own earlier work: read git status and git log, keep what is good and continue. /tmp was cleared, so put temporary files and build output under ~/.cache/ksav-crew (Girsa builds: ~/.cache/ksav-crew/target-girsa).

## Restart note (23 Dec)
Your previous run hit its time limit, mostly waiting on builds. Its commits and edits are yours: read git log and git status and continue.
A cargo process it started may still be running (check ps) - read its log rather than starting a duplicate.
Start every new cargo build/test/clippy as `flock ~/.cache/ksav-crew/build.lock <command>`, so builds run one at a time (11G of RAM).
Write the report early and keep updating it; create the done file as your last step.
