# kheads — Ksav #64 and #68, engine side

Worktree `~/.cache/ksav-crew/w-kheads`, branch `work/kheads`.
One commit on top of `63ae6f13`: `f61a9209`.

## What the tree already had (not redone)

The engine side of both issues was already in the base tree, from the merged
`work/ds8-linked` and `work/klink` branches:

- `ksav/engine/src/linked.rs` (`24fe9adc`, then `52172ee2` with the orphan-last
  rule and the #68 resolving tests): `base_order`, `explicit_order`,
  `sort_commentary`, `note_plan`, `transfer_headings`, the `linked` service
  (`POST /linked`, five ops: `base-order`, `explicit-order`, `sort`,
  `note-plan`, `transfer-headings`), and the unit tests.
- Wiring, all present here: `lib.rs` `pub mod linked`, the `services.rs` row,
  `facts.gen.json`, generated `app/src/services.gen.ts` /
  `app/public/sw-services.gen.js` / `editors/emacs/ksav-services.el`,
  `app/src/api.ts` types + `Backend.linked`, `app/src/transports.ts`,
  `app/test/services.test.mjs` row, root `README.md` and
  `editors/emacs/README.md` rows, `ksav-linked` in `ksav-engine.el`.
- The old TypeScript `app/src/linked.ts` and its test are deleted; the boundary
  `READERS` ceiling is 75 in this merged tree.

Because the implementation was there, nothing of it was rewritten.

## What was still broken in this merged tree (the one change made)

`Scan::new` in `linked.rs` called `scan_pass(text, false)` and used the returned
positions directly as byte offsets — it slices the document (`&text[a..b]`), builds
the call tree from `heads`/`closes`, and passes the ranges to `words::markup_of`,
all in bytes.

The shared lexer merged in this tree (`ksav/lex`, #443) records every position in
**UTF-16 code units**, not bytes. `ksav/engine/src/words.rs` already converts its
scan back with `to_byte_offsets`, and its comment says why; `linked.rs` did not.
On Hebrew text (2 bytes, 1 UTF-16 unit) every reference range and every unit range
would therefore point at the wrong place; after an astral character (4 bytes, 2
units) `&text[from..to]` would not even be on a character boundary and the linked
tests would panic.

Commit `f61a9209` — **fix(linked): the linked scan reads the lexer's UTF-16 offsets
as bytes (#64, #68)**:

- `linked.rs` imports `to_byte_offsets` from `crate::scan` and calls it on the
  strict facts, and on the recovery facts when `needs_recovery`, before
  `words::markup_of` and `docnodes::nodes` (the same two conversions `words.rs`
  makes).
- New test `astral_text_before_a_reference_does_not_shift_it_or_the_sort`: a base
  text with an emoji before its `#עוגן` anchors — asserts the reference's `from`
  and the text its range slices out, sorts two emoji-carrying paragraph units by
  set linkers (`moved: 2`, ranks, second sort is a no-op), and asserts the
  service's `base-order` `from` is the UTF-16 count (shorter than the byte offset).

No other module in `linked.rs` touches scan offsets; `noteindex::Rules::app()`,
`commands::COMMANDS`, `docnodes` (`nodes`, `split_args`, `Role`, `lang_of`,
`byte_to_utf16`, `utf16_to_byte`), `services::Reply` and `words::{markup_of,
plain_text_in}` all exist with the signatures this file uses in the merged tree.

## What was checked, and what was not

- **Not run, per the writer-only rules:** `cargo build`, `cargo check`,
  `cargo test`, `cargo clippy`, `npm test`, `tsc`. The engine's tests, including
  the new one, are **written but unrun**; a later batch compiles and runs them.
- **Run:** `rustfmt --edition 2021 ksav/engine/src/linked.rs` (parses and formats
  cleanly, no reformatting of other lines), `git diff --check` (clean).
- No metered tools, web search, subagents, push or `gh` were used.

## UI needed (no UI changed; collected for the one design pass)

Carried from `link2-report.md` and `klink-report.md`, still open:

1. **Linked commentary panel** on the commentary document: choose the base text
   (`base`); list the units with an editable ordering title (`options.linkers`,
   falling back to anchor/heading); preview `moved`, the text and the `unlinked`
   list (dangling vs orphan) before applying; scope range control; unit level
   selector; the footnote-interweave toggle (`reserve` default vs `append`) with
   the channel name and the `#ערוץ(…)` declaration shown, stating that the base
   text's note numbers do not change; apply as one undoable edit whose name
   carries the interweave flag; store the flag as a document setting.
2. **Transfer-headings controls** on the sorted commentary: shared base text,
   `levels` multi-select, base `scope`, `shift`, preview of `inserted`/`skipped`,
   and a **Regenerate** action that strips `// ksav:from-source` and rewrites;
   wording that the copy is a draft and that a copied heading is never read back
   as a unit title.
3. Labels/status strings in `i18n-he.ts`/`i18n-en.ts`, and a browser/UAT journey
   for sort → preview → apply, an orphan/dangling unit, reserve vs append, and
   transfer/regenerate. The Emacs door `ksav-linked` is a plain callable; any key
   or command over it belongs to the same pass.
