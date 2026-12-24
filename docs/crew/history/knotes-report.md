# Knotes report — the whole-document note index is the engine's (#238, #443)

Branch `work/knotes`, two commits:

| commit | what |
| --- | --- |
| `ae45b6c7` | `test(engine): the note index stands on its own oracle (#238, #443)` — rules/shapes/chooser-writes tests in `engine/tests/note_oracle.rs`; the oracle fixture's documents frozen; `emit-note-oracle.mjs` regenerates only the rules |
| `03a1e299` | `fix(view): the note index is the engine's; the TypeScript walk is deleted (#238, #443)` — `notes.ts::wholeIndex`/`notesOf` and helpers deleted, `notesIn` reads the installed engine rows (empty = pending), fenced rows lowered, tests migrated |

Writer-only pass: **no** `cargo`, `npm test`, `tsc`, esbuild or build was run.
`node --check` passed on every changed `.mjs` and `.ts` file (Node 24 parses the
TS syntax too); `rustfmt --check` was looked at for `note_oracle.rs` (the file
also carries pre-existing unformatted hunks from `0a234f70`, so it was left
unformatted for the batch). Everything below is **unrun**.

## What moved

- **Deleted from `app/src/notes.ts`:** `wholeIndex`, `notesOf`, `inlineSpan`,
  `arrange`, the `parentOf` walk, the `seriesOf` import. `notesIn(doc)` answers
  with the rows `indexmirror.ts` installed for that text; a text no answer has
  described reads `EMPTY`, a frozen empty list — the named pending state.
  `installIndex`, `carryIndex` and `shiftIndex` (the prose carry the decision
  record keeps in the view) stay. `unclosedBody` stays: it is a lexer-fact
  reader the drawing (`ksav-lang.ts`) uses, not an index builder.
- **New `indexGeneration()` in `notes.ts`** (bumped by `installIndex` and
  `carryIndex`). `narrowing.ts`'s `LISTS` memo now keys on it as well as the
  text, because the engine's answer landing replaces a pending empty list for
  the *same* text. Without it the notes box would have cached the empty list
  until the text changed. (`narrowing.ts` is the other writer's row — this is
  the one-line cache-invalidation the deletion needs, nothing else in it.)
- **The pane takes no scan:** `renderNotesPane()` in `rowlists.ts` (no
  `scanned?`), `main.ts`'s pane refresh no longer passes it; the notes renderer
  reads `notesIn(doc)`.
- **Engine tests (`note_oracle.rs`)** for the rule coverage the view's tests
  used to get by asking the TS walk: every body command is one note with a
  body in its own stream (or the default); a stream command names its channel;
  an inline note and its deferred spelling index the same rows; the shapes the
  view pinned (bracket in a string, half-typed note, note in a note, English
  marker and its `kind:`); and the markup the chooser writes is indexed as
  notes (`note-insertions.json`, `note-layouts.json`). The edit-independence
  property and hostile documents from `0a234f70` are untouched.
