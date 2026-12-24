# gsave — data loss in Girsa's saved user data (notes, marks, corrections, settings, backups, updates)

Worktree: `~/.cache/ksav-crew/w-gsave`, branch `work/gsave` (base `e87fe87a`).
Writer-only pass: **no `cargo`, `npm test`, `tsc` or build was run**. `rustfmt --check` was run on the touched files; only the two newly written test blocks needed formatting (last commit). Every test named below is written and **unrun**.

## What was read (and what was already safe)

The whole personal layer: `girsa-personal` (`Log`, `store::open`, `beside::write`, `lock`),
the six log stores (`girsa-note` marks/collections/queries, `girsa-fix` corrections and
suspects, `girsa-link` repairs, `girsa-desk` documents), `girsa-note` notes (one `.md` per
note) and `since`, `girsa-scan` (`Scans`, `Words`, readings), `girsa-lane` (chosen/settings/
vectors), `girsa-corpus::import` (continuity, redirects, catalogue), `girsa-app` files
(session, arrangement, pinned, proof, starts, gedolah, lenses, book fonts/looks, language
hides, report, update), and the Tauri commands that write them (`yours`, `settings`,
`buffer`, `buffer`/`buffer_write_to`, `corrections`, `report`, `desks`, `panes`, `updates`).
Already safe and not redone: bespoke whole-file writes in `girsa-app` all go through
`beside::write` and move a damaged file aside; every `Log` store goes through
`girsa_personal::open` and compacts with `rewrite_after` (carries a second process's tail,
takes the lock); compaction/write races, torn UTF-8, tombstone replay, vetted update
manifest, and the corpus re-import redirect table all already have their fixes and tests.

## Fixed — one commit per finding, each with an unrun test

1. `5946ace1` **An unreadable personal catalogue was overwritten with the one work being saved**
   `girsa/crates/girsa-corpus/src/import/mod.rs` (`catalogue`), `girsa/crates/girsa-app/src/shelf.rs` (`Shelf::open`).
   `catalogue` read `personal/works/index.jsonl` with `unwrap_or_default()`: a permission error,
   a directory in its place, or a torn multi-byte character from a crash became the empty
   string, and the beside-and-rename write then replaced **every** work the reader wrote or
   dropped in with the single entry being saved. A missing file is still the first save;
   anything else is now returned as an `ImportError`. `Shelf::open` read the same file with
   `if let Ok` and said nothing, so a reader whose personal catalogue would not read simply saw
   their own seforim gone; that failure is now a trouble line naming the file.
   Tests: `a_catalogue_that_cannot_be_read_is_not_silently_replaced_by_one_work`,
   `a_catalogue_that_is_not_there_yet_takes_the_first_work`,
   `a_personal_catalogue_that_will_not_read_is_said_out_loud_and_not_taken_as_empty`.

2. `0b88b2db` **A scan page's corrections were rewritten in place, kept in memory when the write failed, and a damaged fixes file was overwritten**
   `girsa/crates/girsa-scan/src/words.rs` (`Words::save_fixes`, `fix`, `open`).
   `save_fixes` used `fs::write` (`O_TRUNC`) on `fixes.json` — the reader's corrections of the
   OCR are the one thing on a page the engine cannot produce again, and a crash or a full disk
   inside that window left the scan's whole correction list empty. It now writes beside and
   renames. `fix` pushed the correction into memory before saving, so a failed save reported an
   error about a correction the screen still showed as kept; it is rolled back. `open` reported
   a `fixes.json` that would not parse and left it for the next correction to overwrite; it is
   moved aside to `fixes.json.unreadable`, and a read error other than NotFound is reported
   rather than read as "no corrections".
   Tests: `a_correction_that_will_not_save_is_not_held_in_memory`,
   `a_damaged_fixes_file_is_moved_aside_rather_than_overwritten`.

3. `444643a3` **A damaged `scans.json` was left in place for the next paging to overwrite**
   `girsa/crates/girsa-scan/src/store.rs` (`Scans::open`). The page map is the reader's own
   work (pages they looked at and read the daf off); a file that would not parse was reported
   and then overwritten on the next `declare`. It is moved aside to `scans.json.unreadable`
   with the trouble line saying where it went, and a non-NotFound read error is reported.
   Test: `a_damaged_scans_file_is_moved_aside_rather_than_overwritten`.

