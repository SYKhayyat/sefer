export CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=~/.cache/ksav-crew/target-kbatch CARGO_NET_OFFLINE=true
export PATH=~/.cache/ksav-crew/texlive/bin:$PATH
cd ~/.cache/ksav-crew/w-kbatch/ksav/engine || exit 1
touch src/tex.rs src/diagnostics.rs src/docformat.rs
echo "=== TEST"; nice flock ~/.cache/ksav-crew/build.lock cargo test; echo "TEST=$?"
echo "=== RELEASE"; nice flock ~/.cache/ksav-crew/build.lock cargo build --release; echo "RELEASE=$?"
echo ALLDONE
