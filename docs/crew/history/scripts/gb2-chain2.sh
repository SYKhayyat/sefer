#!/usr/bin/env bash
set -u
LOG=~/.cache/ksav-crew
export CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0
GIRSA=~/.cache/ksav-crew/w-gbatch/girsa
KSAV=~/.cache/ksav-crew/w-gbatch/ksav
ROOT=~/.cache/ksav-crew/w-gbatch
TG=~/.cache/ksav-crew/target-girsa
PKG=$(cd "$ROOT" && nix develop --offline .#desktop --command printenv PKG_CONFIG_PATH 2>/dev/null | tail -1)
say() { echo "[$(date +%H:%M:%S)] $*" >> "$LOG/gb2-chain2-status.log"; }

say "A girsa cargo test"
(cd "$GIRSA" && nice env CARGO_TARGET_DIR="$TG" cargo test --no-fail-fast > "$LOG/gb2-test2.log" 2>&1; echo "TEST_EXIT=$?" >> "$LOG/gb2-test2.log")
say "A done $(tail -1 "$LOG/gb2-test2.log")"

say "B girsa cargo clippy"
(cd "$GIRSA" && nice env CARGO_TARGET_DIR="$TG" cargo clippy --all-targets --all-features -- -D warnings > "$LOG/gb2-clippy2.log" 2>&1; echo "CLIPPY_EXIT=$?" >> "$LOG/gb2-clippy2.log")
say "B done $(tail -1 "$LOG/gb2-clippy2.log")"

say "C sefer-crates test"
(cd "$ROOT/sefer-crates" && nice env CARGO_TARGET_DIR=~/.cache/ksav-crew/target-crates-girsa cargo test --no-fail-fast > "$LOG/gb2-crates-test2.log" 2>&1; echo "CRATES_TEST_EXIT=$?" >> "$LOG/gb2-crates-test2.log")
say "C done $(tail -1 "$LOG/gb2-crates-test2.log")"

say "D girsa shell with pkg-config"
(cd "$GIRSA/app/src-tauri" && nice env CARGO_TARGET_DIR="$TG" PKG_CONFIG_PATH="$PKG" cargo check --all-targets > "$LOG/gb2-shell-check2.log" 2>&1; echo "SHELL_CHECK_EXIT=$?" >> "$LOG/gb2-shell-check2.log")
say "D check done $(tail -1 "$LOG/gb2-shell-check2.log")"
(cd "$GIRSA/app/src-tauri" && nice env CARGO_TARGET_DIR="$TG" PKG_CONFIG_PATH="$PKG" cargo clippy --all-targets --all-features -- -D warnings > "$LOG/gb2-shell-clippy2.log" 2>&1; echo "SHELL_CLIPPY_EXIT=$?" >> "$LOG/gb2-shell-clippy2.log")
say "D clippy done $(tail -1 "$LOG/gb2-shell-clippy2.log")"
(cd "$GIRSA/app/src-tauri" && nice env CARGO_TARGET_DIR="$TG" PKG_CONFIG_PATH="$PKG" cargo test --lib > "$LOG/gb2-shell-test2.log" 2>&1; echo "SHELL_TEST_EXIT=$?" >> "$LOG/gb2-shell-test2.log")
say "D test done $(tail -1 "$LOG/gb2-shell-test2.log")"
(cd "$GIRSA/app/src-tauri" && cargo fmt -- --check > "$LOG/gb2-shell-fmt2.log" 2>&1; echo "SHELL_FMT_EXIT=$?" >> "$LOG/gb2-shell-fmt2.log")
say "D fmt done $(tail -1 "$LOG/gb2-shell-fmt2.log")"

say "E ksav engine cargo test"
(cd "$KSAV/engine" && nice env CARGO_TARGET_DIR=~/.cache/ksav-crew/target CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_BENCH_LTO=false cargo test --no-fail-fast > "$LOG/gb2-engine-test2.log" 2>&1; echo "ENGINE_TEST_EXIT=$?" >> "$LOG/gb2-engine-test2.log")
say "E done $(tail -1 "$LOG/gb2-engine-test2.log")"

say "F girsa scripts"
(cd "$GIRSA" && nice env CARGO_TARGET_DIR="$TG" bash tools/check-ksav-fixture.sh > "$LOG/gb2-scripts2.log" 2>&1; echo "FIXTURE_EXIT=$?" >> "$LOG/gb2-scripts2.log"; nice env CARGO_TARGET_DIR="$TG" bash tools/check-card.sh >> "$LOG/gb2-scripts2.log" 2>&1; echo "CARD_EXIT=$?" >> "$LOG/gb2-scripts2.log")
say "F done $(tail -1 "$LOG/gb2-scripts2.log")"

say "G girsa fmt"
(cd "$GIRSA" && nice env CARGO_TARGET_DIR="$TG" cargo fmt --all -- --check > "$LOG/gb2-girsa-fmt2.log" 2>&1; echo "GIRSA_FMT_EXIT=$?" >> "$LOG/gb2-girsa-fmt2.log")
say "G done $(tail -1 "$LOG/gb2-girsa-fmt2.log")"

say "chain2 finished"
