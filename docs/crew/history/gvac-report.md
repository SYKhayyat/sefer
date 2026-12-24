# gvac report — Girsa tests that passed while checking nothing

Worktree: `~/.cache/ksav-crew/w-gvac` (branch `work/gvac`).
Five commits: `b0219a39`, `20b2b24c`, `496cb4e7`, `715aa017`, `ff8374ce`.

Not run: no `cargo`, `npm test`, `tsc` or build, per the brief. `node --check`
was run on the two edited JavaScript files; the Rust edits are written and
unrun.

## Fixed in the editor suite

- **`girsa/app/test/run.mjs`** — the Girsa runner had no "asserted nothing"
  guard, so a file whose `run()` returned early or whose loop saw an empty
  fixture printed a green tick. It now tracks per-file assertion counts, marks
  such a file `ASSERTED NOTHING`, lists them, and exits non-zero. This is the
  same rule Ksav's `test/run.mjs` already holds.
- **`girsa/app/test/sources.test.mjs`** — the file called `ok(...)` in four
  places but imported only `check` from `harness.mjs`, so those checks threw
  `ReferenceError` instead of running. Added `ok` to the import.

## Fixed in the Rust tests (floors for loops that could run zero times)

- **`girsa/crates/girsa-search/tests/offered_not_applied.rs`**
  - `the_count_beside_an_offer_is_exactly_what_clicking_it_produces` — counts
    the offers compared and asserts at least one was checked.
  - `an_offer_only_ever_widens` — counts offers and literal lines; asserts both
    were actually walked.
  - `dropping_nikud_is_never_an_offer_because_it_has_already_happened` — counts
    the offers examined and asserts the exclusion was tested.
  - `the_offers_come_back_in_ladder_order` — asserts the offer list is
    non-empty before checking its order.
  - `a_skeleton_hit_highlights_the_word_that_actually_matched` — asserts the
    skeleton search returned hits and that at least one mark was checked.
- **`girsa/crates/girsa-search/tests/a_word_is_found_with_its_endings.rs`**
  - the offer-count sweep now requires at least one offer to compare.
  - `the_two_together_cost_a_phrase_no_more_than_the_prefixes_did` — asserts the
    positions list is non-empty and both sides carry the same number of
    positions before zipping them.
- **`girsa/crates/girsa-search/tests/narrow_on_the_second_try.rs`**
  - the facet-count, exclusion, and scope-narrowing sweeps now assert at least
    one facet row was checked.
- **`girsa/crates/girsa-search/tests/the_ladder_never_widens_into_meaning.rs`**
  - the `Widened::widen` position sweep requires positions to exist.
- **`girsa/crates/girsa-app/tests/the_chain_is_rows_a_panel_can_draw.rs`**
  - `a_hop_off_the_start_has_no_parent_and_the_rest_point_at_one` now requires
    the walk to have produced hops; an empty walk used to pass the whole parent
    check.
- **`girsa/crates/girsa-link/tests/the_meforshim_are_on_the_daf.rs`**
  - `comments_on_points_from_the_commentary_to_the_sefer_it_comments_on` now
    counts the comments-on edges read and fails if none were examined.
- **`girsa/crates/girsa-mcp/tests/a_program_can_write_into_your_own_layer.rs`**
  - `a_correction_is_a_scanning_error_unless_it_says_otherwise` now asserts the
    correction layer has one patch before asserting every patch is OCR.
- **`girsa/crates/girsa-app/tests/two_columns_stay_together.rs`**
  - both segment loops now assert the fixture sefer actually has segments.
- **`girsa/crates/girsa-mcp/tests/a_program_gets_the_same_engine.rs`**
  - the commentator-register row sweep now requires at least one row.
- **`girsa/crates/girsa-fix/tests/the_queue_beats_the_editor.rs`**
  - `a_false_offer_is_counted_against_the_queue_and_every_offer_is_a_declinable_question`:
    replaced the tautological `(0.0..=1.0).contains(&rate)` assertion with a
    real count (`false_offers == 0` for the fixture context) and checks that
    `verify_context`'s return agrees with the state it stores.

## Skipped-when-missing data and swallowed errors

- **`girsa/crates/girsa-corpus/tests/the_commentators_are_a_register.rs`** —
  `the_real_catalogue_answers_the_two_acceptance_questions` printed "no
  catalogue" and returned `ok` when the corpus was absent. It is now
  `#[ignore = "needs the fetched corpus: ..."]` and panics if the ignored test is
  run without the file, matching the other corpus-dependent tests.
- **`girsa/crates/girsa-app/tests/manifests.rs`** and
  **`girsa/crates/girsa-app/tests/the_rules_this_repository_wrote_down.rs`** —
  source files that failed to read were silently turned into empty strings
  (`unwrap_or_default()`), which let a source sweep pass over an unreadable
  file. They now fail with the read error.

## Source sweeps given counters

- **`girsa/crates/girsa-app/tests/the_documentation_names_things_that_exist.rs`** —
  the `--bin`, `--example`, `-p`, relative-link, documented-invocation and
  window-tool sweeps now require at least one item to have been checked. The
  implementation relied on an `if let`/regex match that could stop matching and
  still report clean.
- **`girsa/crates/girsa-app/tests/the_shelf_build_order_is_written_once.rs`** —
  `every_venue_lists_its_steps_in_the_programs_order` no longer silently
  `continue`s past every venue; it counts the venues that actually list steps
  and requires all four (all four were verified by a local script to contain
  shell blocks listing the build tools).

## Product bugs

None were brought to light by these changes in the static review. I did not run
the Rust tests or the editor suite (per the writing-only brief), so a changed
test that would expose a product bug has not been executed.

## UI needed

None — no buttons or screens were added or changed.
