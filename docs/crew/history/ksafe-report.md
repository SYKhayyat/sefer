# ksafe report — ways a writer loses work

Worktree `~/.cache/ksav-crew/w-ksafe`, branch `work/ksafe`, base
`f601ea73` (already carries the earlier ksave persistence fixes).

Writer-only rules were followed: **no `cargo` build/check/clippy/test, no `npm test`,
no `tsc`, no eslint, no build of any kind**. I only ran `node --check` on the
edited `.mjs` test files. Every Rust/TS change and every test below is otherwise
**unrun and untypechecked**.

## Fixed — one commit per step

### `a27366b1` — a document already known to differ keeps its conflict across a switch
`ksav/app/src/watch.ts` (`markOpened`), `ksav/app/src/docswitch.ts` (`openDoc`).

`openDoc` recalled the binding after the text was on screen and called
`watch.markInSync(next.id, b)`. That unconditionally replaced the remembered
stamp — including the `CONFLICTED` sentinel `markConflicted` writes when Ksav
has *seen* the file differ. So:
- switch away from a conflicted document and back, and the conflict was erased;
- the "keep Ksav's copy" answer in `openBound` raced that async tail and the
  conflict was usually erased almost immediately after it was recorded;
- the next autosave then overwrote the other copy with no prompt, which is the
  exact silent loss `watch.ts` exists to stop.

`markOpened` records a first stamp only when there is no belief yet, and leaves
an existing verdict (conflict or otherwise) alone. Test added in
`ksav/app/test/watch.test.mjs`: a conflicted document stays `changed` after
`markOpened`, and a fresh document still gets its first stamp.

### `94f7d6fe` — reopening a changed file shows the chosen disk copy and keeps the old text
`ksav/app/src/fileui.ts` (`openBound`, `showChosenBody`, `keepBeforeReplace`).

`openFile` calls `docBoundTo` and lands in `openBound` when the picked file
already belongs to a library document. Two loss bugs there:

1. When that document is already the open one, `enterDoc(id)` returns immediately
   ("already the document on screen"). The store was updated to the disk text
   (or read fresh for a file-backed document), but the editor kept Ksav's older
   text — and the next save wrote the old text back over the file the writer had
   just chosen to take. `showChosenBody` now replaces the editor body when the
   document is current.
2. Taking the file replaced the Ksav copy with no safety snapshot. It now calls
   `keepBeforeReplace(id, stored.body)` first (which uses the target document's
   own body when `openBound` matched a document that is not the current tab, and
   refuses to replace if the history write failed), and marks the file saved and
   in sync afterwards.

### `e507cc1c` — a background file save stops on a document switch and reports a failed write
`ksav/app/src/save.ts` (`autosaveToFile`).

The 30-second timer captured `runtime.currentBinding` first, awaited permission
and the stamp, and only then called `text()`. A document switch in that window
made it write the *new* document's text into the *old* document's file, and it
cleared the dirty flag of whatever document happened to be current. Both are now
guarded by `samePlace()` after every await, and `markFileSaved(docId)` names the
document the write belongs to.

The catch block was deliberately silent, so a full disk or a lapsed permission
left the bound file drifting behind the editor with no notice. It now calls the
existing `reportSaveFailure(e)` banner; a later successful write clears it.

Test added (`ksav/app/test/save.test.mjs`): a switch inside the text callback
aborts the write, nothing reaches the old binding, and the old document stays
marked unwritten.

### `7898e653` — closing a tab with unsaved text leaves a synchronous rescue
`ksav/app/src/crash.ts` (`clearFor`), `ksav/app/src/save.ts` (`wireUnloadGuard`,
`saveNow`, `autosaveToFile`).

`beforeunload` / `pagehide` / `visibilitychange` only fired `void saveNow()`,
which starts an IndexedDB transaction the browser is free to abandon when the
page goes away. For a library document there was also no prompt (by design), so
the last edit inside the 600 ms debounce could be lost on a normal tab close.
The leaving hooks now park the unsaved text synchronously with `crash.stash`
before starting the async flush. The rescue is removed as soon as a real save
lands (`clearFor`), so an ordinary close leaves no recovery offer; if the flush
was abandoned, `offerRecovery` offers the unsaved text on the next launch.

Tests added (`crash.test.mjs`: `clearFor` clears only the rescued document;
`save.test.mjs`: `pagehide` with unsaved text leaves a rescue with the document
id and a landed save clears it).

### `6c6fc98b` — a structural edit is its own undo step
`ksav/app/src/runtime.ts` (`editDoc`).

CodeMirror groups edits inside its 500 ms input window into one history event.
A structural command run right after typing was merged into the typing before
it, so one Ctrl+Z removed the paragraph as well as the operation the writer
meant to undo. `editDoc` (the funnel every structural/rewrite operation
dispatches through) now adds `isolateHistory.of("full")`.

Test added (`ksav/app/test/undo.test.mjs`): typing followed immediately by
`runtime.editDoc`, undoing once leaves the typed text intact and a second undo
takes back the typing.

### `5b22dc70` — a save from another window refuses instead of overwriting the document
`ksav/app/src/docs.ts` (`StorageConflictError`, `WRITER`/`seenRev`, `putDoc`,
`rememberConfig`, `rememberLayout`, `appendToBody`, `KsavDoc.rev/writer`),
`ksav/app/src/diagnostics.ts` (bilingual sentence).

