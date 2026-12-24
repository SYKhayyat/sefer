# UAT files — documents and windows

Worktree: `~/.cache/ksav-crew/w-uatfiles` (branch `work/uatfiles`).
Driven against the built binary `~/.cache/ksav-crew/uat-bin/ksav serve 127.0.0.1:7903`
for discovery, and the locally rebuilt frontend (`npx vite build`, served by a
static-plus-proxy server on 7913 forwarding the engine routes to 7903) for
verifying each fix. No cargo was run.

Repro file: `ksav/app/test/rules/uat-uatfiles.mjs`
(`KSAV_CHROMIUM=/etc/profiles/per-user/$USER/bin/google-chrome KSAV_DEV_URL=http://127.0.0.1:7913 node test/rules/uat-uatfiles.mjs`).

## 1. Switching tabs after a derived notes window shows the other tab's document

**What a writer does.** File → Documents → New document in a new tab
(`newDocTab`), type a paragraph with a footnote, then click the first tab and
click back on their own tab.

**What happened.** The notes index lands a round trip after the document opens,
and `noteIndexInstalled` (`ksav/app/src/docswitch.ts`) re-derives the window from
`layouts.layoutFor(text)`. Those leaves carry no `doc` in their `scope`. A box
with no `doc` is "whichever document is focused" (`panes.docOf`), so the tab's
own panes no longer named their document. `tabs.focusedDoc(tab)` returned null:
the tab label fell back to "ללא שם", and `selectTab` (`tabstrip.ts`) saw no
document to switch to and left the previously focused document on screen. The
writer's tab showed the welcome document's text (in the derived body + notes
boxes) — their text was still in the library, but invisible under their own tab,
and after a reload the wrong tab was active and showed the wrong document.

**Fix** (`9b694204`): after `panestate.setPaneTree(next)` in
`noteIndexInstalled`, stamp the derived leaves with the document with
`retargetPanes(null, cur.id)` — the same stamp `openDoc` gives every box.

**Repro**: `tabs: switching away and back shows the same document again` (fails
on the built binary, passes with the fix).

Shortcuts taken that would be costly to reverse: none

## 2. A footnote typed in a new document never opens its notes box (and later stale panes)

**What a writer does.** New document in a new tab, type a paragraph with a
footnote `#הערה[…]` and wait.

**What happened.** `noteIndexInstalled` (`docswitch.ts`) re-derived the window
from the note index and stored the new tree with `panestate.setPaneTree(next)`,
but `setPaneTree` only assigns the variable — it does not rebuild the panes (the
comment beside the call said it did). The window on screen kept its old single
box while the stored arrangement (and every command reading it) was the derived
body + notes box. Consequences: the notes box never appeared for a footnote
typed in a new document until a reload or a tab switch; and once the tree and
the DOM disagreed, opening another file over the stale boxes showed the body as
raw markup (`#כותרת1[…]`, `#הדגשה[…]`) with no decorations, because the live
pane was never recreated for the arriving document, and it stayed raw until a
reload.

**Fix** (`0181de12`): rebuild the panes after `setPaneTree` in
`noteIndexInstalled` (reset the focused pane to null and call
`rebuildPanes`, then refresh the tab strip), as `openDoc` already does for a
window it replaces.

**Repro**: `derived box: typing a note opens the notes box beside the body`,
`derived box: the notes box shows the note and the body holds only the marker`.

Shortcuts taken that would be costly to reverse: none

## 3. Closing a document leaves the closed text on screen and writes it into the next document

**What a writer does.** New document in a new tab, type "מסמך א", new document in
another tab, type "מסמך ב", then Documents → Close document (`closeDoc`).

**What happened.** The title and the library switch to "מסמך א", but the editor
box still shows "מסמך ב", and typing goes on into the box — which is now the
"מסמך א" document: after a reload "מסמך א" contains "מסמך בXYZ". The closed
document's text was copied into the arriving document's open record.

**Cause.** `closeOpenDoc` (`docswitch.ts`) closes the document's open-set record
*before* calling `openDoc(next)`, so `opendocs.focusedId()` is already the next
document while the view still holds the closed one. `openDoc` calls
`stashFocused()`, which keyed on `opendocs.focusedId()`, stashing the closed
document's editor state into the arriving record; then `showInEveryPane` put
that state back as the arriving document.

**Fix** (`65dfc42d`): `stashFocused` stashes under the document on screen
(`runtime.currentDoc.id`) and only while that document is still in the open set.

**Repro**: `closeDoc: the box shows the document the title names, not the closed one`.

Shortcuts taken that would be costly to reverse: none

## 4. Settings drawer shows raw keys for the custom page size

**What a writer does.** Open Settings (Tools → Settings, the ⚙ drawer) and read
the page-setup rows.

**What happened.** Two rows are labelled `pageWidth` and `pageHeight` —
`settingsdrawer.ts:654-655` passes those as i18n keys and neither `i18n-he.ts`
nor `i18n-en.ts` has them, so `t()` printed the key.

