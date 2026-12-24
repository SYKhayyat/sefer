# kbrowser report — browser checks on work/kbrowser

Engine used: fresh release engine `~/.cache/ksav-crew/uat-bin/ksav serve 127.0.0.1:7941`.
After app edits, `npx vite build` in `ksav/app` was served on `127.0.0.1:7942` in front of the same engine (a static dist server proxying engine service paths to :7941). `npm run build:lex` was not rerun because it invokes cargo (`cargo build --target wasm32-unknown-unknown`) and the task forbids cargo; the existing checked-in lex wasm was used.

## 1. noteswriter.mjs

Start: 118/125. After fixes (and the added regression checks): **131/131 passed**.

- **channels / spaced bracket** — harness fault, not the app. Both sentinels (`"אנגלית"` and `"אמיתית"`) are also words in the shipped welcome document, so `openDerived`'s wait returned before the opened file was loaded; the test then cleared settings and reloaded, landing on the welcome document. The sentinels are now words unique to each file (`"אנגלית סיום"`, `"לא הצעה"`). The app does persist the opened document before it is visible; a correct-sentinel reload restores the file.
- **UAT 9 / UAT 10** — app fault, fixed in `src/structure.ts` and `src/editoracts.ts`:
  - local `likelyStructure` treated the enclosing list/table as the innermost structure, so a note body was not treated as a note for the key that waits for the engine;
  - `note.paraInNote` had no `resolve`, so the first Ctrl+Enter did nothing while the engine answer was in flight;
  - a list/table action no longer runs at a caret inside a note body, and Enter inside a note body falls through to a newline inside the note rather than splitting the enclosing list item.
- **nested box: body box holds only markers** — the expectation was wrong, not the app. The body box in writer mode shows one marker for the outermost note; nested notes live inside that outer note and are not rendered as separate body markers. The check now expects exactly one marker and still asserts no note text in the body.

## 2. UAT tests and retype

Every `test/rules/uat-*.mjs` and `test/rules/retype.mjs` was run against the served build.

Fixed app faults:
- **uat-uatlooks** `anchor style` checks (9 failures) — app fault in `ksav-lang.ts`: an anchor's inline styling (bold/italic/underline/highlight/quote/source/small/colour) bled through into the note box because the anchor command's body covered the nested note body. Drawing now clips marks that start outside a shown note body; marks written inside the note still draw.
- **uat-uatedit** `bold pressed on a selection and typed over...` — app fault in `insertion.ts`: wrapping a non-empty selection collapsed the selection to the command's cursor, so typing appended instead of replacing. The wrapped selection is now kept selected.
- **uat-uatnav** Vim `l`/`h` failures — harness fault: the setting written before reload was overwritten by an app settings save landing after the evaluate, so Vim was not actually active. The check now reapplies the requested settings before the reloaded page boots. The app's existing `atomicGuard` correctly crosses a hidden note marker in one step (28/28 passed on the fixed run).
- **uat-kmenu** boot crash — harness fault: its local proxy forwarded the browser's random-port `Origin` to the engine, which answered 403. The proxy now rewrites the origin to the engine's own (9/9 passed).

Final per-file results:
- uat-kmenu: 9/9
- uat-uatbig: 11/11
- uat-uatdeep: 12/12
- uat-uatedit: 13/13
- uat-uatfiles: 23/23
- uat-uatfind: 15/15
- uat-uatlooks: 39/39
- uat-uatnav: 28/28
- uat-uatnotes: 17/17
- uat-uatprint: 9 passed, 2 failed — both are engine export checks, not app checks:
  - `pdf · an orphan sidenote has one marker, not two` (the PDF text has both markers)
  - `markdown · an included part is expanded` (the included part is dropped)
- retype.mjs: run on the branch (the full table was produced). The remaining NOT FAITHFUL rows are the retype friction log (structure/layout/`note-not-whole` from hand-typing in the corpus), not assertion failures; the note-related behaviour is covered by the now 131/131 noteswriter checks. A rerun of `synth-multiline-note.org` on the final build still reports its `note-not-whole` friction line; the static/reloaded notes box checks (including a list inside a note) all pass.

## 3. Owner's bug family

- Notes box shows each note whole and drawn, and the body box holds only markers: existing noteswriter cases all pass (inline, multi-line, blank-line, deferred, unclosed, nested, in-list, in-table, long-line, long multi-line, off-screen, resized, reopened).
- **First note typed into an empty document** — app fault fixed in `src/docswitch.ts`: when the note index lands derived window gets a notes box and is rebuilt with new pane ids; focus was lost, so the writer's next keystrokes went nowhere. Now the caret and focus are restored into the notes box that shows the note under the caret (or the body when outside a note). Added a regression check; the notes box shows the first note at once and typing continues in it.
- **Note marks of one note do not show in another note's box** — fixed by the `ksav-lang.ts` mark clipping above; added a regression check in `noteswriter.mjs` (anchor bold does not show in the note's box, while a mark written inside the note still draws).
- No new controls or redesign were added.

## Commits

- `63deb8c0` fix(notes): a note is the innermost structure and Ctrl+Enter waits for the engine (closes comtai#1)
- `2a1bc650` fix(insert): a command pressed on a selection keeps it selected (closes comtai#4)
- `27181f54` fix(notes): the first note typed in an empty document keeps the caret in its box (closes comtai#2)
- `8cb972ac` fix(notes): an anchor's mark does not bleed into a note's text (closes comtai#3)
- `ad7018f8` test(noteswriter): unique open sentinels and one marker for a nested note (closes comtai#5)
- `31beec1d` test(uatnav): reapply an editing-mode setting before the reloaded page boots
- `4cdb26b7` test(uat-kmenu): proxy the app's origin to the engine so the boot is not refused

## UI questions (not changed)

- Should a note typed directly in the body of an empty document move the caret into the newly derived notes box, or keep focus in the body? Current fix moves focus to the notes box when the caret is inside the note, so the writer can keep typing the note.
- Should anchor styling ever appear in a note's own box when the note's words are shown beside the anchor? Current behaviour: no; a note is set in its own type, and only markup written inside the note styles it.

## Processes

Only processes started by this task were used and stopped by pid (engine :7941, dist proxy :7942). No screenshots, no web, no subagents, no pushing.
