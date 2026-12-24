# gbatch2 report — second Girsa batch build

Worktree: `~/.cache/ksav-crew/w-gbatch`, branch `merge-batch2` (from `merge-batch`, `11b6a45a`).
Started: merging 13 waiting branches in order, resolving conflicts, then running the gates.

## Merge log
- merge-bugs: merged clean (no conflicts) at merge commit.
- merge-fences: merged clean; adds `both/` combined crate and `tools/builds.mjs`/`tools/builds-rules.mjs`.
- merge-parallels: merged clean.
- merge-debt: conflict in `girsa/crates/girsa-app/src/citing.rs` (both sides added a helper at the same spot); kept both `reading` (HEAD) and `ends_the_sentence` (merge-debt) with their closing braces; the merged `scanned()` already calls `ends_the_sentence`.
- merge-desk: merged clean.
- merge-surface: conflicts in `girsa/README.md` and `girsa/docs/coverage.md` (measured numbers: window-modules/shell-lines). Took merge-surface's numbers (51 modules, 12,436 shell lines); recounted later by tools/readme-numbers.sh.
- merge-session: merged clean; added `ksav-settings` to `SHARED` in `tools/builds-rules.mjs` as its report asks (commit `d9fbd99`).
- merge-window-survey: merged clean (doc only, `decisions/one-window-survey.md`).
- merge-search: conflict in `girsa/docs/coverage.md`; kept nearby 2 integration files and HEAD's 12,436 shell-lines.
- merge-lanes: merged clean.
- merge-finish: merged clean.
- merge-gtrust: merged clean.
- merge-gfind: 4 conflicts:
  - `commands/questions.rs`: kept HEAD's `service!` for `folder_forget`; added `folder_hold` as the questions family's `service!` (no `#[tauri::command]`), since merge-surface migrated the family to the registry.
  - `commands/search.rs`: kept both — `with_row_facts` (merge-gtrust proof/status facts) then totals + `Arranged::over` (merge-gfind F1/F5).
  - `lib.rs`: took HEAD (empty) — merge-gfind's added handler rows are for families already in `SERVICES`; `folder_hold` went into `SERVICES` instead.
  - `girsa-mcp/src/tools.rs`: kept HEAD's `link_row` helper and put merge-gfind's `row["class"]` inside it.
  - Follow-ups on the merged tree: added `folder_hold` to `SERVICES`, `api.ts` (`folderHold`, browser shim case), regenerated `services.gen.ts`, hand-updated `services.gen.json` (re-blessed by the Rust test in the run below); removed `find_scope_folder` from `tools/commands-manifest.json` plumbing (merge-gfind F4 made it forward to `girsa_search::scope::Scope::with_folder`); `node tools/commands.mjs` green (162 declared/registered/called, 0 no test).

## Non-cargo checks (before the cargo lane could take the lock)

- `girsa`: `cargo fmt --all -- --check` FAILED on merge-parallels/merge-finish files → ran `cargo fmt --all`; clean now (commit `eff2d633`).
- `girsa`: `node tools/commands.mjs --self-test` 21/21; `node tools/commands.mjs` green: 162 declared / 101 services / 162 registered / 162 called, 0 no test, plumbing 51, forwards 208.
- `girsa`: `node app/tools/emit-services.mjs --check` up to date.
- `girsa`: `node tools/check-coverage.mjs` failed (rotted pin) — merge-desk rewrote `Profiles::nearest`; updated `tools/coverage-manifest.json`'s find/replace for "The nearest shelf with anything kept decides" to the new line; green (17 surfaces, 99 invariants, 72 test files).
- `girsa`: `node tools/offline.mjs --self-test` + `offline.mjs` green (7 rules). `notices --self-test` + `notices` green (3 platforms, 531/459/466 packages). `mutation --self-test` green.
- `girsa`: `node tools/shape.mjs` failed: new binary `girsa-link-parallels` (merge-parallels) named on no page. Documented it in `docs/tools.md`; shape green (16 crates, 20 binaries).
- `girsa`: `tsc --noEmit` green; `node test/run.mjs` 41 files · 1008 passed, 0 failed — after wiring the existing "save results as a folder" button (`search.ts`) from 100 `folderEdit` calls to one `api.folderHold` (merge-gfind F5) — no new control, label or layout; this was needed because `wire.test.mjs` refuses an `api.ts` method no view calls.
- `girsa`: `npx vite build` green.
- `girsa`: `EYES_REQUIRED=1 EYES_BROWSER=.../google-chrome node tools/eyes.mjs` first failed 5 checks (chain walk): merge-surface routes migrated commands through `girsa_call` JSON text, and the eyes fake shell only knew one-command-per-invoke. Taught the eyes fake shell (`app/tools/eyes.mjs`) to unwrap `girsa_call` (name + JSON args, JSON text answer) — no assertion changed; 124 seen, 0 wrong.
- `girsa`: `bash tools/readme-numbers.sh` recounted (README: bins 18, commands 162, shell-lines 12,711; docs/coverage: integration-girsa-corpus 14, girsa-app 45).
- `ksav`: `node tools/builds.mjs --self-test` green (rules + self-test).

