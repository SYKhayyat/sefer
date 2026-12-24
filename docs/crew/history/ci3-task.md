In the worktree /tmp/claude-1000/s/843171278020/scratchpad/night (work only there, ksav/engine), clippy fails with -D warnings: src/noteindex.rs `walk` (line ~652) and `call` (~749) have too many arguments (8/7). Group the accumulators (found, defs, walked, errors) into one struct passed as &mut; no #[allow]. Then `cargo fmt`.
Check once: export CARGO_TARGET_DIR=/tmp/claude-1000/s/843171278020/scratchpad/target CARGO_BUILD_JOBS=2; nice cargo clippy --all-targets -- -D warnings ; nice cargo test --lib noteindex ; cargo fmt --check.
One commit "refactor(noteindex): one accumulator for the walk (#320)". Never push, no gh, no web, no subagents.
When done create ~/.cache/ksav-crew/pi/ci3-done containing "ok".
