#!/usr/bin/env bash
# gbatch2 cargo lane, one turn of build.lock. Logs under ~/.cache/ksav-crew/gb2-*.log
set -u
LOG=~/.cache/ksav-crew
export CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0
GIRSA=~/.cache/ksav-crew/w-gbatch/girsa
KSAV=~/.cache/ksav-crew/w-gbatch/ksav
ROOT=~/.cache/ksav-crew/w-gbatch
TG=~/.cache/ksav-crew/target-girsa

say() { echo "[$(date +%H:%M:%S)] $*" >> "$LOG/gb2-chain-status.log"; }

# If the build that is already waiting/finished did not succeed, stop before tests.
if ! grep -q '^BUILD_EXIT=0$' "$LOG/gb2-build.log" 2>/dev/null; then
  say "build log missing or not BUILD_EXIT=0; waiting for it"
fi

say "A girsa cargo test"
(cd "$GIRSA" && nice env CARGO_TARGET_DIR="$TG" cargo test --no-fail-fast > "$LOG/gb2-test.log" 2>&1; echo "TEST_EXIT=$?" >> "$LOG/gb2-test.log")
say "A done $(tail -1 "$LOG/gb2-test.log")"

say "B girsa cargo clippy"
(cd "$GIRSA" && nice env CARGO_TARGET_DIR="$TG" cargo clippy --all-targets --all-features -- -D warnings > "$LOG/gb2-clippy.log" 2>&1; echo "CLIPPY_EXIT=$?" >> "$LOG/gb2-clippy.log")
say "B done $(tail -1 "$LOG/gb2-clippy.log")"

say "C girsa shell"
(cd "$GIRSA/app/src-tauri" && nice env CARGO_TARGET_DIR="$TG" cargo check --all-targets > "$LOG/gb2-shell-check.log" 2>&1; echo "SHELL_CHECK_EXIT=$?" >> "$LOG/gb2-shell-check.log")
(cd "$GIRSA/app/src-tauri" && nice env CARGO_TARGET_DIR="$TG" cargo clippy --all-targets --all-features -- -D warnings > "$LOG/gb2-shell-clippy.log" 2>&1; echo "SHELL_CLIPPY_EXIT=$?" >> "$LOG/gb2-shell-clippy.log")
(cd "$GIRSA/app/src-tauri" && nice env CARGO_TARGET_DIR="$TG" cargo fmt -- --check > "$LOG/gb2-shell-fmt.log" 2>&1; echo "SHELL_FMT_EXIT=$?" >> "$LOG/gb2-shell-fmt.log")
(cd "$GIRSA/app/src-tauri" && nice env CARGO_TARGET_DIR="$TG" cargo test --lib > "$LOG/gb2-shell-test.log" 2>&1; echo "SHELL_TEST_EXIT=$?" >> "$LOG/gb2-shell-test.log")
say "C done $(tail -1 "$LOG/gb2-shell-test.log")"

say "D girsa scripts"
(cd "$GIRSA" && nice env CARGO_TARGET_DIR="$TG" bash tools/check-ksav-fixture.sh > "$LOG/gb2-scripts.log" 2>&1; echo "FIXTURE_EXIT=$?" >> "$LOG/gb2-scripts.log"; nice env CARGO_TARGET_DIR="$TG" bash tools/check-card.sh >> "$LOG/gb2-scripts.log" 2>&1; echo "CARD_EXIT=$?" >> "$LOG/gb2-scripts.log")
say "D done $(tail -1 "$LOG/gb2-scripts.log")"

say "E ksav engine cargo test"
(cd "$KSAV/engine" && nice env CARGO_TARGET_DIR=~/.cache/ksav-crew/target CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_BENCH_LTO=false cargo test --no-fail-fast > "$LOG/gb2-engine-test.log" 2>&1; echo "ENGINE_TEST_EXIT=$?" >> "$LOG/gb2-engine-test.log")
say "E done $(tail -1 "$LOG/gb2-engine-test.log")"

say "F sefer-crates cargo test"
(cd "$ROOT/sefer-crates" && nice env CARGO_TARGET_DIR=~/.cache/ksav-crew/target-crates-girsa cargo test --no-fail-fast > "$LOG/gb2-crates-test.log" 2>&1; echo "CRATES_TEST_EXIT=$?" >> "$LOG/gb2-crates-test.log")
say "F done $(tail -1 "$LOG/gb2-crates-test.log")"

say "G ksav fmt checks"
(cd "$KSAV/engine" && cargo fmt -- --check > "$LOG/gb2-ksav-fmt.log" 2>&1; echo "KSAV_FMT_ENGINE=$?" >> "$LOG/gb2-ksav-fmt.log")
(cd "$KSAV/app/src-tauri" && cargo fmt -- --check >> "$LOG/gb2-ksav-fmt.log" 2>&1; echo "KSAV_FMT_SHELL=$?" >> "$LOG/gb2-ksav-fmt.log")
(cd "$KSAV/wasm" && cargo fmt -- --check >> "$LOG/gb2-ksav-fmt.log" 2>&1; echo "KSAV_FMT_WASM=$?" >> "$LOG/gb2-ksav-fmt.log")
say "G done $(tail -1 "$LOG/gb2-ksav-fmt.log")"

say "chain finished"