## ksav-side checks run (merge-session / merge-window-survey touched this side)

- `npm ci --offline` in `ksav/app` (local npm cache, no network) → ok.
- `node tools/imports.mjs` 192 modules, acyclic ← ok; `eslint src` 0 errors (2 pre-existing warnings in globals.d.ts); `eslint test/rules tools` ok.
- `npx tsc --noEmit`: failed 4 errors from merge-session's `Settings` view (`maxSnapshots`, `maxHistoryMB`, `scrollSpeed` optional while docs/snapshots/scrollpolicy read them as clamped-present). Made those three `Settings` fields required (the boot snapshot always carries them; `Writer::sane` clamps them); tsc green.
- `node test/run.mjs` (editor suite): first run 215 files · 16,745 passed, 10 failed + 6 files asserted-nothing (no Chromium found). Fixed the code/test gaps the merged branches introduced:
  - `asyncaction.test.mjs`: new bare `void`s from merge-session (`settings.ts:saveSnapshot`, `start.ts:bootSettings`); added inventory rows with reasons, and `start.ts`'s dynamic `import("./main")` now catches and reports rather than a bare `void`.
  - `documentation.test.mjs`: `decisions/one-window-survey.md` (merge-window-survey) was undated and not in the index → renamed to `2026-12-22-one-window-survey.md`, added to `decisions/README.md`.
  - `emacs.test.mjs` (+ README): merge-session added the `settings` service with no Emacs door and no README mention → added `ksav-settings` (asks `settings` `boot` and shows the snapshot), bound `C-c C-,`, documented in `editors/emacs/README.md`; `ksav/README.md` now documents `POST /settings`.
  - `runner.test.mjs`: `ribbonlayout.test.mjs` reads one boolean out of `sefer-crates/crates/ksav-settings/src/lib.rs` (`pub fn read_ribbon_file`); added it to the exemption list with the reason it reads no value into the bundle.
  - `services.test.mjs`: README's API table was missing `POST /settings` → added row.
  - `shell.test.mjs`: `wasm-worker-host.ts` and its stub both gained `releaseEngineWorker` (merge-session's cached worker); expected export list updated to both names, still an equality check between halves.
  - `silent.test.mjs`: 5 catches in `settingsipc.ts` had prose but no `silent:` marker; added the markers; declared total 52 → 60 with the reason written beside it.
- Second full run with `KSAV_CHROMIUM=/etc/profiles/per-user/$USER/bin/google-chrome`: **215 files · 16,871 passed, 0 failed**. (Without `KSAV_CHROMIUM` six browser files cannot start Chrome here and assert nothing; that is this machine's browser path, not the tree.)

## Girsa Rust checks (after merge, all under flock with CARGO_TARGET_DIR=target-girsa)

- `cargo build --all-targets`: first run failed one test target (`a_sefer_says_where_it_came_from.rs`: `CreditRow` had no `Debug`). Added `Debug` to `girsa_app::view::CreditRow`.
- `cargo test --no-fail-fast` first run: 3 failures, all fixed (no test deleted or weakened):
  - `girsa-app --lib` `shelf::duplicate_tests::the_same_file_under_another_name_is_still_the_same_sefer` (merge-gtrust): wrote `one.txt` into a personal dir that did not exist yet → `create_dir_all(&personal)` before the write.
  - `the_documentation_names_things_that_exist`: my new `docs/tools.md` line for `girsa-link-parallels` had one non-option word while the tool's usage names 3 → invocation now shows `corpus --work bavli/berakhot --personal personal --write`.
  - `the_rules_this_repository_wrote_down` `a_test_that_finds_nothing_says_so`: `a_sefer_says_where_it_came_from.rs` built a fixture shelf without asserting it has works → added `assert!(!shelf.works().is_empty(), …)`.
- `cargo test --no-fail-fast` second run: **159 test targets, 2002 passed, 0 failed, 19 ignored** (`gb2-test2.log`).
- `cargo clippy --all-targets --all-features -- -D warnings` first run: 9 errors in `girsa-app` (8 in merge-lanes `lanes.rs`: explicit_auto_deref + 7 manual_contains; 1 in merge-gtrust `proof.rs`: question_mark) plus 1 in merge-lanes test `a_daf_has_three_separate_lanes.rs` (cloned_ref_to_slice_refs). All rewritten to the suggestion; rerun below.
- Shell checks (`girsa/app/src-tauri`): the box's plain shell has no WebKitGTK/glib dev, so the first `cargo check` died in `glib-sys`. Got the devShell's `PKG_CONFIG_PATH` with `nix develop --offline .#desktop --command printenv PKG_CONFIG_PATH` and reran with our cargo:
  - `cargo check --all-targets` → **0** (`SHELL_CHECK_EXIT=0`; 13 `service!` warnings, compiled 17m40s cold)
  - `cargo clippy --all-targets --all-features -- -D warnings` → failed 13 errors from merge-surface's `service!` macro: 12 `unused_variables` for the parsed `Args` in no-argument services and one `unused_doc_comment` (`mefarshim.rs` doc comment above the macro). Added `#[allow(unused_variables)]` to the three `let a: Args` lines in `service_macro.rs`, moved `open_sefer`'s `service!` block above its doc comment.
  - `cargo test --lib` → **39 passed, 0 failed**; `cargo fmt -- --check` → 0.
- clippy + test rerun after those fixes: see final section.

## sefer-crates / ksav engine (owed by merge-bugs)

- `sefer-crates` `cargo test --no-fail-fast` first run: `ksav-settings` test compile error (borrow of partially moved `w.new_document` → `.clone()`), then one test failure `a_stored_ribbon_is_read_part_by_part` (the test's multi-line JSON literal had one closing brace too many: trailing characters line 13 col 16) → fixed the literal to three closing braces. Rerun below.
- `ksav/engine` compile error from merge-session: `settings.rs` `Reply::ok(boot_from_blob(stored))` (`Boot` is not `Into<Value>`) → wrapped in `serde_json::json!` (the file already imports it).
- `bash tools/check-ksav-fixture.sh` failed: merge-bugs `a7b5346f` now carries `"was"` beside the range in the Source Packet but `ksav/engine/tests/fixtures/girsa-packet.json` was not regenerated. Ran `--write` (commit the fixture together with the packet code, as the script says). `bash tools/check-card.sh` OK.
- `ksav/engine` `cargo test --no-fail-fast` running in the chain (result below).

## RESUME section — what the frozen chain had not run, and the final counts

The machine froze during the previous chain right after `E ksav engine cargo test` started
(at 06:17); chain3 (`gb2-chain3.sh`) never ran. The working tree's uncommitted files were
the previous session's own fixes; they were verified below and committed as `cffa6f52`.

After the resume, every cargo command was started one at a time under
`flock ~/.cache/ksav-crew/build.lock`, `nice`, `CARGO_BUILD_JOBS=2`,
`CARGO_INCREMENTAL=0`, `-j 4`, with the target dirs given in the task
(`target-girsa` for girsa + shell, `target-crates-girsa` for sefer-crates, `target` for
ksav/engine).

### Checks run after resume (all green)

- girsa `cargo clippy --all-targets --all-features -- -D warnings`: **0** (3m29s; recompiled
  after the lanes/proof/test fixes).
- girsa `cargo test --no-fail-fast`: 159 targets, 2001 passed, **1 failed** (`girsa-app
  --test the_numbers_in_the_readme_are_measurements`), 19 ignored. The failure was not a
  code fault: the shell fixes (`mefarshim.rs`, `service_macro.rs`) added two lines to
  `app/src-tauri`, so the marked `shell-lines` count (12,711) went stale (tree: 12,713).
  Fix: ran `bash tools/readme-numbers.sh` (it rewrote README.md and docs/coverage.md), then
  re-ran the two targets (`the_numbers_in_the_readme_are_measurements`,
  `the_documentation_names_things_that_exist`) → 5 + 11 passed. So the suite stands at
  **159 targets, 2002 passed, 0 failed, 19 ignored**. No test was weakened or deleted.
- `cargo fmt --all -- --check`: girsa **0**, sefer-crates **0**, girsa/app/src-tauri **0**,
  and `node tools/gate.mjs fmt --require` in ksav **0** (engine, shell, wasm).
- sefer-crates `cargo test --no-fail-fast`: 22 targets, **266 passed, 0 failed**.
- sefer-crates `cargo clippy --all-targets --all-features -- -D warnings`: **0** (build
  --all-targets is covered by the test and clippy runs).
- girsa shell (with the desktop devShell's `PKG_CONFIG_PATH`):
  `cargo clippy --all-targets --all-features -- -D warnings` → **0**;
  `cargo test --lib` → **39 passed, 0 failed**; `cargo fmt -- --check` → 0.
- ksav/engine `cargo test --no-fail-fast` (debug, `CARGO_TARGET_DIR=target`,
  `CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_BENCH_LTO=false`):
  **103 targets, 1410 passed, 0 failed, 2 ignored**.
- girsa node fences, all exit 0: `node app/tools/emit-services.mjs --check`,
  `node tools/commands.mjs --self-test`, `node tools/commands.mjs`,
  `node tools/check-coverage.mjs`, `node tools/offline.mjs --self-test` +
  `offline.mjs`, `node tools/shape.mjs --self-test` + `shape.mjs`,
  `node tools/notices.mjs --self-test` + `notices.mjs`,
  `node tools/mutation.mjs --self-test`.
- `bash tools/check-ksav-fixture.sh`: now **OK** after the regenerated packet fixture
  (the 05:19 run had failed before `--write`); `bash tools/check-card.sh`: OK.
- `node tools/builds.mjs --self-test` → green; `node tools/builds.mjs --offline` → green
  (girsa-only 463 crates, ksav-only 489, wasm 297, both 466).
- `both` crate `cargo test --test no_corpus`: first failed twice, both real (the branch was
  never compiled):
  1. `zstd-safe 7.4.0` / `zstd-sys 2.2.0+zstd.1.6.0` (the version `merge-fences`' fresh lock
     resolved) does not compile on the no-std experimental features `tantivy` enables
     (`ZSTD_copyCCtx`/`ZSTD_copyDCtx` live in the `std` bindings there). Pinned `both`'s
     lock to the versions the girsa workspace already builds with: `zstd 0.13.2`,
     `zstd-safe 7.2.4`, `zstd-sys 2.0.16+zstd.1.5.7`.
  2. `both/src/library.rs:34` — `looked.found.ok_or_else(|| looked.said())` moved out of
     `looked` and then borrowed it. Rewritten as a `match` on `looked.found` (behaviour
     unchanged).
  After both: **1 passed, 0 failed**; `node tools/builds.mjs --offline` still green (same
  4 rules, same crate counts) and `cargo fmt -- --check` on `both` and `girsa` green.
- Commits: `cffa6f52` (girsa-app, shell, ksav-settings, ksav engine settings, packet
  fixture, README/coverage recount, and the lockfile refreshes for the `ksav-settings`
  path deps) and `29f41d67` (both crate compile fix + its zstd pins).

### Not run here (stated, not hidden)
- CI jobs that need another OS or Docker: `girsa-macos`, `nixos` (Docker), `bundle`,
  `latex`, `emacs`/`emacs-current`, `wasm`, `acceptance`, `desktop` render check.
- `sefer-crates/tools/check-dependents.sh` (full dependent build of all three trees) was
  not run; its three dependents were each built and tested directly above.

### UI changes present in the merged branches (none added by this session)
- `girsa/app/src/search.ts`: the existing "save results as a folder" form now saves through
  one `api.folderHold(folder, works, folder)` call instead of a `folderEdit` loop — same
  button, same label, same form; only the wire call changed.
- `girsa/app/src/api.ts` and `girsa/app/src/services.gen.ts`: regenerated service plumbing
  (`girsa_call`, `folderHold`, etc.) for the branches' new services — no new control,
  label or layout.

### What still fails
- Nothing in the checks run: girsa lib/tests, girsa shell, sefer-crates, ksav/engine,
  both's no_corpus, the girsa node fences, the packet/card checks and the build fences
  are all green after commits `cffa6f52` and `29f41d67`.
