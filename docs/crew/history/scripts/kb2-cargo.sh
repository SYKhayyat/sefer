#!/usr/bin/env bash
set -u
L=~/.cache/ksav-crew
W=$L/w-kbatch
export CARGO_TARGET_DIR=$L/target-kbatch
export CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_PROFILE_RELEASE_LTO=false
export PATH=$L/texlive/bin:$PATH
export KSAV_CHROMIUM=/nix/store/b3zmxxdfbv1q13fy1vkgxaszmnkwkf0z-chromium-151.0.7922.137/bin/chromium
say() { echo "[$(date +%H:%M:%S)] $*" >> $L/kb2-status.log; }
say "start pid $$"

say "1 bless facts"
( cd $W/ksav/engine && KSAV_BLESS=1 nice cargo test --test facts > $L/kb2-bless.log 2>&1; echo "BLESS_EXIT=$?" >> $L/kb2-bless.log )
if ! grep -q 'BLESS_EXIT=0' $L/kb2-bless.log; then say "1 FAILED"; exit 1; fi
say "1 ok"

say "2 build:lex"
( cd $W/ksav/app && KSAV_WASM_LINKER=/nix/store/046k2nb63mdrjza2igyv9dzg5mlbmjv4-lld-21.1.8/bin/wasm-ld nice npm run build:lex > $L/kb2-lex.log 2>&1; echo "LEX_EXIT=$?" >> $L/kb2-lex.log )
if ! grep -q 'LEX_EXIT=0' $L/kb2-lex.log; then say "2 FAILED"; exit 1; fi
say "2 ok"

say "3 fmt"
( cd $W/ksav/engine && nice cargo fmt -- --check > $L/kb2-fmt.log 2>&1; echo "FMT_EXIT=$?" >> $L/kb2-fmt.log )
if ! grep -q 'FMT_EXIT=0' $L/kb2-fmt.log; then say "3 FAILED"; exit 1; fi
say "3 ok"

say "4 clippy"
( cd $W/ksav/engine && nice cargo clippy --all-targets -- -D warnings > $L/kb2-clippy.log 2>&1; echo "CLIPPY_EXIT=$?" >> $L/kb2-clippy.log )
if ! grep -q 'CLIPPY_EXIT=0' $L/kb2-clippy.log; then say "4 FAILED"; exit 1; fi
say "4 ok"

say "5 test"
( cd $W/ksav/engine && nice cargo test --no-fail-fast > $L/kb2-test.log 2>&1; echo "TEST_EXIT=$?" >> $L/kb2-test.log )
say "5 done $(tail -1 $L/kb2-test.log)"

say "6 build --release"
( cd $W/ksav/engine && nice cargo build --release > $L/kb2-release.log 2>&1; echo "RELEASE_EXIT=$?" >> $L/kb2-release.log )
say "6 done $(tail -1 $L/kb2-release.log)"

say "chain end"
