# gundo report — undoing a rejection must not delete a drawn link

Worktree: `~/.cache/ksav-crew/w-gfin` (branch `merge-finish`).
Rules followed: no `cargo build/check/clippy/test`, no `npm`/`tsc`, no push/gh/web/subagents; `cargo fmt --all` run in `girsa/`; tests written but **not run**; no `.comtai/` or tool files touched; no UI code changed.

## Commits (test first, then fix)
1. `4f034cbe` — `test(links): undoing a rejection on a drawn link must leave the link standing`
2. `93c09fa9` — `girsa-link: undoing a judgement leaves the link you drew standing`

## What changed
- `girsa/crates/girsa-link/src/repair.rs` — `Repairs::undo_named`:
  - A `Repair::Drawn` record is never tombstoned by undo. It is the edge's existence, not a statement about it; `Repairs::undraw` stays the only path that removes it.
  - On a pair that has a `Drawn` record, undo takes back the `Judged` record(s) only, so the panel's "Undo the rejection" does not also drop a `Pinned`/`Retyped`/`Reanchored` statement on that drawn link.
  - On a shipped edge (no `Drawn` record) behaviour is unchanged: one tombstone per statement under the key, removing all of them (the existing `the_links_on_this_line.rs` retype+judge undo assertion still holds).
  - Returns `Ok(false)` when nothing is undoable (e.g. a drawn link with no judgement), instead of claiming success while deleting the link.
  - Docs for `undo`, `undo_named` and `undraw` updated to state the split: undo retracts statements, undraw retracts the drawing.
- `girsa/app/src-tauri/src/commands/links.rs` — comment on the `"undo"` arm only; no behaviour/interface change (it already calls `undo_named`).

## Regression tests (written, unrun)
- `girsa/crates/girsa-link/tests/the_data_is_wrong_and_you_can_say_so.rs::undoing_the_rejection_of_a_link_i_drew_leaves_the_link_and_what_else_i_said`
  - Draws a link, pins it, rejects it, calls `undo_named` (the exact call the panel makes) and asserts the drawn link is still there, not rejected, same type/anchors, and the pin survives. Reopens `Repairs` from disk and asserts the tombstone killed the judgement and not the drawing. Asserts a second undo returns `false` and leaves the link. Then asserts `undraw` is what removes it.
- `girsa/crates/girsa-app/tests/the_links_on_this_line.rs::undoing_the_rejection_of_a_link_i_drew_leaves_it_on_the_line`
  - On the real fixture shelf: draws a link, rejects it via `judge_named`, undoes via `undo_named`, asserts `girsa_app::touching` still lists the drawn link and it is not rejected; then `undraw` removes it from the line.
- Existing related tests unchanged and still expected to pass:
  - `the_data_is_wrong_and_you_can_say_so.rs::a_link_that_is_wrong_can_be_rejected_and_is_not_shown_as_a_link` (shipped edge undo returns to untouched).
  - `the_links_on_this_line.rs` retype+confirm+reject+undo assertion (shipped edge: undo removes retype and judgement).
  - `shared_words_are_not_a_parallel.rs::a_drawn_parallel_the_reader_rejects_says_rejected_and_undraw_leaves_the_rejection` (undraw leaves the rejection standing).
  - `shared_words_are_not_a_parallel.rs::a_claim_the_reader_rejected_puts_nothing_side_by_side` (shipped edge undo restores comparison).

## Callers checked
- `Repairs::undo` (`repair.rs`): delegates to `undo_named`; same corrected semantics.
- Tauri `link_repair("undo")` (`girsa/app/src-tauri/src/commands/links.rs`): the only production caller; serves both the panel's "Undo the rejection" and its generic "Undo". With a drawn pair it now takes back the judgement only; on shipped links it behaves as before. No call-site change needed.
- Tests calling `undo_named`/`undo` (`the_links_on_this_line.rs`, `shared_words_are_not_a_parallel.rs`, `the_data_is_wrong_and_you_can_say_so.rs`): all reviewed against the new rule.
- MCP (`girsa/crates/girsa-mcp/src/tools.rs`): no tool calls `undo_named`, `Repairs::undo`, or writes a `Judged` record. The only related write is `undraw_link`, which already goes through `Repairs::undraw` (removes only `Drawn`, leaves every other statement standing, and reports that in its `note`). No MCP change was needed.

## UI needed
- None for this fix: the existing "Undo the rejection" call now does the right thing with a drawn link. (For the collected design pass: if the panel ever wants a distinct "undo everything said about this link" vs "undo the rejection only" on drawn rows, that would be a new action/call site — not required by this issue.)

## What is unsure / not checked by running
- Per task rules nothing was compiled or executed. `cargo fmt --all` in `girsa/` completed cleanly. Highest-risk compile spots: the `taken` closure borrow in `undo_named` and the new app test's use of `is_some_and` / `Anchor` equality — all written against signatures read in the tree.
