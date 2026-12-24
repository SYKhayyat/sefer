# Task kctest (repo: this worktree, Ksav under ksav/)

Five Rust unit tests fail on this branch; the log is ~/.cache/ksav-crew/pi/gate-ctest.log. For each, find whether the test or the product is wrong, and fix the right one. Do not weaken an assertion to make it pass. (Hint to verify: in scandoc utf16_edits_over_astral_text_stay_in_step the insert offset looks off by one. The docx three may be one cause: notes missing from word/footnotes.xml would be a real product bug.) The run stopped at the lib tests, so after they pass run the whole suite once and fix what else fails.

You are the ONLY writer allowed to build. Always: flock ~/.cache/ksav-crew/build.lock env CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 cargo test -j 4 ... from ksav/engine, with PATH including /nix/store/046k2nb63mdrjza2igyv9dzg5mlbmjv4-lld-21.1.8/bin. Run narrow filters while fixing. cargo fmt and clippy -D warnings must be clean. Commit each fix. Never push, gh, web, subagents, git stash, pkill or cargo clean. No UI changes.

Write your report to ~/.cache/ksav-crew/pi/kctest-report.md
