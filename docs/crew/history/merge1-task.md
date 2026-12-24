# Task: merge plan step 1 - one source tree

Repo (your cwd): ~/sefer-merge, branch `merge`. It holds Ksav at the root (ksav/...), Girsa in girsa/, the shared crates in sefer-crates/, all with history. Read decisions/2026-12-22-merge-plan.md (if absent: ~/ksav/decisions/2026-12-22-merge-plan.md) sections 1 and 2; do ONLY section 1.

1. Both Ksav and Girsa depend on sefer-crates by PATH (../../sefer-crates/crates/..., as fits), not by git URL + pinned rev. They pinned different revs (Ksav 826ec5ad, Girsa 7d64cba) and sefer-crates/ is newer than both: adapt the callers to the current crates; do not change crate behaviour to suit a stale caller without saying so in the report. Update both Cargo.lock files and anything that asserts a pinned rev (tests, tools, flake.nix, deny.toml, docs that would now be false).
2. One root CI: .github/workflows/ci.yml runs Ksav's jobs, Girsa's jobs and sefer-crates' jobs, each in its own working directory. Delete the nested girsa/.github and sefer-crates/.github workflows. Keep every job and check that exists today; list them before and after in the report. Root deploy.yml/release.yml stay as they are unless a path breaks.
3. Anything in Girsa or sefer-crates that assumed it was the repository root (git rev-parse --show-toplevel, relative paths, hooks, tools scripts) must work from its subdirectory.

Gate: both suites pass. Girsa: see girsa/HANDOFF.md (nix develop + tools/verify.mjs). Ksav: cargo fmt --check, cargo clippy --all-targets -- -D warnings, cargo test (in ksav/engine), npx tsc --noEmit and node test/run.mjs (in ksav/app; symlink node_modules from ~/ksav/ksav/app/node_modules if missing, do not commit it). sefer-crates: fmt, clippy, test.

Rules: only this repo. Write all code before building. CARGO_TARGET_DIR=/tmp/claude-1000/s/168637437387/scratchpad/target-merge CARGO_BUILD_JOBS=2 nice; never cargo clean or pkill; PATH=/tmp/texlive-result/bin:$PATH. Small commits. NEVER push, never use gh, the web or subagents. Any UI change: stop and write it in the report instead.
Report to ~/.cache/ksav-crew/pi/merge1-report.md (FIXED|PARTIAL|GAVE-UP, commits, what ran, what is left), then create ~/.cache/ksav-crew/pi/merge1-done.
