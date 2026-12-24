# Task edloss report

Branch: `work/edloss` in `~/.cache/ksav-crew/w-edloss`.

## #487 — list argument-form offer drops text

Fixed in `ee5b6d14` (`fix(engine): withhold the list argument-form offer when it would drop text (#487)`).

- `bracket_lists` in `ksav/engine/src/edits.rs` now calls `bracket_list_keeps_its_text`
  before offering the argument form.
- The offer is withheld when the rewrite would lose anything: loose text before,
  between or after items; a second body on an item; item arguments of its own;
  or a list written with more than one body.
- `#רשימה[#פריט[אלף] #פריט[בית]]` is still offered and still converts.
- Test added in `ksav/engine/src/docmodel.rs` covering all three lossy rows from
  the issue plus the existing lossless case.
- Not run (cargo/build forbidden by the task): the engine test needs compiling
  with `cargo test` in `ksav/engine`.

## #485 — moving an inline note drops its tier command and arguments

Already fixed on this branch by `2a437ac4` (`fix(app): a note move rewrites only
the destination arguments (#485)`). Verified: `node test/run.mjs channels` in
`ksav/app` passed 328/328, including the four tests added for tier commands,
named arguments, and English spellings. No further code change.

## #483 — UAT.ksav shell heredoc footer

Already fixed on this branch by `30f0ac9b` (footer removed; `UAT.ksav` ends at
the closing `]` on line 131) and the workbook check exists in
`ksav/app/test/rules/uat.mjs`. Running `node test/rules/uat.mjs` passed the shell
leftover/end-of-file checks (16 passed); its one failure is unrelated to this
issue — two paths named by UAT rows, `ksav/app/test/lists.test.mjs` and
`ksav/app/test/markdown.test.mjs`, do not exist in this tree.

## Sweep of other rewrites, moves, conversions and wrappers

Commit `39aaf8af` (`fix(engine): keep item and cell arguments through list moves
and table re-renders`) fixes two further members of the same family:

- **List indent/outdent** (`indent_item`, `outdent_item`) rebuilt an item from
  its first body only, dropping item arguments and any further bodies. They now
  use the item's full source (`item_source`). Tests added in `edits.rs`
  (`list_moves_keep_the_items_arguments_and_extra_bodies`).
- **Table edits** (insert/delete row or column, toggle header row, move row or
  column, merge/split cell) re-render the whole table from each cell's first
  body and cell name, dropping cell arguments and further bodies. `TableCell`
  now carries `args` and `extra` bodies, and `cell_source` emits them. Test
  added to `table_edits_keep_the_cells_own_spelling`.

Checked and found not to drop text, arguments or item/cell bodies:

- `list`: `add`, `split`, `delete`, `set-kind`, `move` (whole item slices are
  moved) and `make` (typed markers are intentionally stripped).
- `heading`: `set_level`, `move`, `delete`, `make` (already kept arguments).
- `align`: wrapping/unwrapping only removes or rewrites the alignment wrapper.
- notes: `retargetNote`, `deferInlineNote`, `inlineDeferredNote`,
  `deferAllInlineNotes`, `inlineAllDeferredNotes`, `retargetRef`,
  `sortBodies`/`renumberNotes` preserve arguments and bodies.
- `commandedit`: hide/fold/comment toggles preserve the selected text.

Deliberate behavior noted but left alone: `commandedit unwrap` and
`headingedit unwrap` intentionally discard the wrapper's own arguments (refused
for fixed-level headings); `commandedit add-contents` trims leading whitespace
at the insertion point; table re-renders normalize table whitespace/line layout
while preserving text and arguments.

## Verification

- `ksav/app`: `node test/run.mjs channels` — 328 passed, 0 failed.
- `ksav/app`: `node test/rules/uat.mjs` — 16 passed, 1 unrelated failure
  (missing test paths named by UAT rows).
- Rust changes were written but not compiled or tested because the task forbids
  cargo/build. They need `cargo test` for the engine before merge.
