# Task kfix2: make the combined branch pass its checks

Work only in ~/.cache/ksav-crew/w-kint (branch work/kint). Commit per fix, by path. Results of the full check are in
~/.cache/ksav-crew/gate-kint/ (test.log, node.log, status).
All of today's branches were just merged here: app fixes (notes window, note marks, navigation, structure keys, find, speed) and
four engine branches never compiled before (export of contents, indexes and nested notes to docx/odt/epub/TeX/markdown/org).
clippy, tsc and eslint pass. Failing:
- cargo: docformat notes_four_deep_keep_every_level_in_markdown_org_and_plain (org notes do not nest); model::epub
  a_forward_reference_links_into_the_later_chapter and identifiers_tables_anchors_and_niqqud_survive; tests/context.rs
  a_note_four_deep_keeps_every_level_once_and_in_order; tests/facts.rs the_committed_facts_are_this_crates_facts; tests/model.rs
  each_collected_list_is_a_typed_block_and_round_trips; tests/product_words.rs no_hebrew_word_the_product_writes_is_flagged.
- node test/run.mjs: 26 failures in asyncaction, boundary, drawcost, enginefacts, modulesurface, notesboxcost, notewriting,
  prohibitions, prose, redrawindex, runner, typecasts. drawcost and notesboxcost (incremental redraw differs from a fresh one) and
  notewriting/redrawindex (the notes box while the index is pending) look like real regressions from the merge: fix the code.
  Two writers changed the pending-notes-box behaviour (retype2 draws a stand-in list from the scan); the older rule was that no raw
  list is shown. A writer typing a new note must still see it in the box at once.
The new tests from today's writers may also be wrong: they were written without ever being run.
For each failure decide whether the code is wrong or the expected output is stale. Do NOT regenerate a golden file or weaken a test
without reading the diff and being sure the new output is right; a real regression gets fixed in the code.

You are the only one allowed to build here. Always run cargo like this (other sessions share the lock, so it may wait):
  export PATH=$PATH:/nix/store/046k2nb63mdrjza2igyv9dzg5mlbmjv4-lld-21.1.8/bin
  flock ~/.cache/ksav-crew/build.lock env CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 \
    CARGO_TARGET_DIR=~/.cache/ksav-crew/w-kmerge/ksav/engine/target cargo test -j 2 --test model
Run only the test files you touch; when they all pass, run clippy --all-targets -- -D warnings, then the whole
cargo test --no-fail-fast once, then in ksav/app: npm run build:lex, npx tsc --noEmit, npx eslint src, and
KSAV_CHROMIUM=/etc/profiles/per-user/$USER/bin/google-chrome node test/run.mjs. Fix what these find.
Never push, gh, web, subagents, bare git stash or pkill.
Report to ~/.cache/ksav-crew/pi/kfix2-report.md (per failure: cause, and whether code or expectation changed).
