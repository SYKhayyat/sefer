# UAT retype report — rewriting corpus documents by hand

Branch `work/uatretype`, repo `~/.cache/ksav-crew/w-uatretype`.
Harness: `ksav/app/test/rules/retype.mjs` (commits `e7919fb2`, `bf94d245`; run against the served binary at `http://127.0.0.1:7906`, as required).

## What the harness does

`retype.mjs` starts from a blank document with the writer view and the notes boxes the document needs.
It reads an `.org` corpus document (or a chosen line range), decomposes it into the shapes a writer
makes — title, headings, paragraphs, bold/italic, lists, lists in notes, tables, footnotes, notes on
notes — and writes the document again using real key presses and the app's own controls:

- prose: `page.keyboard.type` at **calm** (25 ms between keys) and **fast** (0 ms, so the next key
  arrives before the engine's insert-answer returns);
- headings: `Ctrl+1..3`; deeper levels: the paragraph style select / number box;
- lists: `Ctrl+Shift+8` / `Ctrl+Shift+7`, Enter between items, Tab/Shift+Tab for levels;
- tables: `Ctrl+Shift+T` and Tab between cells;
- footnotes: `Ctrl+Shift+F`, then the note's words;
- notes on notes: `Ctrl+Shift+N` inside a note;
- bold/italic: `Ctrl+B` / `Ctrl+I`;
- title: the command palette's `#שער` row.

After writing, it does genuine editing passes: rewrites a middle paragraph, rewrites a note in the
notes box, inserts a heading above existing text, cuts a passage and pastes it at the end, then
undoes everything back and redoes it.

Checks run after every step: source and visible text, structure, caret, line boxes and overflow/flip
(`clip`, `layout-jump`), notes-box contents, raw markup in visible text, console errors; and the
page's own keydown/mutation timeline gives key→character and settle latencies. A step that cannot be
performed is recorded as `cannot-ui` and makes the document **not faithful**; it is never skipped.

Setup, not a writing step: the harness presses `Ctrl+Alt+N` until a blank document exists, seeds the
pane tree in `localStorage` so the blank document opens with its notes boxes, reloads, and focuses
the body box. The document starts empty. No screenshots, no vision, no raw markup typed.

## Final table (calm and fast modes)

`faithful` compares the written document (before editing) with the selected model by title/heading
levels, paragraphs, list levels/items, table rows and note text. Friction is counted by kind; worst
latency is the largest single measured key→character or settle interval in that run.

| document (section) | mode | faithful | friction (by kind) | worst key→char | worst settle | console err |
|---|---|---|---|---|---|---|
| synth-tiny.org | calm | yes | slow-command:1 layout-jump:1 | 170ms | 1356ms | 0 |
| synth-tiny.org | fast | yes | layout-jump:1 | 113ms | 452ms | 0 |
| synth-mixed-rtl-ltr.org (lines 1–11) | calm | yes | slow-key:1 slow-command:1 layout-jump:1 | 5116ms | 1040ms | 0 |
| synth-mixed-rtl-ltr.org (lines 1–11) | fast | yes | slow-key:1 layout-jump:1 | 5905ms | 1602ms | 0 |
| chabura-aw.org (whole) | calm | no | slow-command:2 text-mismatch:6 note-not-whole:1 slow-key:2 structure:4 cannot-ui:1 lost-edit:2 | 13355ms | 1236ms | 0 |
| chabura-aw.org (whole) | fast | no | note-not-whole:4 note-box-missing:4 structure:4 slow-key:1 cannot-ui:1 layout-jump:2 | 2047ms | 1705ms | 0 |
| synth-multiline-note.org | calm | no | slow-key:3 slow-command:2 cannot-ui:2 note-not-whole:2 lost-edit:3 structure:4 layout-jump:1 | 7511ms | 4083ms | 0 |
| synth-multiline-note.org | fast | no | note-not-whole:3 note-box-missing:3 structure:4 slow-key:1 cannot-ui:1 layout-jump:2 | 698ms | 844ms | 0 |
| synth-note-in-note.org | calm | no | text-mismatch:1 note-not-whole:3 slow-command:1 lost-edit:2 structure:4 cannot-ui:1 layout-jump:1 | 257ms | 1108ms | 0 |
| synth-note-in-note.org | fast | no | note-not-whole:5 note-box-missing:5 structure:3 slow-key:1 cannot-ui:1 layout-jump:2 | 832ms | 1117ms | 0 |
| synth-nested-lists.org | calm | no | slow-command:4 slow-key:5 note-not-whole:2 structure:4 cannot-ui:3 layout-jump:4 | 3172ms | 1480ms | 0 |
| synth-nested-lists.org | fast | no | note-not-whole:3 note-box-missing:3 structure:4 slow-key:1 cannot-ui:1 layout-jump:2 lost-edit:1 | 785ms | 614ms | 0 |
| synth-deep-headings.org | calm | no | slow-command:5 cannot-ui:8 lost-edit:8 layout-jump:8 structure:4 slow-key:1 | 2698ms | 4071ms | 0 |
| synth-deep-headings.org | fast | no | note-not-whole:2 note-box-missing:2 cannot-ui:7 structure:4 layout-jump:3 | 157ms | 447ms | 0 |
| shas-2-tables.org (lines 1–3) | calm | no | slow-command:1 cannot-ui:1 lost-edit:16 structure:2 | 0ms | 780ms | 0 |
| shas-2-tables.org (lines 1–3) | fast | no | cannot-ui:1 structure:2 | 90ms | 185ms | 0 |

Console errors: **0** in every run.

The large key→character figures in the mixed/chabura rows come from editing replacements (a selected
line replaced at once, where the visible diff waits for the replacement to settle); normal writing
steps in those runs also record 170–500 ms. The raw worst values are kept unabridged in the table.

### Honest failures worth calling out

- **`shas-2-tables.org`**: the keyboard table command makes a 2-column table, and typing into a table
  cell in the writer view changes nothing (`cannot-ui` + 16 `lost-edit`). The 11-column table cannot
  be made and no cell text can be entered from the writer view.
- **`synth-deep-headings.org`**: levels 4–6 cannot be made from the paragraph style controls
  (`cannot-ui:7–8`). In calm mode the deep heading text becomes paragraphs; in fast mode even levels
  1–3 are lost because the insertion answer is dropped.
- **Notes**: in calm mode the notes box often does not show the whole note or does not appear
  (`note-not-whole`, `note-box-missing`); in fast mode a footnote/note command is lost before the
  note text is typed, so the note text lands in the body as plain prose (`structure` mismatches).
- **RTL note text** with quotes/commas gets reordered when typed into a note
  (`text-mismatch`: e.g. `עיין מה שכתב הרב ז"ל...` came out as `...הרב זהרעהב ןמקלו ,ל"`).
- **`synth-nested-lists.org`** fails on list item splitting (see findings below).

## Findings

### App / writer-view friction (confirmed with repro)

1. **Enter in a list item does not split the item.** Repro: blank document → `Ctrl+Shift+8` → type
   `אחד` → Enter → type `שנים` → source is
   `#רשימה(\n  פריט[אחד\nשנים],\n  פריט[],\n)`: one item with a newline, not two items. The
   source-pane rule tests do not catch this because the writer view's key path loses the split.
2. **Typing into a table cell is dropped in the writer view.** Repro: blank document → `Ctrl+Shift+T`
   → the caret is inside `כותרת_תא[]`; type `א`; source unchanged. Tab moves the selection; the cell
   remains empty. This is the 16 `lost-edit` events on `shas-2-tables.org` (calm).
3. **`Ctrl+Shift+N` (note on a note) inserts the marker but leaves the caret outside the new note.**
   Repro: inside a footnote body press `Ctrl+Shift+N`; source becomes `...#הערה[...#הערה_ב[]]`; the
   next typed word goes into the parent note, not into `#הערה_ב[]`. This is why the `synth-note-in-note`
   runs cannot build the nested note.
4. **Heading levels 4–9 cannot be made from the paragraph style control.** Repro: type a plain
   paragraph, choose `רמה 4` in `#heading-level` (or type 4 in `#heading-level-number` and Enter);
   the document stays plain, with no warning. The cause in the source is that `onHeading`'s "here"
   guard required `headingHere()` (an already existing heading) before allowing `make`.
5. **`Ctrl+A` then Delete in the writer view removes markup but leaves the visible words.** Repro:
   open a document with `#שער[seed]` and `#הערה[...]`, focus the writer body, `Ctrl+A`, Delete: source
   becomes `seed...` (the `#שער[` and `]` are gone, the words remain). A writer clearing a document
   gets their words left behind.
6. **Fast typing drops structural insertions.** At 0 ms between keys a heading, list, table, footnote
   or bold command's engine answer arrives after the document has changed; `insertSnippet` then
   returns false (`if (docTextOf(v.state.doc) !== doc) return false;`), so the construct is lost and
   subsequent text is written into the wrong place. This is the dominant fast-mode failure across
   every non-trivial document.
7. **Notes box does not get whole notes when a note contains a list** (`synth-multiline-note`):
   inside a footnote, `Ctrl+Shift+8` did not land within 4 s (`cannot-ui`) and the note body was
   split into plain body prose; the notes box never showed the whole note.
8. **`layout-jump` events** are mainly recorded on undo/redo and on replacements (line top moves
   26–107 px between before/after frames). No horizontal clipping was recorded (`clip` never fired).

### Engine / insertion findings (no cargo run, repros only)

- Insertion commands take an engine round trip: calm runs measured 0.6–4.1 s to land for headings,
  footnotes, table and list commands (`slow-command`: e.g. `list-in-note` 4083 ms,
  `heading2` 1236–3223 ms, `footnote` 1070–2568 ms).
- The insertion plan is dropped whenever the document changes during the round trip (see finding 6),
  which is an engine/app boundary behaviour in `ksav/app/src/insertion.ts`.

## Fix made in ksav/app

**`bf94d245` — `fix(headings): let the paragraph style control make a line a heading`**
(`ksav/app/src/structure.ts`). `onHeading`'s `where === "here"` guard now lets the `make` operation
through to the engine even when the line is not already a heading (`op === "make" || ctx.headingHere()`).
This is what the paragraph style select and number box call for levels 4–9; previously they were a
no-op on a plain paragraph. `node test/run.mjs structure` afterwards: **251 passed, 0 failed**.

The remaining highest friction is in the other workers' files/features (list splitting, table cell
editing, the notes box, RTL note typing) or in the engine's insertion round trip, so it is reported
here with a repro rather than patched across those areas.

## UI questions (no new controls or redesign made)

- Should a table cell accept typing in place once the caret is inside `תא[...]`? Today the writer view
  drops the keys; should the cell open into an editable state, or accept prose in place?
- Should the paragraph style control say something in the status line when the engine cannot make
  the line that heading (rather than silently leaving it a paragraph)?
- Should the notes pane be creatable from the pane picker before the first note exists? In a blank
  document choosing `הערות` from the box picker did nothing until a note existed; the harness
  arranges the pane through the saved window layout instead.
- Should a note-on-note insertion place the caret inside the new note's brackets before the screen
  settles, so the next keystroke is not written into the parent note?
