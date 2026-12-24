#!/usr/bin/env bash
set -u
LOG=~/.cache/ksav-crew
export CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0
GIRSA=~/.cache/ksav-crew/w-gbatch/girsa
ROOT=~/.cache/ksav-crew/w-gbatch
TG=~/.cache/ksav-crew/target-girsa
say() { echo "[$(date +%H:%M:%S)] $*" >> "$LOG/gb2-chain4-status.log"; }
: > "$LOG/gb2-girsa-node.log"
run() { echo "### $*" >> "$LOG/gb2-girsa-node.log"; "$@" >> "$LOG/gb2-girsa-node.log" 2>&1; echo "EXIT=$? :: $*" >> "$LOG/gb2-girsa-node.log"; }
cd "$GIRSA" || exit 1
say "node checks"
run node app/tools/emit-services.mjs --check
run node tools/commands.mjs --self-test
run node tools/commands.mjs
run node tools/check-coverage.mjs
run node tools/offline.mjs --self-test
run node tools/offline.mjs
run node tools/shape.mjs --self-test
run node tools/shape.mjs
run node tools/notices.mjs --self-test
run node tools/notices.mjs
run node tools/mutation.mjs --self-test
say "fixture + card"
( flock "$LOG/build.lock" nice env CARGO_TARGET_DIR="$TG" bash tools/check-ksav-fixture.sh > "$LOG/gb2-fixture3.log" 2>&1; echo "FIXTURE_EXIT=$?" >> "$LOG/gb2-fixture3.log" )
( flock "$LOG/build.lock" nice env CARGO_TARGET_DIR="$TG" bash tools/check-card.sh > "$LOG/gb2-card3.log" 2>&1; echo "CARD_EXIT=$?" >> "$LOG/gb2-card3.log" )
say "fixture done $(tail -1 "$LOG/gb2-fixture3.log") ; card done $(tail -1 "$LOG/gb2-card3.log")"
say "chain4 finished"
