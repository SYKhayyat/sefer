# khunt2 report

Worktree: `~/.cache/ksav-crew/w-khunt2`, branch `work/khunt2`.
No build, compile, test runner, or typecheck was run (writer-only task). Only `node --check` was run on the three edited `.mjs` test files. Tests were added unrun.

## Fixed

### 1. Deferred-note deletion lost the marker when the body stood first, and removed prose between marker and body
Commit `ce940eff` / follow-up `3b8abb64` — `ksav/engine/src/edits.rs`.

`noteflow` operation `delete` for a deferred note:
- If the body definition appeared before its marker, it deleted only the definition and left the `#הערה_בשם(...)` marker.
- If the marker and body were apart, it deleted everything between them, including ordinary prose.
- `change_between` compared raw bytes and could stop inside a multi-byte UTF-8 character (`א` and `ב` share the first byte), slicing at a non-boundary.
- The deferred deletion now removes the two ranges separately and preserves the text between them. `change_between` backs up to shared character boundaries.
- Added unit tests in `edits.rs` (`change_between_keeps_its_offsets_on_character_boundaries`, `noteflow_deletes_a_deferred_body_standing_before_its_marker`).

### 2. Pinned-note title read words using UTF-8 byte offsets as UTF-16 offsets
Commit `c2ba6c93` — `ksav/engine/src/docmodel.rs`.

`narrowing_request` (`op: "note"`) passed the note's byte offsets `n.body_from`/`n.body_to` straight into `words::words`, whose range is UTF-16. On Hebrew documents this picked the wrong range (often an empty or refused one), so the pinned note's title was wrong or blank. It now converts with `byte_to_utf16`, matching every other service edge.
- Added unit test `a_pinned_note_title_reads_the_words_of_its_own_body`.

### 3. Async editing answers were applied after the writer had typed (stale document / lost edits)
Commit `ca1f8dc2` — app sources and tests.

- `ksav/app/src/editoracts.ts`: all `asks` callbacks now verify the document still equals the text the ask was made over before dispatching offsets or whole-document rewrites. Previously a deletion, hide, fold, list make, contents insert or entity edit answered while the writer typed would overwrite the typed document or splice at stale offsets.
- `ksav/app/src/deferred-editor.ts`: `jumpDeferred` drops a deferred jump answer if the document changed while awaiting; otherwise a missing-body answer rewrote the document from the old text.
- `ksav/app/src/notenav.ts`: `deleteIntoNote`, `followIntoNote` and `followMarker` drop `noteflow` answers whose offsets belong to a text the writer has since changed; `deleteIntoNote` also guards the fallback key against a changed document.
- Added unrun tests in `test/editoracts.test.mjs`, `test/deferrededitor.test.mjs`, `test/noteflow.test.mjs`.

## Not fixed / notes

- No compile/type errors were touched (left for `kcheck` per task).
- Tests were not executed; `cargo test`, `npm test`, `tsc` and build were deliberately skipped under the writer-only rule.

## UI needed

None. These fixes change only editing-service behavior and async guards; no new buttons, panels, dialogs, or other UI changes are needed.