Two browser windows on one library keep their own in-memory copies and write the
whole IndexedDB record. The later save silently replaced the other window's text.
Records now carry an internal `rev` and `writer`; `putDoc` reads and writes in
one transaction (`store.updateMany`) and throws `StorageConflictError` when
another writer moved the revision since this window last read or wrote it. Writes
from the same window (a page-setup change beside a save) are allowed to
serialize normally. The existing save-failure banner reports it and
`diagnostics.ts` names it in both languages; the refused text stays in the editor
and can be copied out from the banner's backup button. The revision tokens are
not part of the `.ksav` file format (`serializeDoc` picks its fields).

Test added (`ksav/app/test/docs.test.mjs`): a record rewritten by another writer
makes the next save reject with `StorageConflictError` and the other writer's
body remains in the store.

### `8fa88d5f` — a failed library save does not get a saved status line
`ksav/app/src/fileui.ts` (`saveFile`).

`fileText()` flushes the library copy through `saveNow()`, which reports a failed
write through the banner but does not throw. `saveFile` then set
`savedToLibrary` / `savedInBrowser` with an `ok` status anyway — so a full store
was reported as a successful save in the one sentence the writer reads. The
library-only routes now check `save.currentFailure()` and show that failure in
the status line instead.

### `73dc2160` — keep the replaced copy's own history when opening another document's file
`ksav/app/src/fileui.ts` (`keepBeforeReplace`).

A follow-up to `94f7d6fe`: `openBound` can match a library document that is not
the current tab. Calling `keepCurrentText()` there snapshotted the *current*
document, not the one about to be replaced. `keepBeforeReplace` snapshots the
target document's stored body when it is not current, and refuses to replace if
the history write fails.

## Already right, checked and left alone

- `src-tauri/src/lib.rs` `write_beside` / `write_new`: temp beside target, pid +
  sequence, read-only target refused before rename, mode preserved, fsync, symlink
  followed. `ksav_write_file`, `ksav_save_file`, `ksav_save_export`,
  `ksav_layout_write` all use it. Failed disk writes throw and reach the banner.
- `files.ts` `saveTo` throws the disk's refusal and only returns `false` for
  `path-not-allowed`; browser handle writes throw; `saveAs`'s write is outside
  the cancel catch.
- `docs.ts` `putDoc` writes asset bytes before the document record; the sweep
  grace window is in place; `store.ts` resolves on transaction `oncomplete` and
  maps quota failures to `StorageFullError`.
- `save.ts` `saveNow` serialises the queue, checks `watch.checkFile` before a
  background file write, and clears `unsavedChanges` only by generation.
- `fileui.ts` `reloadFromDisk`, `saveBoundFile`, `saveFileAs`, and
  `snapshots.ts` `keepCurrentText` keep the safety copy before destructive
  replaces.
- Multi-file includes: `engine/src/include.rs` only splices text (no file
  writes); missing/cyclic/deep parts are reported, not silently dropped;
  `compile.ts::includedParts` reads through `docs.getDoc` and memo keys on the
  library `updated` stamp; no loss path found beyond the cross-window case now
  guarded by the revision token.
- `ksav/editors/emacs/ksav.el` `ksav--write-file-atomically` (from the earlier
  ksave pass) covers the Emacs wrapped-file save. `ksav--unwrap` clears the undo
  list and modified flag so undoing an open cannot restore the JSON wrapper.

## Found and not fixed

- **Two browser windows conflict has no resolution UI.** The save now fails
  loudly and preserves the other window's record, but the writer cannot choose
  "keep mine / take theirs" in place; they can copy the backup from the banner or
  reload the document. Needs a product decision and UI.
- **CRLF is still normalized to LF by the editor** (CodeMirror), so a Windows
  `.ksav` opened and saved changes line endings; text is not lost.
- **A lapsed browser handle permission stops file autosave silently**
  (`hasWritePermission` returns false in the timer). The library copy still saves
  and the unsaved dot stays, but nothing says the `.ksav` on disk is no longer
  being updated; a "file autosave paused — click to grant" notice is needed.
- **Include chapters are resolved by title when compiling.** Renaming a chapter
  leaves `#כלול("old title")` pointing at nothing until the writer edits the
  main document; the chapter itself is not lost, but the preview loses it with a
  diagnostic rather than a rename-time warning. A design pass could offer to
  update include lines on rename.
- **Tauri `write_beside` uses `std::fs::rename`**, which on Windows does not
  replace an existing destination in older Rust std behaviour. If Windows is a
  shipped target this should be checked with a real build (a RemoveFile + rename
  fallback or `ReplaceFileW`); not changed here because it needs platform
  verification I could not run.
- **`docs.init`'s metadata-only record** (`putFileMetadata`) does not take part
  in the revision check, so two windows on one desktop file can still race on
  layout metadata; the file text itself is protected by the stamp watch.

## Checks run / skipped

- Ran: `node --check` on `ksav/app/test/watch.test.mjs`,
  `ksav/app/test/save.test.mjs`, `ksav/app/test/crash.test.mjs`,
  `ksav/app/test/undo.test.mjs`, `ksav/app/test/docs.test.mjs`.
- Not run: `cargo` anything, `npm test`, `tsc`, eslint, any bundle/build. All TS
  edits (watch.ts, docswitch.ts, save.ts, crash.ts, fileui.ts, runtime.ts,
  docs.ts, diagnostics.ts) are untypechecked, and the new tests are unrun.

## UI needed (for the design pass; none added)

- **Second-window conflict resolution**: when `StorageConflictError` is raised,
  a notice with "reload from storage / keep this copy and replace theirs" rather
  than only the save-failure banner.
- **File autosave paused / permission lapsed** notice for a browser handle
  binding.
- **Include rename warning** (offer to update `#כלול("…")` lines when a document
  that others include is renamed).
- Possibly a visible recovery notice for the normal-close rescue when the
  async flush did not land (the existing `recoveryOffer` chrome notice already
  covers it; no new screen required).
