# UAT uatedit — report (branch work/uatedit)

Area: everyday writing in the writer view — typing, headings, lists, tables,
formatting, selection, copy/paste, undo/redo, find/replace, folding.

Method: the built binary at `~/.cache/ksav-crew/uat-bin/ksav` was run
as `serve 127.0.0.1:7902`; the front end was rebuilt from this tree with
`npx vite build` and served through a local static server proxying the engine
on 7912 (the dev server's CORS origin). Headless Chrome at
`/etc/profiles/per-user/shaul/bin/google-chrome` drove real clicks and key
presses: Hebrew with niqqud, mixed Hebrew/Latin, lists, tables, formatting,
selection, copy/paste, undo/redo, find/replace and folding. Every action was
read back from the DOM, the CodeMirror document and element geometry — no
screenshots or images. The runnable repros are in
`ksav/app/test/rules/uat-uatedit.mjs` (registered as `browser-uatedit` in
`ksav/tools/gate.mjs`).

No engine (Rust) changes were made; no cargo build/test was run. The full
`npm test` / `tsc` were not run; the new browser rule was run against the
rebuilt front end and passed 13/13 after the fixes.

## Bugs found and fixed

### 1. A freshly inserted table could not be typed into; clicking a drawn table did not edit it

- **Seen:** `Ctrl+Shift+T` inserts `#טבלה(...)` and leaves the caret inside the
  first cell, but the writer view replaces the whole table with a
  `contenteditable=false` `pm-table-wrap` widget. Typing while the caret is at
  the cell did nothing (doc unchanged). Clicking a drawn cell ("click to edit")
  left the caret at the document end (`head=82`) and the widget stayed.
- **Repro:** `uat-uatedit.mjs` — "a table inserted by Ctrl+Shift+T is revealed
  so the caret's cell can be typed into", "clicking a rendered table opens it
  for editing". Both failed before the fix (`tables=1`, `clicked=1`).
- **Cause:** `ksav/app/src/ksav-lang.ts` emitted the table replace decoration
  regardless of the selection, and `TableWidget` had no click handling into the
  cell. The title already promised "click to edit", but nothing made the widget
  reveal its source.
- **Fix:** the table decoration is skipped while the selection is strictly
  inside the table span (so the source is shown and editable, like a note being
  typed); table spans are added to the prose field's `touch` list so entering
  or leaving redraws; `TableWidget` carries each cell's body position and on
  `mousedown` puts the caret at the start of that cell.
- **Commit:** `0c2fb417 fix(writer): a folded heading repeats no title and a
  table in hand is open for editing` (shared with bug 3, same file).

### 2. Fast typing in a new list: Enter made a raw line break inside the item, and several items merged words

- **Seen:** after `Ctrl+Shift+8` the list snippet appears before the registry
  has answered for that caret. Typing an item and pressing Enter inserted a
  newline inside `פריט[...]` instead of creating the next item; typing three
  items at speed ended as `פריט[אחד], פריט[שתייםשלוש]` with empty items after.
- **Repro:** `uat-uatedit.mjs` — "fast typing in a new list: Enter makes the
  next item, not a line break inside this one" and "typing three list items at
  speed gives three items, each with its own word".
- **Cause:** the structural keymap only acted when `listedit`'s answer was
  already on `edits.ts`'s shelf; while pending, Enter fell through to
  CodeMirror's default newline. `runStructureAction` also discarded an answer
  if the writer typed while it was in flight.
- **Fix:**
  - `structure.ts`: every list/table action now has an async `resolve`;
    `likelyStructure` reads the local `scan()` to know the caret really is in
    that structure, so ordinary Enter/Tab in prose still pass through.
  - `editoracts.ts`: `runStructureActionWhenReady` claims the key, awaits the
    answer, and applies it; if the writer kept typing, a pure insertion after
    the caret is replayed at the caret the edit moved to (so the next item's
    words stay in the next item); otherwise it re-asks against the live text.
  - `structure.ts`: a local `localListSplit` handles the ordinary
    `פריט[...]` split synchronously from the scan, so Enter followed by typing
    lands in the new item with no round trip.
- **Commits:** `c1918b4e fix(writer): structural keys in a just-typed list wait
  for the registry; add uat-uatedit repros`, then
  `3194d25d fix(writer): Enter splits a list item locally so fast item-by-item
  typing keeps its words apart`.

### 3. A folded heading repeated its own title on the folded line

- **Seen:** folding a chapter with `Ctrl+Alt+1` produced a line whose text was
  `פרק א⋯ פרק א 23 תווים ⋯` — the heading title appeared twice (once as the
  heading, once inside the collapsed chip). Same for the second chapter.
- **Repro:** `uat-uatedit.mjs` — "a folded heading shows its title once (its own
  line already shows it)" failed with `line="פרק א⋯ פרק א 23 תווים ⋯"`.
