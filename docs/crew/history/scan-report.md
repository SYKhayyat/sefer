# Scan/notes migration report (ksav #238, #443, branch work/ds5-scan)

Worktree: `~/.cache/ksav-crew/w-scan`, branch `work/ds5-scan`.
Two commits, 2026-12-22. **No build, check, clippy, test, tsc or lint was run**
(the task forbade it); Rust files were parsed/formatted with `rustfmt --check`
(`--config skip_children=true`, because `lib.rs` drags in pre-existing
unformatted `model/*.rs`), TypeScript was only read.

## Item 1 — the scan service plus the client mirror: **PARTIAL** (engine + mirror DONE; TypeScript scanner NOT deleted)

Commit `ca04dfc5` — `fix(scan): the engine keeps the open document's scan edit by edit (#238, #443)`

Done:
- **Engine (`ksav/engine/src/scandoc.rs`, new; wired through the existing `scan`
  service in `scan.rs` when a request names a `doc`)**:
  - `{doc, text}` opens/replaces a document and answers the existing whole wire
    payload (`ScanWire`); `{doc, edit:{from,to,insert}}` (UTF-16) rescans the
    line(s) the edit touched and answers
    `{changed:true, text_length, head, tail, shift, window}` for the client to
    splice, or `{changed:false, ...whole payload...}` when unsafe; `{doc, close:true}`
    forgets it; `{doc}` reads it whole. Table is an LRU of 64 documents behind
    per-document locks, copied from `noteindex.rs`.
  - Typed facts (`Snapshot`, not a JSON tree) with a window splice mirroring
    `spans.ts`: ranges, closes, heads, frames (with the unclosed-frame length
    sentinel re-stamped), delims, strict/recovery comments, groups.
  - Safety: the old answer must be at rest on both line boundaries (no
    frame/comment/raw/string/group/close/head crossing), and the window's own
    answer must not run off its right edge unless the window reaches the
    document end; otherwise the whole text is scanned.
  - `scan_request` only delegates when the parsed JSON has a `doc` key, so the
    stateless `{text}` form and its exact key-list tests are unchanged;
    `services.rs` was not touched (merge-friendly with `work/ds4-ruled`).
  - Tests: `src/scandoc.rs` unit tests (snapshot payload equals the stateless
    answer over 8 documents; edit parity; astral UTF-16; unsafe fallback;
    unterminated window edge; 120 chained random edits; refusal/close) and
    `tests/scan_incremental.rs` (open equals stateless; one edit; astral edit;
    unsafe fallback; 50 chained random edits over every document in
    `fixtures/scan-oracle.json` compared field-for-field with a fresh stateless
    scan via the client's JSON splice; close/reopen).
- **Client (`ksav/app/src/scanmirror.ts`, new; `api.ts`/`transports.ts` gain
  `Backend.scanDoc`/`ServiceClient.scanDoc`; wired in `main.ts` next to
  `noteMirror`)**:
  - opens the document once, sends each transaction's edits in order (batched
    changes composed like `indexmirror.ts`), applies each changed-window answer
    through `spans.ts::applyScanEdit` or installs a whole fallback, and restarts
    from the whole text on a request failure or length mismatch. Only the answer
    for the text still on screen is remembered in the one-slot installed cache
    (`spans.ts::INSTALLED`), so a snippet scanned between keystrokes cannot
    evict the document.
  - `spans.ts`: added `ScanDocRequest/ScanWhole/ScanChanged/ScanDocAnswer` types,
    `spliceWire`/`spliceScan`/`applyScanEdit`, `installScan`, `cachedScan`,
    `carryScan` (plain-prose carry across a keystroke via the same splice, with
    node reuse and `editBetween`/`resumable` metadata), one-slot `INSTALLED`
    check in `scan()` and `cachedScan`/`delimiters()`. `scan()` also derives a
    prose edit against `INSTALLED` before falling back, so a synchronous reader
    between keystroke and plugin update still hits the splice.
  - Tests: `test/scanincremental.test.mjs` rewritten for the new contract (240
    chained window-splice edits through `scanWire`-produced window answers
    against `scanFromScratch`; carry reuse/tail-move/refusals; mirror open,
    edit, second edit, close; failure → reopen; unique default key).
    `test/services.test.mjs` gained the `scanDoc` CALLS row (its
    `every_backend_method_is_driven` check reads `api.ts` and would otherwise go
    red); `test/rules/ownership.mjs` classifies `scanmirror.ts` as transport;
    `test/rules/readers.mjs` READERS 43→44 and `test/boundary.test.mjs`
    READERS 84→85 (both noted as decisions in the commit).

