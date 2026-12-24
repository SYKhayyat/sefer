# Task: prototype a small in-editor Rust scanner (ksav #443; owner approved a prototype)
Cwd: ~/.cache/ksav-crew/w-scan, branch work/ds5-scan. Read ~/.cache/ksav-crew/pi/scan-report.md first: the TypeScript scanner in ksav/app/src/spans.ts survives only because synchronous callers (noteFor, mode.ts, deferred.scan, plaintext, ...) cannot await the engine.
Goal: compile ONLY the engine's lexer/scanner (no typst, no server) to a small WASM module the editor loads at startup on the main thread and calls synchronously. The same Rust source must serve the engine and this module (a feature or a small crate that the engine depends on; never a second copy of the lexer).
1. Make the module and a loader; switch one or two synchronous callers as a proof. Do not delete the TS scanner yet.
2. Measure: module size (raw and gzip), load/instantiate time, scan time for a snippet and for a sefer-size document versus the TS scanner (node is fine). Also say whether the desktop (Tauri) CSP allows it, and how tests would load it.
3. Recommend go or no-go.
Writing comes first; build only what the measurement needs. Before building: wait while another cargo/ld runs or under 3G RAM free; check df -h / and stop if under 20G. Use CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=~/.cache/ksav-crew/target nice. Never cargo clean or pkill. See how the existing wasm engine is built (app/src/wasm-worker.ts and its build script) before choosing tools; do not download new toolchains, and report if one is missing.
One commit per step. Never push, gh, web or subagents. No UI changes. Never bare git stash.
Report to ~/.cache/ksav-crew/pi/wasmlex-report.md, then create ~/.cache/ksav-crew/pi/wasmlex-done.

## Restart note
The computer restarted while this task was running. Uncommitted changes and recent commits in your tree are your own earlier work: read git status and git log, keep what is good and continue. /tmp was cleared, so put temporary files and build output under ~/.cache/ksav-crew (Girsa builds: ~/.cache/ksav-crew/target-girsa).