- **Cause:** `foldLabelText` in `ksav-lang.ts` returned the heading title for
  every fold starting on a heading line, including a section fold whose range
  starts at the end of that same (still visible) heading line.
- **Fix:** when the fold range starts at or after the end of the heading line,
  the chip's label is left empty; `placeholderDOM` now joins only non-empty
  parts, so the chip reads `⋯ 23 תווים ⋯`.
- **Commit:** `0c2fb417` (shared with bug 1, same file).

### 4. Pressing a command and typing straight away silently lost the command

- **Seen:** press `Ctrl+2` (or `Ctrl+Shift+8`, `Ctrl+Shift+T`, or `Ctrl+B` on a
  selection) and type immediately: the document kept only the typed text, the
  command never appeared. With a ~600 ms registry answer (the engine was under
  load in this environment) this happened every time.
- **Repro:** `uat-uatedit.mjs` — "a list command pressed just before typing
  still makes the list holding what was typed" and "bold pressed on a selection
  and typed over still bolds the replacement".
- **Cause:** `insertion.ts::insertSnippet` returned `false` whenever
  `docTextOf(v.state.doc) !== doc` instead of reconciling with what the writer
  had just typed.
- **Fix:** `insertSnippet` now plans in a bounded loop: if the document changed
  while the plan was in flight, `changedSelection` finds the newly typed run
  (or the writer's current selection if the change was elsewhere) and the plan
  is re-asked for the live text with that selection — so typing after Bold
  comes out bold, typing after the list button lands inside the first item.
- **Commit:** `f99bcdc3 fix(writer): a command pressed before typing no longer
  vanishes when the registry is slow`.

### 5. Tab in a table entered indentation instead of moving to the next cell, and typed text joined the previous cell

- **Seen:** after inserting a table, `Tab` at the end of a cell inserted two
  spaces into the source (table indentation grew) instead of moving to the next
  cell; typing the next cell's word merged it into the first cell
  (`כותרת_תא[אחדשתיים]`). Even with 900 ms between keypresses the cell move
  took the registry round trip and typing raced it.
- **Repro:** `uat-uatedit.mjs` — "Tab in a table moves to the next cell at once,
  and typing fills that cell" (failed before the local step was added).
- **Cause:** `table.nextCell`/`prevCell` only read the `tableedit` shelf; with no
  answer yet Tab fell through to CodeMirror's tab character.
- **Fix:** `structure.ts` now resolves a horizontal/sequential cell move
  (`step-cell` by ±1 and `step-grid` drow 0) locally from the scan's table
  cells, so the caret moves synchronously and the next typed word lands in the
  next cell. `tableCaret` also gained the async `resolve` used by
  `runStructureActionWhenReady` for the vertical/edge cases.
- **Commit:** `356c4dc2 fix(writer): Tab moves to the next table cell locally so
  the cell's text lands there`.

## Observed, not changed (UI / product questions)

- **Ctrl+B inside an existing `#הדגשה` span does not toggle it off** — pressing
  it with the caret inside `#הדגשה[מודגש]` leaves the document unchanged; the
  engine's insertion plan is insert-only. Whether "B" should unwrap or be
  disabled is a UI decision.
- **Enter on an empty list item adds another empty item** rather than leaving
  the list (Word/outline behaviour). This may be intended; no change.
- **Heading levels 4–9 are all styled like level 3** (`pm-h3`): the code comment
  says deeper levels deliberately all look like a small heading. Observed while
  testing `#כותרת(רמה: 4)` / level 9; left as designed.
- **While a table is being edited its source is shown** (raw command/cell
  syntax) so cells can be typed; when the caret leaves it returns to the drawn
  grid. That is the same reveal pattern used for notes; if a fully in-place
  editable grid is wanted, that is a larger design change.
- **Search field commits on `keyup`**: typing Hebrew into the find field with
  `insertText` (Playwright's IME-like path, no keyup) shows no matches until
  Enter is pressed; real key events emit keyup and highlights appear. No code
  change.

## Checks run

- `npx vite build` after each front-end fix (the only build run; no cargo).
- `KSAV_DEV_URL=http://127.0.0.1:7912/ KSAV_CHROMIUM=... node
  test/rules/uat-uatedit.mjs` — **13/13 passed** on the final tree.
- Ad-hoc browser probes for the scenarios above (Hebrew niqqud typing, mixed
  direction, ordered/nested lists, formatting commands, selection copy/paste,
  find/replace with highlights and replace-all, undo/redo, fold/unfold of
  headings and lists, wide tables, table click-to-edit and Tab filling).
- Not run: `cargo build/test` (another worker owns the engine build), `tsc
  --noEmit`, the full `npm test` suite, and the full gate.
