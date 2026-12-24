#!/usr/bin/env bash
C=$HOME/.cache/ksav-crew; R=$C/w-kint/ksav; L=$C/gate-kint; mkdir -p $L; rm -f $L/*
export PATH=$PATH:/nix/store/046k2nb63mdrjza2igyv9dzg5mlbmjv4-lld-21.1.8/bin
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_TARGET_DIR=$C/w-kmerge/ksav/engine/target
export KSAV_CHROMIUM=/etc/profiles/per-user/$USER/bin/google-chrome
step(){ n=$1; shift; "$@" >$L/$n.log 2>&1; echo "$n=$?" >>$L/status; }
cd $R/engine
step clippy flock $C/build.lock cargo clippy -j 2 --all-targets -- -D warnings
grep -q clippy=0 $L/status || exit 1
step test flock $C/build.lock cargo test -j 2 --no-fail-fast
cd $R/app
step lex npm run build:lex
step tsc npx tsc --noEmit
step eslint npx eslint src
step node node test/run.mjs
