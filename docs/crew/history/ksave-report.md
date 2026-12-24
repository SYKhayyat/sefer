# ksave report — persistence hunt (saving, opening, autosave, recovery)

Worktree `~/.cache/ksav-crew/w-ksave`, branch `work/ksave`, base
`63ae6f13` (already holds khunt's `store.update` fix for config/layout writes).
Writer-only: **no cargo build/check/clippy/test, no npm test, no tsc** was run.
Ran: `node --check` on the two edited `.mjs` test files, and one emacs batch run
of the new ert test (see Checks). Every `.mjs` test and every Rust/TS change
below is otherwise **unrun**; the TypeScript has not been through a compiler.

Earlier report read first: `pi/khunt-report.md` — its fixed items are in this
tree, its "found and not fixed" items include three in this same area; one of
them (`pushSnapshot` concurrency) and one adjacent (`collectAssets` sweep) are
fixed here.

## Fixed — one commit per step

### `32130779` — a snapshot push and a history clear each land in one transaction
`ksav/app/src/store.ts:247` (`delMany`), `:286` (`updateMany`),
`ksav/app/src/docs.ts:814` (`pushSnapshot`), `:787` (`clearHistory`).

`pushSnapshot` read the whole `HistoryRecord`, appended, then wrote the record
and its `docId#latest` pointer in two further transactions. Two pushes at the
same moment (the auto-snapshot timer and a take-before-restore, or two windows)
read the same list, and the later write dropped the other's snapshot; the
pointer could name a snapshot the record no longer held. `clearHistory` deleted
the two keys one at a time, so a push could land between them and leave the
pointer over a history that was gone.

`store.updateMany` reads one record and writes any number of them inside one
readwrite transaction (same abort/throw handling as `update`); `delMany` deletes
several keys in one. Both callers are now a single step. IndexedDB serialises
readwrite transactions on one object store, so the two pushes now see each
other's write. Tests added (unrun, `ksav/app/test/docs.test.mjs`): two simultaneous
pushes keep both snapshots and the pointer names the newest of them; clearing
takes the newest pointer with it.

### `746e83e1` — the library is rebuilt when the cached index disagrees with the store
`ksav/app/src/docs.ts:866` (`indexIsStale`), used in `init`.

`init` rebuilt the localStorage index only when it was **empty**. Two windows
each write that cache from their own in-memory list: a document created in one
window is in IndexedDB and missing from the other window's next index write, and
the next launch believed the non-empty cache — the sefer was in the store and
not in the library, with no door in the app that could reach it. `indexIsStale`
compares the cache against `keys(DOCS)` (keys only, no bodies deserialized) and
rebuilds on any disagreement. Test added (unrun): a non-empty index missing a
stored document is rebuilt and both documents are listed.

### `9894a40f` — the asset sweep leaves alone a blob a save is about to name
`ksav/app/src/docs.ts:460` (`pendingAssets`), `:471` (`ASSET_GRACE_MS`),
`:915` (`collectAssets`), `fileAssets`, `putDoc`.

`putDoc` writes asset bytes before the document record that references them (the
right order), so there is a moment in which a blob is in `assets` with nothing
naming it. A sweep in that window — another document's save, a delete, an asset
removal, or another tab of the same library — deleted the blob, and the record
then pointed at an image that was gone.

Blobs now carry the time they were written; sweeps skip hashes this window has
written but not yet committed (`pendingAssets`, cleared when the record write
settles, either way), and an unreferenced blob is only swept once older than
`ASSET_GRACE_MS` (5 minutes). A blob from before the timestamp existed has no
`at` and is swept exactly as before. Test added (unrun): a fresh unreferenced
blob survives a sweep, a stale one is swept.

### `bd9d3537` — a restore does not replace text its safety snapshot failed to keep
`ksav/app/src/snapshots.ts:90` (`keepCurrentText`), `restoreSnapshot`;
`ksav/app/src/fileui.ts` (`reloadFromDisk`); `ksav/app/src/gitui.ts`
(`restoreCommit`).

All three doors called `takeSnapshot(true)` before replacing the editor's body.
`takeSnapshot` returns `false` for two opposite reasons — nothing changed since
the newest snapshot, and the history write failed — so a failed write (a full
store) was read as "already kept" and the writer's current text was replaced
with no copy anywhere. `keepCurrentText` answers only the question a destructive
replace asks, and all three doors now abort the replace when the answer is no
(the failure banner has already been raised by `reportSaveFailure`). Tests added
(unrun): an already-stored text counts as kept and the restore proceeds; a
newly edited text is snapshotted before it is replaced.

### `ce75bb41` — attaching writes the document in the save queue and with the live text
`ksav/app/src/save.ts:256` (`serialized`), `ksav/app/src/assets.ts`
(`attachAsset`).

`attachAsset` wrote the document record straight through `docs.putDoc`, outside
the queue `saveNow` serialises itself through, carrying `doc.body` as it stood
when the file was picked — behind the editor whenever typing was still inside the
600 ms debounce. A save carrying the newer text could land first and be
overwritten by that older copy: every character typed since the previous save,
gone. `serialized` runs a document write in the same queue; `attachAsset` now
puts the editor's text on the document before queueing. Test added (unrun) in
`test/save.test.mjs`, plus a source fence in `test/docs.test.mjs` that the direct
`docs.putDoc` call in `assets.ts` does not come back.

### `adfd0eb0` — a note filed into its companion document appends in one transaction
`ksav/app/src/docs.ts:666` (`appendToBody`), `ksav/app/src/noteschooser.ts`
(`runErrand`).

`runErrand` read the companion document's whole record, appended to the body it
had read, and wrote the record back — two transactions. A save of that companion
landing between them was overwritten with the older body (the note that had just
been filed lost) or the append overwrote the save. `docs.appendToBody` does the
read and the write in one transaction and answers `false` for a file-backed (or
missing) record, which still takes the read-file / write-file path. Test added
(unrun): the append lands at the end of the stored body; a file-backed record is
not appended to in the store.

### `243feea9` — a wrapped `.ksav` is written beside and renamed over (Emacs client)
`ksav/editors/emacs/ksav.el:290` (`ksav--write-file-atomically`), used by
`ksav--wrap-on-save`.

`ksav--wrap-on-save` wrote the file with `write-region`, which truncates the
target and *then* writes — a full disk or a crash mid-write leaves a truncated
sefer. The new helper writes a neighbour in the same directory, keeps the
document's own permissions (or the default file modes for a new one), renames
over it, and removes the neighbour on failure — the shape the desktop shell
already uses in `app/src-tauri/src/lib.rs::write_beside`. Test added **and run**:
`ert` test `ksav-a-save-writes-beside-and-renames-over` passes under
`emacs -Q --batch` (content written, mode kept at `#o640`, no `.ksav-saving-*`
left). The other elisp tests that need a running engine still fail here for the
same reason they always do (no `ksav` binary on PATH).

### `9afd1e79` — refactor: the writes array in `pushSnapshot` is typed explicitly

## Already right, checked and left alone

- `ksav/app/src-tauri/src/lib.rs` `write_beside` / `write_new`: temp beside the
  target with pid+sequence (`#299`), read-only target refused before any rename,
  mode preserved, fsync of file and directory, symlink target followed. `save_file`
  / `layout_write` / `dictionary_write` all go through it. `ksav_read_file` uses
  `read_to_string` (non-UTF-8 file fails loudly, nothing lost).
- `docs.ts` `rememberConfig` / `rememberLayout` already one transaction (khunt).
- `save.ts` `saveNow` / `autosaveToFile` stand down on an external file change,
  and the `editGeneration` counter keeps `unsavedChanges` truthful across a
  keystroke landing during a write (`#177`). `flushSaves` is awaited by every
  export, Open, Save-As and switch before storage is read.
- `docs.ts` `putDoc` writes assets before the record, and legacy inline/blob
  records still read and refile.
- `store.ts` resolves on `oncomplete`, so "saved" means committed, and maps
  quota failures to `StorageFullError`.
- `crash.ts` / `applifecycle.ts` recovery offer compares against the open
  document and the rescued document id before offering, so a clean autosave does
  not re-offer a duplicate; a dismissed offer is cleared.

## Found and not fixed

- **Two browser windows on the same IndexedDB document.** Each tab keeps its own
  in-memory copy and its own 600 ms debounce; `putDoc` writes the whole record
  with no base-version check, so the later writer silently replaces the earlier
  one's text. Fixing it needs a revision token on the record and a
  conflict answer on the save path (and a way to tell the writer); a UI
  decision, so left for the design pass.
- **A flush on the way out still races the tab closing.** `beforeunload` /
  `pagehide` / `visibilitychange` call `saveNow()` (an IndexedDB transaction),
  which the browser is free to abandon when the page goes away, and `crash.ts`'s
  synchronous localStorage stash only runs on a *thrown* error, not on a normal
  close. A synchronous last-chance stash (`crash.stash` on `pagehide` when
  `hasUnsavedChanges()`) would close it; it changes what the next boot offers
  (a recovery notice after an ordinary close), so it needs a product decision.
- **Line endings are normalized by the editor, not preserved.** A CRLF `.ksav`
  opened in the browser (CodeMirror normalizes to `\n`) is written back with LF.
  Text is not lost, the file's line endings change. Preserving them needs an EOL
  field on the document and a serialize step; not attempted.
- **Tauri shell writes the file read as UTF-8 via `read_to_string`.** A file with
  a BOM opens with the BOM in the body (JS `parseDoc` strips it on `trimStart`,
  the Rust reader strips one BOM), but a UTF-16 `.ksav` (some Windows editors
  save that) fails to open with an OS error rather than being decoded. Loud, not
  silent loss; out of scope here.
- **`collectAssets` across tabs is a grace window, not a lock.** A blob younger
  than `ASSET_GRACE_MS` is never swept; a blob written by a very slow save that
  takes longer than five minutes to commit its record could still be swept by
  another tab. Accepted as a bound; a real fix is a cross-store transaction.
- **`ksav/config`/`layout` writes vs. a file-backed document.** `rememberLayout`
  on a file-backed record writes the metadata record's layout field fine, but
  the beside-file `ksav_layout_write` is best-effort (failure silent by design);
  a layout lost on a read-only folder is not reported. Same as before, noted.

## Checks run / skipped

- Ran: `node --check ksav/app/test/docs.test.mjs`,
  `node --check ksav/app/test/save.test.mjs`; `emacs -Q --batch` ert run of
  `ksav-a-save-writes-beside-and-renames-over` (passed).
- Not run (writer-only rules): cargo build/check/clippy/fmt/test, `npm test`,
  `tsc`, eslint. All new `.mjs` tests and every TS change are **unrun and
  untypechecked**. The new `store.updateMany` / `delMany` / `docs.appendToBody` /
  `save.serialized` / `snapshots.keepCurrentText` / `assets` queueing have not
  been compiled.
- `ksav--write-file-atomically` was exercised only through the new ert test; the
  `ksav--wrap-on-save` path that calls it needs an engine to run.

## UI needed (for the design pass; none added)

- **Second-window conflict notice**: a banner/dialog when another window changed
  the same document since this one loaded it, with "keep mine / take theirs".
- **Close-with-unsaved notice / crash-stash on close** if the pagehide stash is
  adopted: the existing recovery notice wording would cover it, plus a way to
  dismiss it (already exists: recoveryDiscard).
- No new buttons or screens were added by any commit here.
