# UAT retype2 — rerun on the current app, and what still fails

Branch `work/retype2`, repo `~/.cache/ksav-crew/w-retype2`.
Harness: `ksav/app/test/rules/retype.mjs`, run against the **new** build's `dist`
served by a static+proxy host at `http://127.0.0.1:18731` (proxy to
`~/.cache/ksav-crew/uat-bin/ksav serve 127.0.0.1:7906`), per the task.
The front end was rebuilt: `npm run build:lex` (the wasm lexer was rebuilt with
`KSAV_WASM_LINKER` pointing at the wasm-ld in the nix store, because `lld` is not
on PATH) and `npx vite build`; TypeScript check (`npx tsc --noEmit`) passes.

## The old table (work/uatretype, old built UI)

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

(Old report: all runs with 0 console errors. Full old report at
`~/.cache/ksav-crew/pi/uatretype-report.md`.)

## What the new build changed before this session

The branch carries the post-old-run fixes: Enter splitting a list item locally,
Tab moving to the next table cell locally, the note box focus/selection work,
and `bf94d245` letting the paragraph style control make a heading on a plain
line. I verified each family directly against the new dist before editing:

- **Enter in a list item** — typing `אחד`, Enter, `שנים` now gives
  `#רשימה(פריט[אחד], פריט[שנים], …)`.
- **Table cell typing** — Ctrl+Shift+T then typing into a cell lands in the
  cell (`כותרת_תא[א], כותרת_תא[ב]`).
- **Lists inside notes** — Ctrl+Shift+8 in a footnote makes a list inside the
  note, and typing into its item lands.
- **Note on a note** — Ctrl+Shift+N inside a note writes `#הערה_ב[…]` and the
  next typed word lands inside the inner note.
- **Ctrl+A then Delete** — still failed: see below.
- **Deep headings (4–9)** — still failed from the paragraph style control: see
  below.

## New failures that are the app's fault (fixed here)

1. **Ctrl+A then Delete left the words behind.** Repro: blank document, type
   `#שער[seed] #הערה[הערה]`, Ctrl+A (selection 0–22), Delete → source became
   `seed #הערה[הערה]` — the title command was *unwrapped*, its words kept. The
   cause is the writer's Delete key: `deleteIntoNote` (`notenav.ts`) delegates a
   selection to the engine's `noteflow delete-into`, and for a selection that
   holds a whole command the engine answers an unwrap of *that command* even
   when the selection spans more than it. The app applied that edit. Fix: apply
   a delete-into edit only when its change covers the whole selection; a
   narrower answer is the editor's own delete of the selection.
   Engine repro (for the engine side): `POST /noteflow
   {"text":"#שער[seed] #הערה[הערה]","op":"delete-into","pos":0,"to":22,"forward":true,"mode":"twoStep"}`
   → `edit.change {from:0,to:10,insert:"seed"}`.

2. **Heading levels 4–9 from the paragraph style control did nothing.** The
   select and number box call `runStructureAction` synchronously; heading
   actions only read the engine answer off the shelf (`heads.asked`), and the
   shelf is empty until that question was asked before. The old fix opened the
   `posOf` gate, but the ask itself was never made. Fix: heading actions now
   have `resolve` (a real `headingedit` ask), and the one-press surfaces (the
   ribbon's select and number box, palette rows, menus) ask and apply when the
   answer is not on the shelf. The number box also applies on Enter instead of
   waiting for blur.

3. **Fast note-on-a-note insertions were lost.** `Ctrl+Shift+N` awaited the
   engine's `tiered-note` snippet before inserting, so at 0 ms the note's
   marker was not in the document when its words were typed. The pure rule
   `tieredNoteAt` already exists (it knows depth from the note index), and the
   row-list menu had the same round trip. Both now write the tiered marker
   synchronously, and `noteDepthAt` falls back to the scan while the index for
   the new text is still pending — otherwise it answered 0 and wrote tier א
   beside the note instead of tier ב inside it.

4. **The notes box did not show the first note until the engine index landed.**
   With `indexDescribes` false the list was empty and pending; the narrowing
   drew the whole document (no header), and the first note had no previous list
   to shift. Fix: a pending list with no previous one is built from the scan
   (including an unclosed body), marked `pending` so the engine's answer
   replaces it; a pending span that has pieces draws them instead of falling
   back to the whole document. This is a display stand-in only, matching what
   the narrowing already did for a list it had seen before.

(More results and the final table to be filled in after the rerun.)

## Harness correction

The new note insertion path deliberately puts the caret in the notes box (commit
`a382f9f4` on this branch). `retype.mjs` still pressed ArrowRight after finishing
a note, which stays inside the notes box, so the next paragraph's words were
typed into the note and the run recorded false `lost-edit` and merged paragraphs.
`writeInlineNote` now leaves a note box with Escape when focus is in a notes pane
(`exitNote`), the app's own Esc binding (`notenav.returnFrom`) back to the marker;
if focus did not move it keeps the old ArrowRight. This is a harness correction,
not a relaxation: the typed text, source, structure and caret checks are unchanged.
(Commit `e8176662`.)

## Commits on work/retype2

- `68a083e4` fix(writer): Delete a selection whole when the note answer covers only part of it
- `b220c58d` fix(headings): apply heading levels asked once from the paragraph style control
- `88f9c8b5` fix(notes): write a note on a note from the caret's depth, not after a round trip
- `cfc72c76` fix(notes): show a note being typed in the notes box before the index lands
- `c7465974` fix(writer): claim a structure action's key only inside its structure
  (a follow-up to `b220c58d`: its one-press fallback was also the key path for
  Enter/list.splitItem, which swallowed plain-prose Enter until guarded by
  `likelyStructure`, the same guard the structure keymap uses)
- `e8176662` test(retype): leave a note box with Esc, the way the writer does
