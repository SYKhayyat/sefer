# kwarn report — #386 and #387

## State found

The worktree `w-kwarn` (branch `work/kwarn`, HEAD `63ae6f13`) **already contains the
complete implementation** for both issues, from three commits:

- `0a3bd489` — fix(notes): warn when a heading migration leaves a note on the page before (#386)
- `a463d8cd` — fix(engine): every Typst span is read in the source's bytes
- `30f14dcc` — fix(engine): the page span walk keeps its context in one struct

The check requested by the brief ("first check the tree does not already warn") was
inverted: the tree already warns, so nothing was redone or duplicated.

## What is in the tree

- `ksav/engine/src/notepages.rs` — new module, 332 lines, documented for both
  `#386` and `#387`. It detects **any** note whose entry page is before its marker's
  page, which covers both layout faults with one rule:
  - entry page from the note's own prose spans in the laid-out pages;
  - anchor page from `notemarks::note_markers_by_page`, falling back to the nearest
    printed prose beside the call;
  - gated by `may_have_notes(&shape)` so a document without notes pays almost nothing;
  - emits a bilingual `warning` (`Diagnostic`, severity `"warning"`) with line and
    character column, naming both pages in Hebrew and English.
- `ksav/engine/src/layout.rs:801–806` — calls the check through the existing
  diagnostics path (`diagnostics.extend(...)`), no new UI.
- `ksav/engine/src/notemarks.rs` — `note_markers_by_page` records the 1-based page of
  each inline marker.
- `ksav/engine/src/diagnostics.rs` — `Offsets` and `body_range_of` supply the
  span-to-body-byte mapping used by the page walk.
- `ksav/engine/tests/pdf_document.rs:290–387` — tests:
  - `a_note_left_behind_by_migrating_headings_is_named_with_both_pages` (#386)
  - `a_note_left_behind_by_a_relayout_is_named_with_both_pages` (#387)
  - `a_note_in_its_place_is_not_warned_about` (no false positive)
- `decisions/2026-12-22-typst-sticky-restore-leaves-notes.md` — decision record for
  the upstream Typst fault.

## Verification

Per the writer-only task rules, no `cargo`, build, clippy, test suite or `tsc` was run,
so the tests above are **written, not run**. I read the call signatures and visibility
against `diagnostics.rs`, `noteindex.rs`, `notemarks.rs`, `layout.rs` and `parse.rs`;
the wiring matches. Working tree is clean and all files are committed.

## UI needed

None. The warnings ride the existing diagnostics list, so the editor's diagnostics
surface, `ksav` CLI output and Emacs client display them with no new buttons or
screens.

## Notes

- No new commits were made in this pass: the branch already had the finished work.
- Skipped gates: all cargo gates (forbidden by the brief — batched later).