NOT done (the reason item 1 is PARTIAL):
- **The TypeScript scanner is still in `spans.ts`**: `lexCore`, `lexical`,
  `LEX_CACHE`, `scanWire`, `scanUncached`, and the local windowed `rescan` +
  `spliceLex`/`spliceFrames`/`LEX_OF` all remain, and `scan(text)` still falls
  back to them on a miss. I restored them after first deleting them because
  many synchronous callers and tests have no backend to await:
  - **Synchronous scans of arbitrary strings** (not the open document):
    `notes.ts::noteFor`, `mode.ts` (`parseSnippet`, `rewrite`, `legalAt`,
    `insertionAt`), `lists.ts` line/`scan`, `headings.ts` snippet,
    `numbering.ts` snippet, `styles.ts`, `citation.ts`, `entity.ts`,
    `deferred.ts` (its own `scan(text)` seam, used synchronously by commands and
    `scrollmap.ts`), `plaintext.ts::plainText`, and the exported helpers
    `matchGroup`/`delimiters`. These cannot await the wire.
  - **Tests that call `scan(text)`/`scanDoc` with no backend**, including
    `drawcost.test.mjs` and `notesboxcost.test.mjs`, which depend on the local
    `rescan` producing `editBetween(was, now)` for incremental drawing/narrowing
    and on `kept * 3 > steps` ratios. Without local `rescan` those tests would
    fail broadly (I verified by reading their assertions, not by running them).
  - `engine/tests/scan_oracle.rs`, `app/test/rules/scanners.mjs` and
    `app/tools/emit-scan-oracle.mjs` still compare against `scanWire`; they go
    with the lexer deletion.
- So the typing path in the built app now uses the engine mirror first, but the
  old TS scanner/rescan is still present as the named fallback and owner of
  un-mirrored strings. "Never leave two answers" is therefore not yet true for
  the scan; the same answer exists twice until the callers/tests above move.

## Item 2 — the note index the same way, changed rows only: **PARTIAL** (delta answer + mirror DONE; TS walk kept as fallback)

Commit `5047c94e` — `fix(notes): the engine's note index answers changed rows only (#238, #443)`

