# knote3 — holes left in the note drawing (#480)

Branch `work/knote3`, worktree `~/.cache/ksav-crew/w-knote3`.
Writer-only pass: no `cargo`, `npm test`, `tsc` or build was run (the new and
changed tests are written and syntax-checked with `node --check`, not run).

## Bugs found and fixed

1. **A note a space away from its bracket was a note to the body box and not to
   the notes box (`ksav/app/src/ksav-lang.ts::drawStretch`, `renderInline`).**
   `spans.ts`/`docnodes.rs` let a space or tab between a call's name (or its
   argument list) and its `[…]`; `typst-syntax` does not (`directly_at`), and
   the engine's note index reads Typst's tree. So `#הערה [טקסט]` became a marker
   in the body box that no notes box ever listed — and an *unclosed*
   `#הערה [טקסט` put one marker over **the rest of the document** (`noteBody` →
   `unclosedBody`, which skips spaces). The drawing now asks whether arguments
   and bodies stand directly against the name (`attached`, `bodyAt`), for note
   commands, deferred markers, deferred bodies and a table cell, and leaves an
   unattached call as the text it is. The knote2 pass tested a bracket on the
   next line only.

2. **A pending notes list refused the writer's typing (`narrowing.ts::reaches`,
   `notes.ts::indexDescribes`).** `indexmirror.ts` installs the engine's rows a
   round trip after the edit, and `shiftIndex` refuses any edit carrying a
   markup character (`#`, `[`, `]`, `"` …) — so typing `#הדגשה` in a note in the
   notes box made `notesIn` answer the pending empty list, the box became an
   `empty` span, and `reaches` refused the *next* keystroke with "no notes
   here". Worse, after a failed request the mirror re-opens only on the next
   change, which was refused: the box never recovered. `Span.pending` now marks
   that state (the index has not described this text, as opposed to a scope
   that takes no notes) and `reaches` lets edits through it; the box redraws
   when the answer lands (`indexGeneration`). `narrowing.test.mjs`'s
   "no notes at all … refuses every edit" now installs an actual empty answer
   for its text, which is what that case means.

3. **An undo pressed in a notes box left the note open as raw markup in the
   body box (`paneview.ts::inHistory`, `ksav-lang.ts::withoutTyping`).** One
   document has one undo history and the primary box holds it, so undo in a
   notes box runs on the primary. That transaction carries the `undo` user
   event, which `typingHere` reads as the writer typing *there* — and the caret
   the undo leaves inside the note makes the body box stop chipping it (#479's
   reveal, in the wrong box). `withoutTyping` runs the command with the box's
   typing state left alone.

4. **Two whole redraws per keystroke in a notes box (`notes.ts::carryIndex`,
   `ksav-lang.ts::sameOutside`).** `carryIndex` bumped `INDEX_GENERATION`,
   which is the "another answer for this *same* text" signal: every carried
   keystroke looked like an index landing, and `proseMode` and `hiding` both
   redrew the whole sefer. And `sameOutside` compared the end of the body the
   edit's stretch begins inside of, so a letter typed in a note a notes box
   showed was a whole redraw as well. Both are performance, not drawing,
   defects — found while tracing "typing in the notes box"; both fixed and
   covered.

## Traced and already correct (now covered by the check)

- **All note commands and aliases**: every name in `NOTE_BODY_COMMANDS`, both
  spellings, incl. tiers א–ה (`#הערה_א` … `#tier2`), bands, pagebands,
  `#הערה_ב(דרגה)`, `#הערה_על_הערה` / `#subnote`, `#הערת_מקור` /
  `#sourcenote_stream`, `#הערת_תוכן` / `#contentnote`, `#הערה_זרם("זרם")` /
  `#stream_note`, and the English deferred pair `#note_named` + `#note_body`
  (22 notes, all drawn in some notes box, all markers in the body).
- **Every view and layout the derived window makes**: the body plus one notes
  box per series (two-series document: each box its own note only), and the
  extra depth-2 box of a document with notes on notes (inner note drawn as
  prose in the outer box and whole in its own).
- **Undo** in the notes box and in the body box; **paste** of a note into the
  prose and of markup into a note; a three-line wrapping note; a notes box
  scrolled down forty notes; blank lines in a note; notes in lists, tables,
  headings, nested and unclosed; a reopened window before the index lands.

## Not verified here

- `node --check` passed on `noteswriter.mjs`, `notewriting.test.mjs` and
  `narrowing.test.mjs`. The TypeScript was not compiled, and no unit test or
  browser rule was run (no `node_modules` in this worktree and the batch rule).
- The new browser checks assume local-engine timings already used by the file
  (`waitForTimeout(400)` after a change that makes the note index pending).

## UI needed (not built — one design pass)

- **Pending state wording.** A notes box whose text the engine has not
  indexed yet (a round trip, or a failed `notes` request) has no bodies and
  still shows the *empty* sentence `notesBoxEmpty` ("No notes here — this
  box's scope takes none"), which is untrue; it is now editable but says the
  wrong thing. Needs its own key/state ("still reading the notes" / "the note
  index did not answer"), which is a string in both languages plus a widget in
  `narrowing.ts::hiddenBy`.
- **The notes drawer** (`panelrows.noteList` / `renderNotesPane`) is still a
  list of one-line gists (`gist`, 42 letters) with the full note in an
  expandable field, not a WYSIWYG surface. If the owner's "note box that shows
  the first line" means the side drawer, it needs the same decision knote2
  raised.
- The pending box has no visible "still typing" feedback other than the
  sentence above: the note's own text is hidden behind the whole-document
  widget for one round trip.

## Commits

- `783cd7e8 fix(writer): a note a space from its body is not a note, and a pending notes list is not empty`
- `6470ae2d test(noteswriter): cover undo, paste, wrapping, scrolling, two series, nested boxes, aliases and spaced brackets`
- `65c2383d fix(writer): an undo asked for in a notes box does not leave the note open in the body box`