4. `3bb30093` **A setting whose session file could not be written was answered `Ok(())`**
   `girsa/app/src-tauri/src/state.rs` (`State::try_save`), `commands/settings.rs`.
   `State::save` logs a failed write to stderr and returns nothing. For the scroll handler that
   is right; for a command that just changed a setting it meant the window drew the change
   applied, the command answered success, the file was never written, and the next start put
   the old value back with nothing having said so. `try_save` returns the refusal
   (`Code::ReadOnly` + the sentence) and the six settings commands (`set_look`, `bind_key`,
   `set_language`, `set_interface`, `set_text_size`, `set_mefarshim_size`) now use it.
   Test: `a_setting_that_could_not_be_saved_is_refused_and_not_answered_as_saved`.

5. `a560650f` **A forgotten document was dropped from memory before its tombstone was written**
   `girsa/crates/girsa-desk/src/documents.rs` (`Documents::forget`). A failed write left memory
   and disk disagreeing — the registry saying the document was gone while the file still had
   it — and a second forget answered `false` because the in-memory row was the only evidence.
   The tombstone now lands first, the order `remember` already keeps.
   Test: `a_forget_that_could_not_be_written_leaves_the_row_where_it_was`.

6. `15c980a4` `rustfmt` on the two test blocks written in this pass (no code change).

## Found, not fixed (recorded; no code change)

- **The remaining `State::save()` call sites still swallow a failed session write** (desks,
  panes, luach, mefarshim, cite, export, buffer_write_to, and the workspace reshapes in
  `lib.rs`). Same class as finding 4; `State::try_save` exists now and each command can be
  moved over where its signature is `Result<_, String>`.
- **Two windows of the app on one personal layer still lose each other's session changes**
  (whole-file last-writer-wins, the hazard `Log::rewrite` documents). A merge-on-save needs a
  decision about what "later" means for the session struct; not smuggled in here.
- **`girsa-lane`'s `Chosen::open` and `Settings::open`** report a damaged file and leave it in
  place; the next save overwrites it. Same move-aside rule as findings 2 and 3; neither file is
  a reader's writing (a lane selection / lane setting), hence left for a decision.
- **`Previous::on_the_shelf`** returns "no previous names" on any read error of a work's
  `segments.jsonl`; a re-import then mints ordinals from enumeration position and every anchor
  in that work is orphaned. This is documented behaviour in two places ("the names in a damaged
  file are not names worth keeping anyway") and changing it is an owner decision, not a bug
  fix — noted here because it is the largest remaining orphan-anchor path.
- **A note file with an unknown front-matter line** is reported on open and dropped on the next
  save (`Note::parse`/`to_text`). The parser reports it but the loss at save time has no
  notice; preserving unknown lines would change the note file format.

## UI needed (collected for the design pass)

- The settings panel should show the refusal sentence when `set_look`/`bind_key`/
  `set_language`/`set_interface`/`set_text_size`/`set_mefarshim_size` now return an error
  (a toast or the existing trouble line), and the control should go back to the saved value —
  the command no longer answers `Ok`, so nothing may treat the change as applied.
- When a personal file is moved aside to `*.unreadable` (`shelf.json`, `book-notes.json`,
  `pinned.json`, `fixes.json`, `scans.json`, …), the trouble sentence already names where it
  went; a place in the window that says "a file would not read, kept at …" with the path would
  make that recoverable without reading stderr.
- Same notice for the settings-save refusal above: the reader needs to know the setting was not
  kept before they close the window.

## Files changed

- `girsa/crates/girsa-corpus/src/import/mod.rs`
- `girsa/crates/girsa-app/src/shelf.rs`
- `girsa/crates/girsa-scan/src/words.rs`
- `girsa/crates/girsa-scan/src/store.rs`
- `girsa/crates/girsa-desk/src/documents.rs`
- `girsa/app/src-tauri/src/state.rs`
- `girsa/app/src-tauri/src/commands/settings.rs`
- `girsa/app/src-tauri/src/adapter_tests.rs`
