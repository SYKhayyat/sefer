# UAT-nav report — moving around and selecting

Worker: `uatnav` on `work/uatnav` (worktree `~/.cache/ksav-crew/w-uatnav`).
Date: 2026-12-23.
Engine: `~/.cache/ksav-crew/uat-bin/ksav serve 127.0.0.1:7930` (my port 7908 was already held by the `uatlooks` proxy when I started, so I used 7930/7931; I stopped only my own processes: `uatnav-serve.pid`, `uatnav-proxy.pid`).
Front end: built from this worktree with `npx vite build` and served through the static+proxy server on `http://127.0.0.1:7931`.
Driver: headless Chrome at `/etc/profiles/per-user/$USER/bin/google-chrome` via `playwright-core`, real mouse clicks and real `page.keyboard` presses. No screenshots, no `look_at_image`.

Repro suite: `ksav/app/test/rules/uat-uatnav.mjs` (28 checks, all green after the fixes; committed first as `5a20c966`).
My changes were front-end only; no cargo was run. `npx tsc --noEmit` reports only a pre-existing error in `src/scanmirror.ts` (`editorKey` unused), unrelated to these changes.

Each entry below is one bug: the failing check in `uat-uatnav.mjs` (it was red before the fix), what a writer sees, where it came from, and the fix commit.

---

## 1. Esc after clicking a footnote marker did nothing the first time (and threw the way back away)

**Repro:** open `פתיחה #הערה[שורה ראשונה של הערה] סוף.` in the derived window (body + notes box), click the note chip `1` in the body, then press Esc once.
**Expected:** the caret returns to the body just past the marker (offset 32) and the body box has the keyboard.
**Actual:** the notes box keeps the keyboard and the caret; Esc does nothing. Pressing ArrowLeft first and then Esc did work, which is why the bug is easy to miss.

**Cause:** `notenav.returnFrom` (`ksav/app/src/notenav.ts:208`) asked `remembered(...)`, which returns `null` while the engine's answer for that caret is still pending. The function treated that `null` as "this is not a note", cleared `back = null`, and returned false. The first Esc therefore destroyed the very return point it needed.

**Fix (`75e61364`):** a cache miss keeps `back` and finishes through `rememberedNow` when the answer lands, provided the caret and document are still where they were. The response is claimed so the key is not lost. Whole family: returning from a note entered by click, by a `followIntoNote` after insertion, or by any other note entry; `returnFrom` is the only Esc path.

---

## 2. End in a mixed RTL/LTR line stopped at the bidi-run edge, and repeated End bounced

**Repro:** open `שורה שתיים hello world\nשנייה`; put the caret at 5 (inside the Hebrew run) and press End once. Also put it at 11 (start of `hello`) and press End twice; and select from 5 with Shift+End.
**Expected:** one End reaches the logical end of the line (22), End again stays there, Shift+End selects 5..22.
**Actual:** from 5 End stopped at 11 (the start of the English run); from 11 the first End went to 22 and the second bounced back to 11; Shift+End selected 5..11. From 15 End went backwards to 11. Home happened to work because the right edge was the line start.

**Cause:** CodeMirror's `cursorLineBoundaryForward`/`Backward` measure the line by screen coordinates whenever `lineWrapping` is enabled (`@codemirror/view` `moveToLineBoundary`), and on a mixed line the screen edge of the line is the edge of a bidi run, not the end of the text. The app had no Home/End binding of its own, so it got that answer.

**Fix (`211c41d8`):** `logicalLineBoundary` in `compartments.ts` handles Home, End, Shift+Home and Shift+End for lines that occupy one visual row, using the document's logical line boundaries (and the familiar first-non-space Home); wrapped lines still fall through to CodeMirror's own visual-row boundary. The keymap stands down under Vim/Emacs as before.

---

## 3. Emacs word motion ran backwards in a right-to-left line

**Repro:** switch to Emacs editing mode, open `בָּרוּךְ אַתָּה שָׁלוֹם`, put the caret at 0 and press `M-f` (Alt+f); then put it at 8 and press `M-b` (Alt+b).
**Expected:** `M-f` moves to the end of the first word (8), `M-b` back to its start (0), matching `C-f`/`C-b` in the same mode (which move logically).
**Actual:** `M-f` from 0 did nothing and from inside the word went backwards; `M-b` went forwards. In a Hebrew line the two word keys were reversed.

