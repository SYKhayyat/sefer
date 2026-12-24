# uatnotes — using the notes as a writer, what is broken

Worktree `~/.cache/ksav-crew/w-uatnotes`, branch `work/uatnotes`.
Repros in `ksav/app/test/rules/uat-uatnotes.mjs` (each case named in the entry).
Run: `KSAV_DEV_URL=http://127.0.0.1:7878 KSAV_CHROMIUM=/etc/profiles/per-user/shaul/bin/google-chrome node test/rules/uat-uatnotes.mjs`

The app under the repro is the worktree's `dist/` served statically with the API
proxied to `ksav serve 127.0.0.1:7901`. Engine: the release binary.

## 1. A first open of a document with notes shows no notes box

**Symptom.** Open a document with a footnote when nothing is stored from an
earlier session (first open, or any reload after `ksav.settings.tabs` is gone).
The window is the body box alone in writer mode: the note is a marker in the
body and there is no notes box at all, so the note's text is nowhere on screen.
The tree the app has in memory *does* hold the split by then (`settings.tabs`
shows body + notes), it is just never drawn. A second reload shows the box,
which is why the same flow usually looked fine.

**Cause.** `docswitch.noteIndexInstalled` re-derives the window when the engine's
note index lands (the first draw is made from the pending empty index, which
describes no notes). It called `panestate.setPaneTree(next)` and then
`rememberPanes`. `setPaneTree` only assigns the module variable — it draws
nothing (`panestate.setTree` is the one that calls `paneWiring().rebuildPanes()`).
The comment beside the call states `setPaneTree` "rebuilds the panes itself"; it
never did.

**Fix.** `panestate.redrawTree(next, saveLayout)` — sets the tree, rebuilds the
panes, remembers and forgets closed panes, and (unlike `setTree`) does not ask
the engine to compile, because the text has not changed. `noteIndexInstalled`
uses it. Commit `fix(app): draw the derived notes box when the note index lands`.

**Repro.** `uat-uatnotes · first open: the notes box is on screen, with the
note whole in it` — failed before, passes after.

## 2. Selecting a note's text in the notes box and pressing Backspace does nothing

**Symptom.** In the notes box, select a note (Ctrl+A on the note, or Shift+Home from the end of its first line) and press Backspace. The selection stays and the document is unchanged. Delete removes it; typing replaces it. Same in any box holding a note.

**Cause.** Backspace/Delete in a note box go through `notenav.deleteIntoNote`, which asks the engine's `noteflow delete-into`. The engine holds the key at the edge of a note's inline command (`unwrap_range` returns `Hold` for any position at `bodyFrom` of a note), and `deleteIntoNote` obeyed the hold even when the writer had a selection. An empty selection at the edge may be a place to hold; a selection is not.

**Fix.** `apply` in `notenav.deleteIntoNote` only treats `hold` as swallowed when the selection is empty; with a selection the key falls through to the editor's own `deleteCharBackward`, which deletes it. (Engine-side note for whoever owns `edits.rs`: `delete-into` could answer no-hold when `from != to`; the app no longer needs it to.)

**Repro.** `uat-uatnotes · select a note in the notes box and Backspace removes it` — failed before, passes after.

## 3. The note key followed at once by typing loses the note or puts the words in the prose

**Symptom.** Press Ctrl+Shift+F at the caret and start typing immediately. Two outcomes, both wrong: the marker arrives after the typed letters (text in the prose, empty note after it), or the insertion is dropped altogether because the doc changed during the round trip. Typing survived only if the writer waited for the notes box to take focus.

**Cause.** `insertSnippet` awaited the engine's `insertedit plan` before doing anything, and `applyNotePick` awaited `snippetAtNow` before `editDoc`. `insertSnippet`'s guard then discarded the insertion if anything had been typed while it waited. Even when the marker did go in, the caret was still in the body box where a note is drawn as a marker chip, so the next key went outside the note.

**Fix.** A snippet the pure rules recognise as a note (`notes.noteFor`) now goes straight to `applyNotePick` without the plan round trip. `applyNotePick` writes the marker synchronously (`noteMarker`/`applyPick`; the shelf is only a warm cache). After the edit it finds — or, for a document that had no notes box yet, opens — the notes box for the note's depth and series and puts the caret and focus there at once, instead of waiting for `followIntoNote`'s engine answer. The pending note list lets that caret stand where the edit left it.

**Repro.** `uat-uatnotes · footnote key then typing at once: the words are in the new note` and `…: the notes box shows the new note` — failed before, pass after.

