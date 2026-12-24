#!/bin/bash
cd ~/sefer-merge/ksav/app
export CARGO_TARGET_DIR=~/.cache/ksav-crew/target-merge CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 PATH=~/.cache/ksav-crew/texlive/bin:$PATH
flock ~/.cache/ksav-crew/build.lock env CARGO_TARGET_DIR=$CARGO_TARGET_DIR CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 bash -c 'cd ~/sefer-merge/ksav/engine && CARGO_NET_OFFLINE=true nice cargo test --test manifests 2>&1; echo "ENGINE_MANIFESTS_EXIT=$?"'
nohup nice env PATH=$PATH node ~/sefer-merge/ksav/app/test/run.mjs > ~/.cache/ksav-crew/pi/merge1b-ksavapp3.log 2>&1
echo "APP_EXIT=$?" >> ~/.cache/ksav-crew/pi/merge1b-ksavapp3.log
