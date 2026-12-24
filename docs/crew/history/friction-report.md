# friction report — rewriting a document by hand

Worked in `~/.cache/ksav-crew/w-friction` (branch `work/friction`).
Engine: `~/.cache/ksav-crew/uat-bin/ksav serve 127.0.0.1:7951`.
App rebuilt with `npx vite build` only (no cargo / `build:lex`) and its `dist`
served at `http://127.0.0.1:7952` in front of the engine. No screenshots, no
web, no subagents, never pushed / gh / stash / pkill. Only the processes this
task started were used and stopped by pid.

## What the retype harness was measuring wrong (proved and fixed)

Started from the table left by the last run: every remaining NOT FAITHFUL row
was reported as "friction". Most of that table was the harness measuring or
parsing its own simulated document wrongly:

1. **layout-jump on every undo-all-redo** — lines were matched by their text
   and left edge. Two blank lines share both, so the second blank line was
   found for the first and looked 67px moved. Now compared by line index.
   (`layoutShift`, unit-tested.)
2. **slow-key** on rewriting a paragraph — the visible diff of typing over a
   selection is only the *new suffix*; timing it from the *first* key counted
   every restored letter as lag (2.5s for a character shown in 30ms). Typing
   latency is now read from the document state each key produces and from
   `beforeinput` times (Playwright sends Hebrew characters through text
   insertion, not a US-layout keydown). (`keysForInserted`, unit-tested.)
3. **note-not-whole** — the check compared plain words to the rendered note,
   which has a `•` for each list item and no space around an inline nested
   note. It now compares the rendered note's letters/words (bullets dropped,
   spacing squashed).
4. **structure on nested lists and tables** — the harness parser read list
   items and table cells from `c.body` instead of the argument list `c.args`
   and did not recognise bare nested calls (`פריט[…]`, `כתורת_תא[…]`), did not
   descend into a nested list written in an item's body (levels), split
   paragraphs at blank lines inside a note body, and read table columns from a
   numeric `עמודות: N` when the app writes the track list `עמודות: (1fr, 1fr)`.
   All fixed; `parseKsavBlocks` covered by unit tests.
5. **note-on-a-note rows** — the harness pressed the plain note key
   (`Mod-Shift-F`) inside a note, where the app's contract is that the same key
   means *back to the marker*. The app's note-on-a-note key (`Mod-Shift-N`)
   writes the tiered note; the harness now uses it at depth > 0.
6. **writing lists** — the harness left the template's spare empty item behind
   and switched between bulleted and numbered Org runs without changing the
   command. It now leaves a list by Enter-on-empty-item (the app's own gesture)
   and starts `#ממוספרת`/`#רשימה` when the run's kind changes.

## App faults found from the rows and fixed

All commits carry a test in `ksav/app/test/structure.test.mjs` or
`ksav/app/test/retype.test.mjs`.

- **Lists inside notes were impossible to write.** `likelyStructure` treated a
  note as innermost whenever it appeared anywhere in the stack, so Enter inside
  a list in a note became a newline in the note and list operations refused.
  Now innermost wins from the scan's nesting order (and the position just past
  a closing bracket is outside, not inside).
- **Repeated Tab / quick structural keys corrupted list items** (`פריט[רב],יעי`
  in the nested-lists row). Two or more asks were sent against the same old
  text and caret. Structural answers now queue and apply one at a time at the
  caret the previous left; Enter, Tab and Shift+Tab for list items are local
  from the scan (new item, reuse a spare empty item, end list on an empty
  item into a paragraph after the list, indent under the previous item,
  outdent into the parent list).
- **The list command was inserted after the words typed into it** (fast rows,
  and the first item's words landed before `#רשימה(`). Plain caret-marked
  snippets (`#רשימה`, `#ממוספרת`, `#טבלה`, `#הדגשה`, … — the ROOTS set in
  `insertion.ts`) are now written synchronously at an empty caret from the same
  pure translation the plan uses; selections/refusals still go to the plan.
- **Note-on-a-note key exited the outer note instead of writing a note inside
  it** — `insertSnippet` called `returnFromNote` for every note snippet. Now
  only the plain note key steps back; the tiered note key writes the nested
  note.
- **Esc after typing a note on a note did nothing** — `followIntoNote` cleared
  the synchronously recorded way back when its late answer arrived, and there
  was only one way-back slot, so a nested note destroyed the outer note's way
  back. Ways back are now a stack (inner returns to outer, outer returns to
  body); stale follow answers do not clear it.
- **Ctrl+Enter in a note body waited for the engine and raced with the next
  key** — the note paragraph break is now the pure local blank line at the
  caret, so the list or next paragraph the writer starts lands in it.

## Rows after the fixes

Final spot-check table (full run of the smaller documents; `chabura-aw` small
targeted run):

| document | mode | faithful | friction |
|---|---|---|---|
| synth-tiny | calm/fast | yes | none |
| synth-mixed-rtl-ltr | calm/fast | yes | none |
| synth-multiline-note | calm/fast | yes | none |
| synth-note-in-note | calm/fast | yes | none |
| synth-nested-lists | calm | yes | none |
| synth-nested-lists | fast | yes | none (after the boundary and local-list fixes) |
| synth-deep-headings | calm/fast | yes | none |
| chabura-aw | fast | yes | none |
| shas-2-tables (lines 1–3) | calm/fast | **no** | cannot-ui / structure |

### The one remaining row: `shas-2-tables.org` lines 1–3

The source is an 11-column Org table (header row + one data row). The keyboard
table command writes a two-column, three-row table. The app's table ribbon
does have `table.colAfter` / `table.rowDelete`, and the harness now uses them,
but the ribbon control stops being offered live after several column additions
in the big table document. This is not a parser artefact: the written document
has fewer columns than the 11 in the source, so the structure comparison still
reports the difference. I did not add a new control (task rule); this is filed
as the first UI question below. Everything else in the table family (table
parser, column count from the track list, `table.colAfter` use, row cleanup)
was implemented in the harness.

## UI questions (not changed — no new controls or redesign)

1. **Table column count**: making an 11-column table takes nine ribbon clicks
   of `table.colAfter`; after several additions the button is not presented
   live in the long table. Should the table command offer the column count when
   inserting, or keep a column-add command live at every cell? (This is the one
   row still not faithful.)
2. **Note-on-a-note**: the plain note key means *step back* inside a note; the
   nested note is on a separate key (`Mod-Shift-N`). The harness now uses it;
   is that split discoverable enough to a writer who presses the ordinary note
   key inside a note?
3. **Space around an inline nested note**: the notes box draws the nested
   note's body inline against the preceding word (`בהערההארכנו`). Should a
   space (or the chip) separate them visually?

## Commits

- `5e36c5ec` test(retype): match lines by index when measuring a layout jump
- `0289ed98` test(retype): time the key that typed each new visible character
- `1370f80d` fix(writer): keep list and note edits local and put each note's way back on a stack
- `0ec69839` test(retype): read what the app writes and type the keys a writer has

## Checks run

- `node test/run.mjs structure` — 265 passed, 0 failed.
- `node test/run.mjs retype` — 7 passed, 0 failed.
- `npx tsc --noEmit` — clean.
- `npx vite build` — clean (used to serve the edited app).