Done:
- **Engine (`ksav/engine/src/noteindex.rs`)**: `Doc::answer` now answers an edit
  as `{length, from, removed, inserted, reparsed?}` — changed rows only; kept
  tail rows are the ones wholly after the edit and the client shifts them by
  the text's length change; rows the edit tore or changed are in the replaced
  stretch. Opening and the no-edit read (`Doc::answer_whole`) still answer
  `{length, notes}` unchanged (so `services.test.mjs`'s exact `{length:8,
  notes:[]}` row and Emacs's open-only use keep working); multi-edit/uncertain
  states fall back to the whole answer. Added a unit test (80 chained random
  edits over a document with inline, nested and deferred notes) that rebuilds
  the whole list from delta answers and compares with a fresh document.
  `tests/note_oracle.rs` rows helper now calls `answer_whole` (it holds the
  incremental cache to fresh parses, not the wire delta).
- **Client (`noteindex.ts`, `indexmirror.ts`)**: `NotesAnswer` is now
  `NotesWhole | NotesDelta`; `mirrorNotes` keeps the engine's own rows and text
  beside the installed index (so a delta is applied against exactly the rows
  the last answer described, not against a `carryIndex`-shifted copy), applies
  each delta in order (truncate at `from`, insert, shift kept tail by length
  change, including deferred `defFrom`/`defTo` only when >= 0), installs only
  for the latest document version, and reopens the whole text when a length or
  row count does not fit. `indexmirror.test.mjs` gained a delta-engine block
  covering insert + tail shift and remove + tail shift.
- **TypeScript incremental note index deleted**: `notes.ts` no longer has
  `indexAfter`, `BASE`, `resumable`, the `Indexed` fields, `wholeIndexCount`,
  `notesIndexedCount`, `notesFromNothing`, or the `editBetween`/`ownCopy`
  imports they used; `notesOf` now goes to the whole walk only. Deleted
  `app/test/noteindexcost.test.mjs`, which fenced exactly the deleted TS
  incremental index (and was the only reader of those counters); its role moved
  to the engine delta reconstruction test.

NOT done:
- **The TS whole-document walk (`wholeIndex`, `inlineSpan`, `parentOf`,
  `arrange`, `unclosedBody`, and the deferred pairing in `deferred.ts::scan`)
  remains** as the fallback for a document no engine answer has described yet
  (a snippet, half-typed string, first frame before the mirror answers, and
  most unit tests). `notesIn` still calls it on a miss, so the "which notes"
  question still has two implementations until the walk and its callers' test
  dependence are retired. `notes.ts` is still classified `model` under #443 in
  `ownership.mjs`, and the expected-red rows in `test/rules/expected.mjs` are
  untouched.

## What is left, in order

1. **Snippet/arbitrary-string scan without the TS lexer.** Decide the shape
   (see owner decisions) and convert the synchronous callers listed above, or
   give the mirror a pre-warmed cache for the snippet strings the registries
   produce. Then delete `lexCore`/`lexical`/`scanWire`/`scanUncached`/`rescan`/
   `spliceLex`/`spliceFrames`/`LEX_OF` from `spans.ts`, `matchGroup`/`delimiters`
   fallbacks, and the `engine/tests/scan_oracle.rs` +
   `app/test/rules/scanners.mjs` + `emit-scan-oracle.mjs` oracle; move enough
   parity coverage into engine tests (the engine's own `scan_incremental` and
   `scan_service` already hold the stateless and stateful forms).
2. **Test harness for synchronous consumers.** Rewrite `drawcost.test.mjs`,
   `notesboxcost.test.mjs`, narrowing/draw tests (and any other test that
   assumes local `rescan` yields `editBetween`) to drive `scanmirror` with a
   fake engine or to install an engine-shaped window answer, as the rewritten
   `scanincremental.test.mjs` does. Until then deleting local `rescan` turns
   those tests red.
3. **Retire the TS note walk** (`wholeIndex` et al) after moving
   `noteindex.test.mjs`, `notecommands.test.mjs`, `channels.test.mjs`,
   `deferred.test.mjs`, `subrange.test.mjs`, `panelrows.test.mjs` and the cost
   tests off direct `notesIn(arbitraryString)` calls; then replace
   `emit-note-oracle.mjs`/`tests/note_oracle.rs` with the edit-independence
   property, corpus invariants, and the hand-written hostile documents the
   issue audit asked for *before* deleting the oracle. Remove notes.ts's
   `notesIn` fallback; `carryIndex`/`shiftIndex` stay (the issue decision record
   says so, and `noteshift.test.mjs` holds them to the walk).
4. Remove the red rows for the two `view` entries and lower `UNOWNED` /
   `UNOWNED_MODULES` in `owners.mjs` (`expected.mjs` red list shrinks) once
   each copy is actually gone.
5. Possible later follow-up: `scanmemo.ts`'s async `backend.scan(text)` still
   uses the stateless whole scan for lints/preview/export warnings; it could
   reuse the mirror's installed scan or the stateful doc instead.

## Anything I am unsure compiles (not run)

- **Rust**: all changed files parse as far as `rustfmt` can tell, but no
  `cargo check`. Specific spots I would re-read first:
  - `noteindex.rs::Doc::answer`: borrow/NLL of `lines`/`utf16`/`to_json` around
    the later `self.whole_value(...)` and `self.sent = ...`, and the
    `if let (Some((old_len, old_rows)), [change]) = (&sent, changes.as_slice())`
    slice-pattern ergonomics (`&usize`/`&Vec<NoteRow>`/`&Change`).
  - `noteindex.rs` new unit test's delta reconstruction (JSON field casts) and
    the `Doc::edit` UTF-16==char assumption (the test document has no astral
    characters, so that holds).
  - `scandoc.rs` `Snapshot::of` partial moves out of `Facts`/`Option<Facts>`
    (`rec.comments` and `rec.delims`), `Iterator::partition` type annotation for
    `(Vec<Delimiter>, Vec<Delimiter>)`, and the `request` `match` arm returning
    `Result<Arc<Mutex<DocScan>>, String>` from two differently-borrowed branches
    of the document table.
  - `scandoc.rs` tests: `json!` macro via `use super::*` (same as existing
    noteindex tests), refutable let-else on `Reply`.
  - `tests/scan_incremental.rs`: `&Value` indexing/casts in the test-local
    splice, and the `next()` FnMut closure borrowing the seed.
- **TypeScript**: no `tsc`. Specific spots:
  - `spans.ts` new block: generic `spliceList`/`spliceWire` inference,
    `ScanDocAnswer` narrowing in `scanmirror.ts`, `ScanWhole & { changed?: false }`
    assignments to `ScanWire`, optional `remember` parameters, and the
    `MARKUP_CHAR` regex literal (I had to re-escape `\\`/`/`/`[`/`]` by hand).
  - `spans.ts` restored `rescan`/`spliceLex`/`spliceFrames` chunks are
    byte-for-byte from `e4bd09bc`, inserted before `MARK_OF`/`EDIT_OF` (they
    reference them only at runtime), and the new `spliceList`/`spliceScan` code
    sits beside them; `noUnusedLocals` could still object to something in the
    joins (for example `Lex`-related helpers if a path became unused).
  - `indexmirror.ts`: `NotesAnswer` narrowing via `"inserted" in answer`, the
    `answer: NotesAnswer | undefined` try/catch guard, and `shiftRow`'s spread
    of `deferred` (`defFrom`/`defTo` `-1` preserved).
  - `noteindex.ts` exported union types are types only (modulesurface does not
    count types); `scanmirror.ts` exports are read by `main.ts` and the test.
  - `test/scanincremental.test.mjs` and the new block in
    `test/indexmirror.test.mjs` are plain `.mjs`, so no type check, but they
    are unrun; the `engineAnswer` helper assumes no astral characters in its
    fixtures (they are all Hebrew/ASCII) and mirrors the engine's safety rules
    by hand.
  - `ownership.mjs`/`readers.mjs`/`boundary.test.mjs`: I raised `READERS` to 44
    and 85 for the new transport module and classified `scanmirror`; I did not
    run the fences, so if another counter in `rules/` counts modules or
    imports, it will need the same one-line raise.
  - `services.test.mjs`: added the `scanDoc` CALLS row using service label
    `"scan"` (two rows share the label, different driven methods) because the
    test looks up `SERVICE_PATH[service]` by the label and `scanDoc` is the same
    `/scan` service.

## UI changes needed

- **None made and none needed for what is in this commit**: both mirrors are
  wired as editor extensions; the local fallbacks keep the first frame and
  un-mirrored strings behaving as before, so no layout/button/panel change.
- **When the local lexer/walk is deleted in the follow-up, a UI/behaviour
  decision is needed**: before the engine's first answer for a document (or
  for a snippet), synchronous readers have nothing to read. `scanmirror`/
  `indexmirror` currently only install into the cache and do not trigger a
  re-render when an answer arrives for a text whose first frame was drawn from
  the fallback. Either (a) keep an explicit "pending" empty answer and add a
  refresh callback on install (`refreshPanes`/`updateContextBar` style), or
  (b) block showing panes/lints until the open answer lands. That is a visible
  behaviour change and belongs to the deletion commit, not this one.

## Decisions the owner must make

1. **How a synchronous scan of an arbitrary string is answered once the TS
   lexer is gone.** The engine wire is async, and `noteFor(snippet)`,
   `mode.parseSnippet`, `deferred.scan(text)` and friends are synchronous on
   the insertion path. Options I can see: (a) make those callers async with a
   pending state (largest change, touches every insertion/key path); (b) warm
   engine scans for the bounded set of registry snippets at boot and keep a
   client cache, accepting that ad-hoc strings (a title typed into a form, a
   unit test's literal) have no scan until answered; (c) keep a small
   deliberately-narrow client scanner for strings below a size threshold and
   report that as an explicit exception to #443 (I did not do this; the current
   code is effectively the whole old scanner as fallback). My recommendation is
   (a) for document-shaped callers and (b) for the registry snippets, with the
   threshold-free engine as the only answer.
2. **Whether the local `rescan` may be deleted together with rewriting the
   cost tests to a fake scan mirror**, or whether the owner prefers a
   transitional `scan(text)` API that returns a *pending* scan (`undefined`/
   empty) and a refresh hook rather than keeping the fallback. This decides
   whether the next commit is a test-harness rewrite (+ a UI refresh callback)
   or a broader synchronous-caller refactor.
3. **Note delta wire shape for any non-app client.** I kept the whole answer
   shape unchanged (no discriminant) and made the delta recognizable by
   `inserted` only, because `services.test.mjs` pins the open answer to
   `{length, notes}` and Emacs/minigui only open/close. If another client ever
   sends `{doc, edit}`, it must apply `{from, removed, inserted}` and shift its
   kept tail by `length - oldLength`; confirm that is acceptable or ask for a
   versioned/discriminant field.
4. **`scanmemo.ts`**: keep the async stateless `scan` for lints/preview/export
   warnings, or route it through the stateful document service/mirror? It is
   out of the typing path but still a second call shape against the same
   service; I left it untouched.
5. **Oracle deletion order** for the note index: the issue audit recommends
   adding the hostile corpus documents (three notes deep, a deferred body
   inside a nested note, note spanning a block) and converting the oracle to
   engine-vs-engine property + invariants *before* deleting the TS walk. That
   fixture was not added here.
6. **Engine window breadth**: the stateful scan only takes the incremental
   path when the old answer is at rest on the edit's line boundaries and the
   new window is not open-ended. Edits inside unclosed frames/comments/multi-line
   groups fall back to a whole scan (correct, and matching the old TS safe-newline
   rule), so the typing path's speedup on a malformed sefer (e.g. `biurim-tos`
   if it has an open frame before the caret) depends on how often that happens.
   If the owner wants those incremental too, the engine needs to carry the
   safe-newline set/lexer state forward rather than recomputing line boundaries
   from the snapshot alone.
