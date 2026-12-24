# gbatch report — merging merge-g21, merge-g22, merge-grefs

Worktree `~/.cache/ksav-crew/w-gbatch`, branch `merge-batch` (merges `f524e5fd` merge-g22 and `51322bea` merge-grefs; merge-g21 / USB updater commits `e75434e8`, `b131256e`, `1b587493`, `07b55eda` already in history).

## Uncommitted recovery state (from earlier run before restart)
- `girsa/crates/girsa-app/tests/an_update_that_stopped_says_so_and_the_shelf_still_reads.rs`: renamed the local binding `said` → `printed` in `a_refresh_brings_the_newer_release_through_every_step`; it shadowed the helper `fn said(&Output)` and broke compilation at the second call (E0618). Same assertions, nothing weakened.
- `girsa/tools/coverage-manifest.json`: four mutation `find`/`replace` strings re-indented to match the current source (`build-a-shelf.mjs` `else if`, `quoted.rs` moved scope). `node tools/check-coverage.mjs` passes.
- `cargo build --all-targets` passed at 00:42 (log `ksav-crew/gbatch-build3.log`, BUILD_EXIT=0).

## Checks run (current tree)
- `node tools/commands.mjs --self-test` + `node tools/commands.mjs`: PASS (18/18 self-test; 206 forwards, 0 commands without a test)
- `node tools/check-coverage.mjs`: PASS (every surface, every pinning test mentions its subject)
- `node tools/offline.mjs --self-test` + `offline.mjs`: PASS (12/12 self-test; 7 rules green, O7 skipped: girsa-shell not built)
- `node tools/shape.mjs --self-test` + `shape.mjs`: PASS (4/4 self-test; 16 crates, 19 binaries)
- `node tools/notices.mjs --self-test` + `notices.mjs`: PASS (7/7 self-test; 458/465 packages, no copyleft)
- `node tools/mutation.mjs --self-test`: PASS
- `cargo fmt -- --check`: PASS (FMT_EXIT=0)
- Earlier run (same tree): npm ci, `npm test` 41 files / 1008 passed, `npm run eyes` 124 seen 0 wrong, `npm run build` ok.

## `cargo test` run 1 (stopped at first failing target)
- Most targets passed (419 unit tests in girsa-app, etc.); `crates/girsa-app/tests/the_numbers_in_the_readme_are_measurements.rs` FAILED:
  `docs/coverage.md says integration-girsa-corpus = 11, the tree has 12` — the merge added a 12th integration test file in crates/girsa-corpus/tests (a_dictionary_says_where_its_words_came_from.rs). Fixed with `bash tools/readme-numbers.sh` (docs/coverage.md 11 → 12); no test changed.
- Re-running `cargo test --no-fail-fast` (under flock) to see every failure.

## Second failure found (new test from merge-grefs, #46)
- `crates/girsa-corpus/tests/places_are_optional_and_say_where_they_came_from.rs::half_a_coordinate_is_refused_and_two_places_under_one_name_are_both_named` FAILED:
  `Refused::Twice`'s message named only the two name spellings, while the test asserts it contains `Two` (the second entry's *place*). The module doc requires "both spellings are named", so the message was not weakened: `Refused::Twice` now carries and prints both names and both places — `places.json has two places for one name, {first} at {first_place} and {second} at {second_place}...`. Test unchanged.
- cargo fmt --all -- --check re-run: PASS.

## `cargo test --no-fail-fast` run 2 — PASS
- 152 test target results, 1917 passed, 0 failed, 19 ignored (log `ksav-crew/gbatch-cargo-test2.log`). Includes `the_numbers_in_the_readme_are_measurements` (5 passed) and `places_are_optional_and_say_where_they_came_from` (5 passed).
- Committed as `bf1bf6bc` (working tree clean).

## Next
- `cargo clippy --all-targets --all-features -- -D warnings` queued under flock, then `bash tools/check-ksav-fixture.sh`, `bash tools/check-card.sh`, and shell job checks in `app/src-tauri` if time allows.

## Queue status (02:35)
- `cargo test --no-fail-fast`: PASS, 1917 passed / 0 failed / 19 ignored across 152 targets (log above).
- Preview of the two generated-artifact gates using the binaries already built in target-girsa:
  `girsa-card` matches docs/shortcuts.md byte for byte; `fixture-packet` example matches ksav/engine/tests/fixtures/girsa-packet.json byte for byte.
- `cargo clippy --all-targets --all-features -- -D warnings` + official check-ksav-fixture.sh + check-card.sh is queued under `~/.cache/ksav-crew/build.lock`; other crews' cargo jobs hold the lock (each takes 10-30 min). Script: `ksav-crew/gbatch-clippy.sh`, log: `ksav-crew/gbatch-clippy.log`.
