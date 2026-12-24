# Task: sefer-crates #1-4 and Girsa #64

Cwd: ~/.cache/ksav-crew/w-crates, branch merge-bugs of the merged tree (ksav/, girsa/, sefer-crates/). Issues: ~/.cache/ksav-crew/pi/crates-issues.md. Check each against the code first (ALREADY-FIXED is a valid result). Crates are now path dependencies, so Girsa #64 is unblocked if it needs a crate change. One commit per issue, each with a test that fails without the fix. Another agent is committing CI/build fixes on branch `merge`: do not touch .github, root CI files or unrelated manifests. Any UI change: do not make it, describe it in the report.
Env: CARGO_TARGET_DIR=~/.cache/ksav-crew/target-merge CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 nice. Write all code before building; wait while another cargo/ld runs or under 3G RAM free; stop if df shows under 20G; never cargo clean or pkill. Gate: fmt --check, clippy -D warnings, cargo test in sefer-crates and in each dependent workspace you touched. NEVER push, no gh, web or subagents.
Report to ~/.cache/ksav-crew/pi/crates-report.md (per issue FIXED|ALREADY-FIXED|PARTIAL|GAVE-UP, commit, what ran), then create ~/.cache/ksav-crew/pi/crates-done.

## Restart note
The computer restarted while this task was running. Uncommitted changes and recent commits in your tree are your own earlier work: read git status and git log, keep what is good and continue. /tmp was cleared, so put temporary files and build output under ~/.cache/ksav-crew (Girsa builds: ~/.cache/ksav-crew/target-girsa).
