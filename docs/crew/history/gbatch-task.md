# Task: the batch build — combine finished Girsa branches and make them pass
Cwd: ~/.cache/ksav-crew/w-gbatch, branch merge-batch (from merge). Merge in merge-g21 (includes the USB updater), merge-g22 and merge-grefs. Their code was never compiled: build, fix, and run Girsa's own checks and tests (see the root CI workflow) until they pass. Reports: ~/.cache/ksav-crew/pi/{g21,usb,g22,grefs}-report.md. Do not weaken or delete tests to get green; say what fails and why.
Before each build: wait while another cargo/ld runs or under 3G RAM free; check df -h / and stop if under 20G. export CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=~/.cache/ksav-crew/target-girsa; use nice. Never cargo clean or pkill. Never push, gh, web or subagents. Never bare git stash. No UI changes.
Report to ~/.cache/ksav-crew/pi/gbatch-report.md (what ran with counts, what was fixed, what still fails), then create ~/.cache/ksav-crew/pi/gbatch-done.

## Restart note
The computer restarted while this task was running. Uncommitted changes and recent commits in your tree are your own earlier work: read git status and git log, keep what is good and continue. /tmp was cleared, so put temporary files and build output under ~/.cache/ksav-crew (Girsa builds: ~/.cache/ksav-crew/target-girsa).

## Restart note (23 Dec)
Your previous run hit its time limit, mostly waiting on builds. Its commits and edits are yours: read git log and git status and continue.
A cargo process it started may still be running (check ps) - read its log rather than starting a duplicate.
Start every new cargo build/test/clippy as `flock ~/.cache/ksav-crew/build.lock <command>`, so builds run one at a time (11G of RAM).
Write the report early and keep updating it; create the done file as your last step.