**Fix** (`14409a28`): added `pageWidth`/`pageHeight` to both language files —
"רוחב דף מותאם (ס״מ)" / "גובה דף מותאם (ס״מ)" and the English equivalents.

**Repro**: `settings: no row shows a raw label key` (a fence over every
`.set-row` label in the drawer: no label may match a bare camelCase key).

Shortcuts taken that would be costly to reverse: none

## 5. Renaming a document leaves the old name on its tab

**What a writer does.** Type a document, Documents → Rename, give it a new name.

**What happened.** The title bar and the library show the new name, the tab at
the top keeps the old one (the auto-title from the body, or "ללא שם") until the
next switch or reload. `renameDoc` (`docswitch.ts`) never redrew the tab strip,
and a synchronous redraw read the library before the save wrote the new title.

**Fix** (`e7e0e053`): redraw the strip when `saveNow()` lands.

**Repro**: `rename: the tab shows the new name`.

Shortcuts taken that would be costly to reverse: none

## 6. Clicking a control inside the Export menu closes the menu

**What a writer does.** File menu → tick "הסרת ניקוד" (strip nikud), or click into
the page-range box to type `2`.

**What happened.** The menu closed on the click. The checkbox could be ticked
only by reopening the menu and it was never possible to type in the page-range
box (the box disappeared before a key went in): the two controls the menu has
for the export itself were unusable. The global `window` click listener in
`main.ts` called `closeMenus()` on every click, including one on a control
inside an open menu.

**Fix** (`27c3e898`): the listener skips `closeMenus()` for clicks on a control
inside an open `.menu-list` (`input`, `select`, `textarea`, `option`, `label`).
Menu rows still close the menu themselves (`runPlaced`).

**Repro**: `export menu: ticking the strip-nikud box leaves the menu open`,
`export menu: typing a page range keeps the menu open and the value`.

Shortcuts taken that would be costly to reverse: none

## What was checked and what was not

Checked in headless Chrome against the running app (real clicks, real key
presses, Hebrew text with niqqud, notes, splits, switches, reloads):

- document lifecycle: new document (`newDoc`, `newDocTab`), open (a `.ksav` file
  through the picker), save, Save As, save again, rename, duplicate, close
  document (`closeDoc`), close tab, last tab/doc, reload after typing, the
  quick-reload path (it stashes and offers a recovery rather than losing it);
- tabs and arrangements: tab strip, `+` new tab, switching between tabs with
  derived notes boxes, `lastDoc`, the switcher panel, keyboard shortcuts
  (`Ctrl+Alt+N/T/W/Tab/PageUp/PageDown/O`);
- split panes: split across/down, a pane in notes/body, typing in the second
  pane, undo there, closing tabs after splits;
- exporting: every format in the File menu — PDF, Word, copy-for-Word, ODT, EPUB,
  HTML, Markdown, Org, plain text, Typst (both), LaTeX (zip), print — and
  re-import of the exported Word (Import from Word) and Org (Import from Org);
  page range and the print-cleaning controls; the print preview window (SVG
  pages, title, page range);
- settings drawer: all 99 controls, their labels and the persisted values;
  changing `openIn` to newTab and opening a file; custom page size;
- menus and ribbon: every menu opened and read, ribbon face buttons on a
  selection, template rows.

Not checked: the real desktop/Tauri pickers and native save dialogs (the browser
walk uses the picker stubs), actual Word/LibreOffice/PDF-reader import of the
exported files (the app's own importers were used), the exact pixel look of the
pages (no screenshots), and the engine's internals (no cargo was run, as
instructed).

Skipped due to time and the no-cargo rule: `npm run build:lex` (would run cargo;
the existing `src/lexpkg` was used), the full unit test run (`tsc --noEmit` was
run: only the pre-existing `src/scanmirror.ts(23,23) TS6133` error remains, none
of the changed files). The new repro file passes 23/23 against the rebuilt
frontend on `127.0.0.1:7913` and fails on the untouched binary (`:7903`).

## Engine finding (not fixed — no cargo): Word round-trip adds a space to a note

Repro: type `טקסט עם הערה #הערה[הערת שוליים] כאן.`, File → Word (.docx), then
File → Import from Word (.docx) on the exported file. The imported source is
`#הערה[ הערת שוליים]` — a leading space inside the bracket that was not in the
source (the rendered note still reads "הערת שוליים"). Either the docx exporter or
the importer inserts it.

## UI questions (not changed)

- The export cleaning controls (strip nikud / taamim / sacred names) are labelled
  "applies to the export only", and they do apply to the compiled formats (PDF,
  HTML shown without nikud, shemos as `אלקים`), but Markdown, Org and plain-text
  exports are produced by a different conversion path and keep the nikud even
  with "strip nikud" ticked. Is that intended, or should the text exports be
  cleaned too?
- The pane header repeats the scope word (`גוף ▾ גוף · כתיבה`). It looks like a
  duplication of the same label rather than a dropdown caption; left alone since
  it is a design question.
