# knote2 — what still showed A or B after the earlier note-writing fix

Branch `work/knote2`, worktree `~/.cache/ksav-crew/w-knote2`.

## Bugs found and fixed

1. **A (notes box raw / not drawn) when the engine's note index lands after
   the box was drawn (`ksav/app/src/ksav-lang.ts::proseMode`).**
   `docs/indexmirror.ts` installs the engine's rows a round trip after the text
   exists. `narrowing.ts` rebuilds `hiding` when `indexGeneration()` changes,
   but `proseMode` kept the decorations made from the pending `EMPTY` list: with
   an empty `pieces` list `inSight` filtered every decoration out, so a saved
   window's notes box showed the note source raw (bold/list/heading markup
   undrawn). Fixed by recording the index generation in `Basis` and redrawing in
   `proseMode.update` when it has moved. A notes box created before the answer
   (saved panes, arranged window, reopened document) now redraws drawn and
   editable when the answer lands.

2. **B (body box still shows note text) for notes inside a rendered table
   (`ksav-lang.ts::renderInline`).**
   Tables are rendered as an HTML grid (`TableWidget`) by `renderInline`, which
   recursed into the first body group of every node. A note command in a cell
   had no `INLINE_TAG`, so its body prose was emitted straight into the cell —
   the body box showed the note's text in the grid and no marker. Deferred
   markers/bodies in a cell leaked their raw arguments/prose the same way.
   `renderInline` now recognises note commands, deferred markers and deferred
   bodies and emits a `<sup class="pm-fn">` marker, skipping the whole call
   (closed or unclosed).

3. **A (notes box not WYSIWYG / not editable) for a note inside a table
   (`ksav-lang.ts` table widget).**
   With the note in scope the notes box still built a block `TableWidget` over
   the table, covering the note body the box exists to show and edit. The table
   widget is now skipped when a shown note body (`opened(...)`) lies inside the
   note's tables. The narrowing gaps already hide the rest of the table, and the
   note body is drawn as prose.

4. **Stale unit test (`ksav/app/test/notewriting.test.mjs`).**
   It was written before the note index became engine-only and never installed
   rows, so every `narrowedTo(...).pieces[0]` would now be undefined. Rewritten
   on `test/noterows.mjs` (`inline`, `deferred`, `install`), and extended with:
   a note in a table (grid carries a marker, not the prose), the index landing
   after the notes box was created (`noteIndexLanded` redraws it drawn, with
   bold), and a pending/failed answer (body box still chips from the scan; notes
   box shows no raw list).

## Cases traced and already correct (covered by tests)

- All note commands the engine indexes (footnote, endnote, margin, side right
  and left, `הערת_גיליון`, `הערת_מקור`, `הערת_תוכן`, `הערה_זרם`, `מראה_מקום`,
  tiers/bands, and the English spellings `fnote`, `endnote`, `sidenote`,
  `tier2`): engine rules and `NOTE_KINDS` agree; body box chips, notes box draws.
- Multi-line bodies and blank lines inside a note: both boxes handle the whole
  body range.
- A note whose `[` starts on the next line: Typst's parser (`directly_at` in
  `typst-syntax`) does not allow whitespace before the argument list and neither
  does `spans.ts`; it is plain text in both boxes, and the browser check now
  pins that it is not chipped.
- Nested notes, notes in lists, deferred markers/definitions, unclosed notes,
  long wrapping one-line notes, notes in headings, scrolled-in off-screen notes:
  verified unchanged and covered in `test/rules/noteswriter.mjs`.

## Pending / failed engine answer — UI needed (not built)

- While the engine's note index has not answered (first round trip, or a failed
  `notes` request, which leaves the mirror `lost` until the next edit), a notes
  box has no pieces and renders the empty "no notes here" sentence over the
  whole document. This does **not** show A or B (the body box still chips every
  note from the scan), but it claims the document has no notes. An honest
  "still reading the notes" / "the note index failed" state in the notes box
  and the notes pane needs a design pass.
- The side notes pane is still the plain first-line list (not WYSIWYG); the
  WYSIWYG surface is the narrowed notes box. If the owner's "note box which
  shows the first line" refers to that pane, it needs the same UI decision.

## Verification

- Writer-only pass: no `cargo`, `npm test`, `tsc` or build was run.
  `node --check` passed on the two changed `.mjs` test files. The changed
  TypeScript was not compiled here and the unit/browser tests are unrun.
- Commits:
  - `acadcade fix(writer): redraw a notes box when the engine's index lands and never draw note prose in a table`
  - `1d7e75f3 test(noteswriter): cover blank lines, tables, headings, channels, wrapping, next-line brackets and a reopened window`
  - `2fef39a3 test(noteswriter): cover the remaining note channels and skip table grids over a shown note`