**Cause:** `@replit/codemirror-emacs` binds `M-f`/`C-Right` to `cursorGroupRight` and `M-b`/`C-Left` to `cursorGroupLeft`, which are *visual* directions; `C-f`/`C-b` in the same package use the logical `cursorCharForward`/`Backward`. The package's source is up to date but not bidi-aware.

**Fix (`8809f31e`):** while the Emacs extension is installed `keymodes.ts` re-binds `M-f`/`C-Right` to `cursorGroupForward` and `M-b`/`C-Left` to `cursorGroupBackward`. Shift variants were already logical (`selectGroupForward/Backward`).

---

## 4. Unwrap and Remove did nothing when the command was selected whole

**Repro:** open `לפני #הדגשה[מילה בתוך תג] אחרי.`, put the caret inside the command, press `Ctrl+Alt+A` (entitySelect — it selects the whole command), then press `Ctrl+Alt+U` (unwrap). Then repeat with `Ctrl+Alt+Backspace` (remove).
**Expected:** `לפני מילה בתוך תג אחרי.` after unwrap, and `לפני  אחרי.` after remove.
**Actual:** the document did not change. Both commands worked when the caret was merely inside with no selection.

**Cause:** `editoracts.entityAct` sent the current selection range to `commandedit entity-at`. The engine answers `{"node":null}` when the range is exactly the node, while the same question at any point inside it answers with the node (`commandedit unwrap` at 5..25 is also null, at 5..5 returns the edit). The app did not retry at the caret, so the useful case (the selection entitySelect itself created) was refused.

**Fix (`50a31179`):** `entityAct` asks with the selection first, and on a miss asks at the caret, then asks the operation about that point. Whole family: select→unwrap, select→remove, and any non-empty selection that exactly covers a command.

**Engine note:** this is engine behaviour the app compensated for, not changed (cargo not run). Repro with curl:
```
POST /commandedit {"text":"לפני #הדגשה[מילה בתוך תג] אחרי.","op":"entity-at","from":5,"to":25}
→ {"node":null,"ok":true}
same with "from":14,"to":14 → {"node":{...},"ok":true}
```

---

## 5. The first press of a structure shortcut was lost while the engine answered; Tab indented a table cell's source

**Repro:** open the table
```
פתיחה
#טבלה(
  עמודות: 3,
  תא[א],
  תא[ב], ...
)
סוף.
```
put the caret in cell א and press `Ctrl+Alt+ArrowLeft` at once (no pause); or press Tab at once; or put the caret in `#כותרת1[פרק]` and press `Alt+Shift+ArrowRight` at once.
**Expected:** Ctrl+Alt+ArrowLeft and Tab move to the next cell (offset of ב) without touching the document; Tab never changes the source; Alt+Shift+ArrowRight demotes the heading.
**Actual:** Ctrl+Alt+ArrowLeft did nothing (needed three more presses); Tab added two spaces to the source line (`    תא[א],`) and left the caret at 33; the heading demote did nothing (and left a stray 0..9 selection), a second press worked. The same first-press loss affects any structure action whose answer is not yet on the cache: list indent/move/add, table operations and cell navigation, heading level/move/delete, note paragraph break. Tab is the most damaging because its fall-through is CodeMirror's `indentWithTab`, which edits the writer's source.

**Cause:** every structure factory in `structure.ts` reads the engine through `edits.remembered`, which returns `null` while the question is in flight. `runStructureAction` treated `null` as "not applicable" and returned `false`; the key fell through to the built-in keymap. The ribbon's pre-ask sometimes hid this for a slow writer, but a key pressed right after moving the caret lost the press.

**Fix (`adb1c49b`):** `StructureAction` gained two optional fields: a synchronous local `mayAct` (the local `spans` scan / headings say the caret is in that structure) and an async `ready` (the same engine ask without the shelf). `runStructureAction` (`editoracts.ts:246`) now claims the key when the caret is in the operation's structure and applies the answer when it lands, checking that the document and caret did not move meanwhile. List/table/tableCaret/heading/note factories implement both; `headings.ts` exposes `askedNow` beside `asked`. Tab in a table cell now moves to the next cell and never reaches `indentWithTab`.

---

## 6. Vim `l` and `h` walked into the hidden footnote text instead of crossing the marker