- **Oracle frozen:** `note-oracle.json`'s `docs` are the answers the retired
  walk was recorded giving; `emit-note-oracle.mjs` no longer calls `notesIn` —
  it keeps the frozen docs and still generates `note-rules.json` (and the
  fixture's `rules` field) from `noteIndexRules()`.
- **Fences:** `notes.ts` leaves the model list and the document-reader
  population: `ownership.mjs` `notes` classification removed and the notes
  question's `view` emptied, `owners.mjs` `UNOWNED` 15→14 and
  `UNOWNED_MODULES` 12→11, `readers.mjs` `MODEL_OF_VIEW` 12→11 and
  `READERS` 40→39, `test/rules/expected.mjs` owners notes row removed,
  `boundary.test.mjs` notes debt entry reworded (issue 443; it still imports
  `spans` for note edits/args). Verified by inspection only.

## Tests

New `test/noterows.mjs`: `inline(...)`, `deferred(...)`, `carried(...)`,
`install(doc, rows)` — rows a test writes for the text it wrote, installed in
the slot `notesIn` reads. Nothing in it parses markup; what is a note is the
engine's rule, tested in Rust.

Migrated off `notesIn(arbitraryString)` (each installs or carries the rows it
asks about): `noteindex`, `notecommands`, `channels`, `deferrednotes`,
`deferred`, `deferrededitor`, `noteflow`, `notelangs`, `writer`, `structure`, `subrange`, `layouts`,
`panelrows`, `contextualtabs`,
`narrowing`, `indexmirror` (fake engine rows), `drawcost`, `notesboxcost`,
`paneRefresh` (shape assertions updated, timer now times `notesIn` vs a scan).

Where coverage moved rather than stayed in TS:

- `noteindex.test.mjs`: the engine-side rule checks are in `note_oracle.rs`;
  the TS file keeps rules-vs-view (`opensNoteBody`, `seriesOf`, default).
- `noteshift.test.mjs`: parity with `notesOf` is gone with the walk. It now
  holds `shiftIndex` to its own documented boundary rule, offset/prose/order
  invariants, and the carried-share floor, over the frozen oracle rows.
- `deferrednotes.test.mjs`: the corpus equivalence oracle became the engine
  test over hand-written inline/deferred pairs (corpus pairs could not be
  generated without the walk); the deferral round-trip, lint and rewrite
  checks stay.
- `notesboxcost.test.mjs`: the 300-document random bracket-soup block (which
  read note ranges from a live index) is replaced by four explicit documents
  with installed rows; the narrowing `listAfter` scenarios now install the
  rows each edit would leave (the test stipulates the engine's answer) and the
  generator docs/rows are built together. Weaker than before on note-set
  changes (rows are stipulated, not computed) — stated in the file.
- `indexmirror.test.mjs`: the carry block's fake engine builds one fixture row
  rather than calling the deleted walk.

## What is not done / left

- **The benchmark and measurement tools still name deleted functions:**
  `tools/bench-structure.mjs` imports `notesOf` (and `outlineOf`, already
  deleted by the outline move) and `tools/measure-browser.mjs` /
  `measure-typing-path.mjs` import `notesFromNothing` (already deleted in
  `5047c94e`). They were stale before this pass; not touched (repairing them
  needs a decision on what a "notes" row measures now — the read is O(1), the
  engine open is the cost).
- Engine `note_oracle.rs` formatting (`rustfmt` diff includes pre-existing
  hunks); left for the batch.
- Nothing was compiled or test-run, so TS type errors are possible in the new
  test code (`.mjs`, untyped) and in `notes.ts`/`narrowing.ts` signatures.
  Spots I would re-read first if the batch is red: `notes.ts` import list after
  removing `seriesOf`; `narrowing.ts` `Held.index`; `noterows.mjs` `locate`
  heuristics on repeated bodies; `notesboxcost.test.mjs` `chaptersDoc` offsets
  and the `edited()`/`restoreInside()` row bookkeeping; `noteshift.test.mjs`'s
  restated boundary rule against `shiftIndex`; `note_oracle.rs`'s
  `note-insertions` test (every one of 1,482 written cases has ≥1 note) and
  the `הערתסיום` spelling in the pair/shape tests.

## UI / wiring needed (one design pass; none built here)

1. **The default layout on document open is decided synchronously from the
   note series.** `layouts.layoutFor(text)` → `factsOf(notesIn(text), …)`.
   `notesIn` is pending at that instant (the mirror's open answer has not
   landed), so a new document with no saved window would open as **the body
   alone** — no notes box for its series. This is the one visible regression
   that needs a decision: either `layoutOf`/open awaits the engine's open
   answer (async open path) or the layout is re-derived when the index
   installs (`indexGeneration()` gives the hook). `layoutpicker`'s
   "derived"/"document" rows have the same pending answer.
2. **Pending vs "no notes" in the notes pane.** `notesIn` returning `EMPTY`
   is indistinguishable from a document with no notes, so the pane currently
   draws the empty-state message for the first round trip and only updates on
   the next pane refresh/compile — there is no "answer landed" event. A
   pending row/state and a redraw on `installIndex` is the UI work.
3. **The tiered-note button and the context bar** read `noteDepthAt` →
   `notesIn`: pending answers 0, so `⁑` writes tier א and the context tab
   omits "Notes" until the answer/re-carried index. Same pending indicator
   question.
4. **A narrowed notes box after an edit `shiftIndex` refuses** (`#`, `]`,
   markers) draws empty until the engine's next answer + a redraw; the
   `LISTS` invalidation now works (`indexGeneration`), but nothing dispatches
   an editor update when the answer arrives.
5. **Right-click / delete / sub-note on a pending text** finds no note
   (`noteAt` empty) for that same window.

## Decisions the owner must make

1. How open decides the default window (item 1 above): await the engine's
   open `notes` answer before `layoutOf`, or keep the layout placeholder and
   re-derive on install. Both are wiring, not just paint.
2. Whether the app should ever show the pending empty list, or block the
   notes-dependent surfaces (pane, context tab) behind an "opening" state.
3. How `bench-structure.mjs` / `measure-*` should measure the notes path now
   that the view's index read is a cache hit (engine open + delta are the
   costs).
4. Whether the frozen `note-oracle.json` rows stay as the engine's oracle
   indefinitely or get regenerated from the engine once and labelled as
   engine answers.
