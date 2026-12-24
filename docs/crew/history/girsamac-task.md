# Task: fix Girsa's red macOS CI

Worktree (your cwd): ~/.cache/ksav-crew/w-girsa-mac  (repo SYKhayyat/girsa, branch work/macos-unpack).

CI on main fails only on macOS, in one test:
  crates/girsa-app/tests/an_update_that_stopped_says_so_and_the_shelf_still_reads.rs:561
  an_unpacking_that_fails_leaves_the_library_that_was_there
  -> "an archive that would not unpack to the end was taken"
It passes on Linux. The full macOS job log is at /tmp/claude-1000/s/168637437387/scratchpad/girsa-mac.log (grep it, do not cat it).

Root-cause it: an incomplete/corrupt archive being accepted can destroy a user's library, so fix the product code that accepts it (most likely the fetch/unpack script or tool the test drives, and a macOS tool behaving differently: bsdtar, BSD unzip, bash 3.2, /var symlink). Do not weaken or skip the test. You cannot run macOS here: reason from the log and the code, and say in the report what is proven and what is inferred. If you can emulate the macOS tool behaviour (bsdtar is obtainable via nix-shell -p libarchive) do so.

Rules: work only in this worktree. Do not build or test more than the one test if you must (CARGO_TARGET_DIR=/tmp/claude-1000/s/168637437387/scratchpad/target-girsa CARGO_BUILD_JOBS=2 nice; never cargo clean or pkill). One commit. Never push, never use gh, the web or subagents.
Report to ~/.cache/ksav-crew/pi/girsamac-report.md: FIXED|PARTIAL|GAVE-UP, root cause, commit, test run, what is left. Then create ~/.cache/ksav-crew/pi/girsamac-done.