**Repro:** switch to Vim editing mode, open `פתיחה #הערה[שורה ראשונה של הערה\nשורה שנייה] סוף.`, put the caret at 5 (before the note marker) and press `l`; then put it at 43 (after the note) and press `h`.
**Expected:** as with the arrow keys, `l` crosses the marker in one step to 43 and `h` back to 6.
**Actual:** each `l` moved one raw offset into the hidden note text (7, 8, 9, …). The caret disappeared from the visible body (the note is a chip there); the next letter typed landed at the far end of the marker (in insert mode). `h` walked back through the hidden text.

**Cause:** `@replit/codemirror-vim` motions compute offsets directly and do not consult CodeMirror's `EditorView.atomicRanges`, unlike CodeMirror's own arrow commands.

**Fix (`ffe900d1`):** while Vim is installed `keymodes.ts` adds an `EditorView.updateListener` that, after any Vim selection move, checks the new head against the state's atomic ranges. If it landed inside one, it is snapped to the edge in the direction of travel, exactly as the arrow keys do. This covers h/l and every other Vim motion over a hidden marker, not only `l`/`h`.

---

## Checks that passed (no bug, worth recording)

- Arrow keys/Shift+arrows and clicks over Hebrew with niqqud: crossing a pointed letter moves a whole cluster (`בָּ` → next letter), clicking between marks lands on the cluster start, drag and Shift+click selection in RTL work, double-click selects the pointed word, triple-click selects the line.
- Word motion with niqqud (`Ctrl+ArrowLeft/Right`), cross-line `Shift+PageDown`, `PageDown`/`PageUp` scroll and move in the expected proportion, `Ctrl+Home/End`, Ctrl+A + arrows collapse to the screen-correct edge.
- Clicking a note marker enters the notes box at the note's end; the body box shows only the marker; selecting across the marker with Shift+arrows selects the full hidden range and Backspace/undo restore it; typing over a selected marker replaces it and undo restores.
- List item keys (Tab/Shift+Tab indent, Alt+ArrowUp/Down moves, Enter splits an item) and table `Tab`/`Shift+Tab`/`Ctrl+Alt+Arrow*` after the engine has answered; RTL table column direction.
- Default editing mode, Vim and Emacs modes were loaded by settings (`editingMode`) after a reload; every listed key chord in the keys drawer was read from the live DOM and the navigation/selection ones driven.
- Console/page errors: none during the 28 checks after the fixes.

## UI questions / follow-ups (not changed: no controls or redesign)

1. **selectTagWhole / selectTagBody are unlisted.** `Mod-Shift-]` and `Mod-Shift-[` are in `DEFAULT_KEYS` and wired in `main.ts` (`structureKeymap`), but they are not `StructureAction`s and therefore do not appear in the keys drawer, palette or help. A synthetic `Ctrl+Shift+]` on this keyboard resolved to `Ctrl+]` (moveOutOfBracket) and collapsed the selection; a real keyboard sends `}` for Shift+]. These two shortcuts need a decision (list them and/or a chord that can be typed on common layouts).
2. **The keys drawer prints `Ctrl+B` while the palette printed `Mod-b`** for the same action in the same session (seen in `?` palette text when opened on a fresh doc). One of the two surfaces is bypassing `bindings.readable`. Checked while reading the list; not fixed because it is display only.
3. **Derived window after reload.** On a `פתיחה #הערה[שורה ראשונה של הערה] סוף.` document, after open → clear saved tabs → reload, `localStorage.ksav.settings.tabs` contained the derived split (body + notes box) but the DOM rendered only the old single body pane for 11+ seconds (`[data-pane]` one element, `.notes-box-head` zero). Choosing View ▸ arrangement ▸ derived then rendered both boxes. This may be timing/load-dependent (the machine was at load ~20), but it is in the same area as the notes box; filed as a UI question for follow-up rather than changed.
4. **Keys with engine-dependent answers:** the first-press family above is fixed for structure keys, but `remembered` is also used by `edits` for other async paths; any new key handler calling `action.run` directly (rather than `runStructureAction`) should check `mayAct`/`ready` too.
5. **Note box + Vim/Emacs layout:** with Vim/Emacs the derived layout was slow to appear under the same load; no code path reads `editingMode` in `layouts.ts`, so this is the same reload/derender question as (3), not a mode-specific rule.

## Shortcuts taken that would be costly to reverse

None. All fixes are local to the front end; no new controls, no new persisted state, no engine changes.
