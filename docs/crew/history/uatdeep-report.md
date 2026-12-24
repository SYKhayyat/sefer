# UAT deep nesting report — work/uatdeep

Built binary: `~/.cache/ksav-crew/uat-bin/ksav serve 127.0.0.1:7904`
Front end rebuilt with `npx vite build` (the `build:lex` step was skipped because
its cargo/wasm32 lld link is unavailable in this shell; the checked-in wasm
lexer package was unchanged and reused) and served through the static+proxy
on 127.0.0.1:7955. Nothing was run through cargo; no engine source was changed.

Repro file: `ksav/app/test/rules/uat-uatdeep.mjs`
Run with:
`cd ksav/app && KSAV_CHROMIUM=/etc/profiles/per-user/shaul/bin/google-chrome KSAV_DEV_URL=http://127.0.0.1:7955 node test/rules/uat-uatdeep.mjs`

Final result: 12/12 assertions passed.

## Bug 1 — a deep document opened with no notes boxes at all

**What a writer sees.** Open a document whose notes are nested past level 2
(or any note document on reload). The body box appears with note markers, but
the derived notes column never appears: there is no notes box at any level.
The note index request answers 200 and the model has the notes; the DOM stays on
the pending body-only window.

**Cause.** `docswitch.noteIndexInstalled` built the new tree and called
`panestate.setPaneTree(next)`, which only assigns the tree variable. The comment
beside it assumed `setPaneTree` rebuilt the DOM, but the rebuild lives in
`panestate.setTree` / `paneWiring().rebuildPanes()`. So the derived window was
never drawn after the note index landed. Additionally the index can land
between `layouts.layoutOf` and `windowOpened`; `windowOpened` then compared the
pending body-only tree against a freshly derived notes tree and recorded no
derived window, so no later event redrew it.

**Repro before fix.** First assertion in `uat-uatdeep.mjs`:
`twenty levels: one notes box per level` — 0 boxes before the fix.

**Fix.** `ksav/app/src/docswitch.ts` (also imports `indexDescribes`):
- after assigning the derived tree, reset the focused pane and call
  `panestate.paneWiring().rebuildPanes()` so the boxes reach the DOM;
- `windowOpened` recognises a pending body-only tree as derived and, when the
  index is already in hand, schedules `noteIndexInstalled` for that document.

**Commit.** `2a324172` — uatdeep: draw the derived notes window when the note
index lands.

## Bug 2 — twenty nested notes: every box is squeezed to a 0px text area

**What a writer sees.** A document with 20 levels of notes shows all 20 notes
boxes, each about 31px tall with a **0px** `.cm-scroller` text area (at 12
levels the deepest box already had only 6px of visible text). The boxes are on
screen but none can be read or typed in; the text is there in the DOM but
clipped out of view.

**Cause.** `layouts.column()` split the window height evenly by the number of
levels (`frac = 1 / boxes.length` in nested column splits), and `.pane` has
`min-height: 0; overflow: hidden`. There was no floor per box and no scroll
container for the column.

**Repro before fix.** `uat-uatdeep.mjs`:
`twenty levels: no notes box is squeezed past reading — every one keeps a
visible text area` failed with `p9: 0px of 31px | p10: 0px of 31px | ...`.

**Fix.** `ksav/app/src/styles.css`: for a column split that contains a notes box,
make the column scroll (`overflow-y: auto`) and give each child notes box
`flex: 0 0 auto !important; min-height: 140px` (nested column splits
`min-height: min-content`). No level is hidden; the column simply scrolls.

**Commit.** `471ff7a7` — uatdeep: give each notes box a readable height and
scroll a deep column.

## Bug 3 — heading level past nine silently did nothing

**What a writer sees.** Put the caret on a line and type `12` (or `14`, etc.)
in the paragraph-style number box in the ribbon. The box accepts the number,
the caret leaves it, and the line stays body text. The comment in `ribbon.ts`
explicitly says the number box reaches any deeper level the document needs.

**Cause.** `applyParagraphStyle` looked up `structure.actionById("heading.level" + want)`.
The generated heading actions only cover `MAX_LEVEL = 9`; any level above 9
returned `undefined` and the function returned without doing anything or
saying anything.

**Repro before fix.** `uat-uatdeep.mjs`:
`heading level 12: the number box writes a heading at level 12` showed the
document unchanged after filling 12 and tabbing out.

**Fix.** `ksav/app/src/headings.ts` adds `makeHeading(doc, pos, level)` calling
the existing engine `headingedit make` with the requested level;
`ksav/app/src/ribbon.ts` falls back to it for levels not in the registry.

**Commit.** `b6d5ef80` — uatdeep: let the heading level box reach levels past
nine.

## Bug 4 — a deep notes column opened scrolled to the bottom

**What a writer sees.** With the readable-height floor in place, opening a
16- or 20-level document leaves the notes column scrolled to its last box
(`scrollTop` at its maximum, first ten boxes above the viewport). The body box
and the notes column appear on screen, but the notes at the top are not where
the column starts.

**Cause.** `renderPanes` calls `EditorView.scrollIntoView` for every newborn
source pane. Each call walks up to every scrollable ancestor; the notes column
is now one, so the last newborn note box's caret left the whole column scrolled
to the bottom.

**Repro before fix.** `uat-uatdeep.mjs`:
`twenty levels: the notes column opens at its first box, not scrolled to the
bottom` failed with a non-zero `scrollTop`.

**Fix.** `ksav/app/src/panehost.ts`: after the pane draw settles (one
`requestAnimationFrame` after `fillSidePanes`), reset the scroll position of
any column split that holds a notes box to the top.

**Commit.** `5e8ad283` — uatdeep: open a deep notes column at its first box.

## Checked and working (no bug found)

- Stepping the caret from level 1 to level 12: each box shows the note of its
  level (note text, no raw `#` command markup), through all twenty levels.
- Editing the deepest note in its box with real keyboard input reaches the
  document text; `Ctrl+Z` undoes it; split-down on the deepest box gives a
  second box with the same note visible.
- Notes inside tables inside lists inside notes at five levels: all boxes
  open, `#טבלה`/`#הערה` markup is not shown raw.
- Pinning the deepest note from its box via the open-box picker writes
  `#הערה(מזהה: "…")` on the nested note without breaking the enclosing notes.
- The notes list pane at depth 16 opens with all rows present and indented.
- `node test/run.mjs redrawindex` — 39 passed; `structure` — 251 passed.

## UI questions (not changed)

- Levels 3 and deeper in the derived layout are `under: "caret"` boxes tied to
  the box above them. On first open, before the writer clicks into the level-2
  box, boxes 3+ say “The caret in the box this one follows is not in a note”.
  That is the documented scope model, but a writer opening a ten-level document
  sees most boxes empty until they place a caret inside the level-2 note.
  Should the derived layout seed each deeper box with the innermost/first
  child of its parent instead?
- The ribbon's paragraph-style menu enumerates only levels 1–9 (as does
  `foldLevel1…9`); only the number box reaches deeper. Levels past 9 are now
  reachable there, but there is no menu entry or fold action for them.
- A notes list row's indent is `8 + depth * 14` px with no cap. At depth 16 it
  leaves about 270px of a 490px row; at much greater depth the title would be
  pushed out of a narrow pane. This is a UI design choice rather than a crash.
