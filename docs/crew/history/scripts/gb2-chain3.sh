#!/usr/bin/env bash
set -u
LOG=~/.cache/ksav-crew
export CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0
GIRSA=~/.cache/ksav-crew/w-gbatch/girsa
ROOT=~/.cache/ksav-crew/w-gbatch
TG=~/.cache/ksav-crew/target-girsa
PKG=$(cd "$ROOT" && nix develop --offline .#desktop --command printenv PKG_CONFIG_PATH 2>/dev/null | tail -1)
say() { echo "[$(date +%H:%M:%S)] $*" >> "$LOG/gb2-chain3-status.log"; }

say "A girsa test after fixes"
(cd "$GIRSA" && nice env CARGO_TARGET_DIR="$TG" cargo test --no-fail-fast > "$LOG/gb2-test3.log" 2>&1; echo "TEST_EXIT=$?" >> "$LOG/gb2-test3.log")
say "A done $(tail -1 "$LOG/gb2-test3.log")"

say "B girsa clippy after fixes"
(cd "$GIRSA" && nice env CARGO_TARGET_DIR="$TG" cargo clippy --all-targets --all-features -- -D warnings > "$LOG/gb2-clippy3.log" 2>&1; echo "CLIPPY_EXIT=$?" >> "$LOG/gb2-clippy3.log")
say "B done $(tail -1 "$LOG/gb2-clippy3.log")"

say "C sefer-crates test after fixes"
(cd "$ROOT/sefer-crates" && nice env CARGO_TARGET_DIR=~/.cache/ksav-crew/target-crates-girsa cargo test --no-fail-fast > "$LOG/gb2-crates-test3.log" 2>&1; echo "CRATES_TEST_EXIT=$?" >> "$LOG/gb2-crates-test3.log")
say "C done $(tail -1 "$LOG/gb2-crates-test3.log")"

say "D shell clippy"
(cd "$GIRSA/app/src-tauri" && nice env CARGO_TARGET_DIR="$TG" PKG_CONFIG_PATH="$PKG" cargo clippy --all-targets --all-features -- -D warnings > "$LOG/gb2-shell-clippy3.log" 2>&1; echo "SHELL_CLIPPY_EXIT=$?" >> "$LOG/gb2-shell-clippy3.log")
say "D clippy done $(tail -1 "$LOG/gb2-shell-clippy3.log")"

say "E shell test"
(cd "$GIRSA/app/src-tauri" && nice env CARGO_TARGET_DIR="$TG" PKG_CONFIG_PATH="$PKG" cargo test --lib > "$LOG/gb2-shell-test3.log" 2>&1; echo "SHELL_TEST_EXIT=$?" >> "$LOG/gb2-shell-test3.log")
say "E test done $(tail -1 "$LOG/gb2-shell-test3.log")"

say "F girsa fmt"
(cd "$GIRSA" && nice env CARGO_TARGET_DIR="$TG" cargo fmt --all -- --check > "$LOG/gb2-girsa-fmt3.log" 2>&1; echo "GIRSA_FMT_EXIT=$?" >> "$LOG/gb2-girsa-fmt3.log")
say "F done $(tail -1 "$LOG/gb2-girsa-fmt3.log")"

say "chain3 finished"