## 4. A second footnote opens a duplicate notes box, and typing lands in the previous note

**Symptom.** With a notes box already on screen, Ctrl+Shift+F somewhere else in the body. A third box appears — a second "הערות" beside the first, both showing the same list — and the writer's next letters go into the *previous* note, not the new one.

**Cause.** The note index has not caught up with the insertion yet (`carryIndex` refuses an edit carrying `#`/brackets and `notesIn` answers empty/pending). `notenav.shows` judged a box by `narrowedTo`, whose provisional list has only the old notes, so the existing notes box looked like it did not show the new note and `enter` opened another. In a pending list, `makePaneView`'s selection clamp snapped the caret to the last known piece (the old note), and `hiddenBy` hid the new note's text.

**Fix.** `notenav.shows` accepts a pending list whose scope takes the new note (depth and series) as showing it; `makePaneView` does not clamp a caret into pieces while the list is pending; `narrowing.reaches` allows an edit while pending; `hiddenBy` draws nothing (shows the text) while pending and redraws the list when the index lands.

**Repro.** `uat-uatnotes · a second footnote: still one notes box` and `…: typing lands in the new note, not the old one` — failed before, pass after.

## 5. "This note" from a notes box reports the note is gone

**Symptom.** In the notes box, pane picker → "this note" (ההערה הזאת) → Writer: the new box opens saying "this note is gone — its marker was deleted" although the note is in the document. The document never got the `מזהה:` pin.

**Cause.** `modeline.openThisNote` dispatched the pin change through the notes box's own editor. A notes box is narrowed to note bodies, and the pin insertion lands in the marker head (outside the body), so `changeReachesOut` refused it with "this box edits one note at a time". The scope was still created with the fresh id, which no note in the document carried.

**Fix.** The pin change is dispatched through the primary view with the forwarding guard on, so it reaches the document and is recorded once in the one history.

**Repro.** `uat-uatnotes · this note opens a box holding the note, not a 'gone' message` and `…: opening a note in its own box writes its pin into the document` — failed before, pass after.

## UI questions (not changed)

- The depth-1 notes box shows a nested note's body as ordinary text (the same words also appear in the depth-2 box); it is not drawn as a marker chip. Whether a parent note's box should show the child's prose or only its marker is a design question.
- A tiered note's header reads `הערה_ב 1` — the raw command name as the series label. The series name for tier commands may want its own display name.
- After a note is deleted the notes box is closed when the derived layout is reapplied; there is no dangling empty box.

## 6. A pinned one-note box stops typing after End or a click beside the note

**Symptom.** Open "this note" in its own box (a box with scope one note). Press End, or click in the empty part of the line beside the note text, then type. Nothing goes in; the box is silently refusing every key. Clicking exactly on the note text works.

**Cause.** The box is narrowed to the note body, and the hidden text around it shares the same visual line, so End (logical end of the document) and clicks in the blank part of the line land outside the span. `makePaneView`'s "keep the caret in the piece it left" guard (for a list of notes) handled `span.pieces` only; a single pinned note has no pieces, so the selection was left outside and `changeReachesOut` refused every edit with "this box edits one note at a time".

**Fix.** The same clamp for a `span.kind === "note"` span: a selection outside the note body is pulled back to the nearer edge before it is applied. The note box now keeps typing after End and after a click beside its text.

**Repro.** `uat-uatnotes · a pinned one-note box keeps the caret in its note: End then typing adds to the note`.

## 7. After a note key and typing at once, the notes box shows the whole source forever

**Symptom.** Press Ctrl+Shift+F and type without waiting. The note itself is fine, but the notes box beside the body never becomes the note list: it shows the whole document as raw source (`פתיחה #הערה[חדשה]אמצע סוף.`) and stays that way until another key is typed somewhere.

**Cause.** The note index mirror rejects an edit answer it cannot apply (for the batched insertion + typing its `length` was missing and the check failed) and sets `lost`, but it only reopens the document on the writer's *next* edit. Meanwhile the notes box was drawn from the pending stand-in, and the insert-and-type batch is exactly an edit `carryIndex` refuses (it carries `#`/brackets), so nothing shifted the index over it.

**Fix.** `indexmirror.mirrorNotes` reopens the document as it stands (`open(latest)`) when a delta cannot be applied or the whole answer disagrees, with a small retry limit so a permanently disagreeing engine cannot loop. The notes box redraws as the list as soon as the whole answer lands.

**Repro.** `uat-uatnotes · footnote key then typing at once: the notes box draws the note list, not the whole source` — failed before, passes after.
