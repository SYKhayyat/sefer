#!/usr/bin/env bash
cd ~/.cache/ksav-crew/w-gbatch/girsa
export CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=~/.cache/ksav-crew/target-girsa CARGO_NET_OFFLINE=true
nice cargo clippy --all-targets --all-features -- -D warnings
echo "CLIPPY_EXIT=$?"
bash tools/check-ksav-fixture.sh
echo "FIXTURE_EXIT=$?"
bash tools/check-card.sh
echo "CARD_EXIT=$?"
