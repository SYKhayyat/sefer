# Girsa debt — report (merge-debt)

Writer-only pass. No cargo build/check/clippy/test, npm test or tsc was run.
Every Rust/JS change below is written and reasoned from the source; **none is
compile- or test-verified here**. `rustfmt --check` was run on the two touched
Rust files and is clean.

## (a) Girsa main red on macOS: an archive that fails to unpack completely is accepted — DONE (already fixed in HEAD)

Verified not still real. `girsa/tools/build-a-shelf.mjs` already carries the fix
from commits `3082a9f1` ("Hold a zip to its own entry checksums before unpacking
it") and `e6a34365` ("Check zip entries in bounded chunks instead of one buffer
each"), both ancestors of this branch:

- `verifyZip()` reads the central directory and checks every stored/deflated
  entry's CRC32 and uncompressed length in bounded chunks before any extractor
  runs; `unzip()` calls it for `.zip` before the candidate loop.
- PowerShell's `Expand-Archive` is skipped on non-Windows (`process.platform !==
  "win32"`), so macOS cannot fall through to it.
- The fixture `an_archive_that_breaks_half_way()` in
  `girsa/crates/girsa-app/tests/an_update_that_stopped_says_so_and_the_shelf_still_reads.rs`
  has a false CRC on the second entry, and
  `an_unpacking_that_fails_leaves_the_library_that_was_there` asserts refusal
  and the old library left standing.

No new commit for (a).

## (b) Cluster B of girsa/docs/PLAN-2026-12-17.md

All listed defects were checked against HEAD. PLAN.md records #87, #89, #90,
#91, #80, F19–F22, #82–#93, #94–#107 as landed in `95681f30` / later; the tree
agrees. Residual gaps found and fixed are below.

- **6. F21 — DONE.** Base fix `95681f30`; trailing geresh/gershayim residual
  fixed in `475e0755`; multi-mark bug in
  `ends_the_sentence()` (`trailing != 1` returned `false` while its comment
  said a run of marks is never an amud) fixed in `7b19d815`, with a test case
  for `Orach Chayim 1:3..`. Tests: `girsa/crates/girsa-app/src/citing.rs` and
  `girsa/crates/girsa-app/tests/a_citation_in_your_own_writing_is_a_link.rs`.
- **7. F22 — DONE.** Base fix `95681f30` replays all records on a drawn edge
  (`Repairs::drawn`); `links::place` sets `lost` and the panel renders
  `yoursStale`. Added the proof test the plan asks for (correction shifts a pin
  onto the same words; removed words give no span and `lost = true`) in
  `0873189e` (`girsa/crates/girsa-app/src/links.rs`). Existing reopen test is
  `a_pin_on_a_link_the_reader_drew_survives_reopening_the_shelf` in
  `the_links_on_this_line.rs`.
- **8. F20 — DONE (already in HEAD).** Root `.github/workflows/ci.yml` packs
  `girsa-companions` (and the other five step binaries), held by
  `the_release_tools_archive_packs_every_step_of_the_shelf_build` in
  `the_shelf_build_order_is_written_once.rs`. No change.
- **9. Bookkeeping — PARTIAL, commits `cc9fb940` + `5e42ae71`.** `verify.mjs`
  now says at the start that it does not compare cargo with
  `rust-toolchain.toml` and its header says why; PLAN.md records that plus the
  two items not done here. **Not done, by rule:** GitHub boxes were not closed
  (`gh` is forbidden), and the workspace tests on the 1.97.1 pin were not run
  (`cargo test` is forbidden in this writer-only pass).
- **10. #22 (visual order + ISO-8859-8) — DONE (already in HEAD).**
  `import::mine::decode`/`is_drawn`/`turn_visual`/`is_iso_8859_8`, tests in
  `mine.rs` and `tests/your_own_seforim.rs` (from `ba901e7e`/`6e032bb9`).
- **23. #87 shell lane red — DONE (already in HEAD).** `HashMap` and `Opened`
  imports are gone from `girsa/app/src-tauri/src/lib.rs` (`95681f30`), so the
  `-D warnings` failure is gone. Not re-run here (clippy/test forbidden). Note
  for owner: `girsa/docs/handoff-fences.md` still says the resumed run was
  started but not observed to completion; I did not rewrite that history.
- **25. #89 extractor order — DONE (already in HEAD).** `unzip()` orders
  candidates by extension (`unzip` first for `.zip`), captures stderr with
  `stdio: ["ignore", "inherit", "pipe"]` and prints failures only when every
  extractor failed; held by `the_extractor_that_matches_the_archive_is_tried_first_and_failures_stay_quiet`.
- **27. #90 maintained Otzaria release — DONE (already in HEAD).** Landed with
  #92/#88 in `95681f30`: `OTZARIA_REPO = "Otzaria/otzaria-library"`, releases
  API lookup, provenance sha256/size check, lockfile counts pinned; held by
  `the_shelf_counts_are_measured_against_the_named_releases_in_the_lock`.
- **28. #91 `--otzarlib` LFS/rar — DONE (already in HEAD).** `settleLfs()`
  detects LFS pointers and refuses when `git-lfs` fails/absent before laying
  out; RAR candidates (`unar`, `unrar`, `7z`) exist; `lay-out-otzarlib.mjs`
  reports skipped kinds; tests `a_git_lfs_pointer_in_a_checkout_is_named_and_refused_not_laid_out`
  and `laying_out_otzarlib_reports_the_kinds_it_cannot_shelve`.
- **29–43. #82, #94–#107 — DONE (already in HEAD per PLAN.md and tree).**
  No code or UI changes made. Item 29's manifest has `unfenced: []` and adapter
  tests for `lane_embed` / `check_for_update`; items 30–31, 39–43 are measured
  and tested; items 32–38 UI features/tests are present in the merged tree
  (`pane.test.mjs`, `findhere.test.mjs`, `search.test.mjs`, `follow.test.mjs`,
  etc.). No UI was needed from this pass.

## Commits in this worktree

- `475e0755` F21: a full stop after a Hebrew numeral is the sentence's, not an amud (earlier in this task, before restart)
- `cc9fb940` verify: say that the gate does not check the pinned compiler (item 9) (earlier in this task, before restart)
- `7b19d815` F21: more than one trailing mark is the sentence's, not an amud
- `0873189e` F22: a shifted pin lands on its words, and a lost pin says so
- `5e42ae71` plan: item 9's gate note and what was not run

## What is unsure to compile / run

- `7b19d815`: `citing.rs` test case only uses existing `linkify`/lexicon helper;
  expected to compile. Unrun.
- `0873189e`: new test constructs `Link`/`Repaired` directly and calls
  `links::place`. Types and field names were read from source; `rustfmt`
  parses it, but Rust type-checking was not run. `Standing::derived` signature
  was checked in `girsa-corpus/src/standing.rs`.
- No UI changes; no `.comtai/` or tool files committed.

## Decisions for the owner

1. Item 9's ruling on whether `verify.mjs` should refuse on a non-pinned
   compiler remains open; current change only states that it does not check.
2. GitHub issue boxes (#29, #30, #31, #12, #11, #17) still need closing by
   someone allowed to use `gh`.
3. `handoff-fences.md` still records the shell clippy/fmt run as not observed
   to completion; PLAN.md says it was run against the tree.
4. UI needed: none from this pass — the cluster B UI items in the ledger are
   marked done in the merged tree and no new UI was built.
