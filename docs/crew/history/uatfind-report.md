# uatfind — using the text surfaces as a writer, what is broken

Worktree `~/.cache/ksav-crew/w-uatfind`, branch `work/uatfind`.
Repros in `ksav/app/test/rules/uat-uatfind.mjs` (each case named in the entry).

Run:

    KSAV_DEV_URL=http://127.0.0.1:7919 \
    KSAV_CHROMIUM=/etc/profiles/per-user/shaul/bin/google-chrome \
    node test/rules/uat-uatfind.mjs

The app under the repro is the worktree's `dist/` (`npx vite build`), served by
a small static server that proxies the API to `ksav serve 127.0.0.1:7909`.
Engine: the release binary at `~/.cache/ksav-crew/uat-bin/ksav`.
All 15 checks pass after the four fixes below; the first three checks were run
before the fixes and failed as described.

## 1. Right-click on a note's marker in the body does nothing

**Symptom.** Open a document with a footnote in the writer. Right-click the
marker (the small `1` chip) in the body box: no menu. The same menu — convert
to endnote / side note / …, hang a note on it, delete the note — opens when the
same marker is right-clicked in the notes box, or when the note's row in the
notes list is right-clicked. So the one place the writer actually sees the note
is the place the context menu is unreachable, and the marker swallows the
right-click (`contextmenu` never reaches the editor's handler; a synthetic
event at the same coordinates opens the menu, a real click does not).

**Cause.** `FootnoteWidget.ignoreEvent` in `ksav/app/src/ksav-lang.ts` returned
`e.type !== "mouseup"` — the one event it let through was the release that goes
to the note (`followMarker`). CodeMirror calls `ignoreEvent` for the widget's
own DOM events before running `domEventHandlers`, so `contextmenu` was dropped
before the `noteAt` branch of the editor's contextmenu handler (editorstate.ts)
could run.

**Fix.** `ignoreEvent` also lets `contextmenu` through.

**Repro.** `uatfind · right-click on a note marker in the body opens the note
menu` — failed before, passes after. Commit `fix(app): let a right-click on a
note marker reach the note menu`.

## 2. Find is not niqqud-insensitive

**Symptom.** A sefer is written pointed and searched from the keyboard. With
`שָׁלוֹם עוֹלָם` in the document and `שלום` typed into the find drawer, the
drawer answered `0 במקור · אין התאמה במקור` and `0 בעמוד · אין התאמה בעמודים`.
The pure search (`findIn`) compared the letters with the points on them, so a
writer typing the word the normal way found nothing on a pointed sefer, in the
source half and in the printed half alike.

**Cause.** `ksav/app/src/find.ts` folded only case (`toLowerCase`).

**Fix.** `foldText` strips the Hebrew points and cantillation marks
(U+0591–U+05BD, U+05BF, U+05C1–U+05C2, U+05C4–U+05C5, U+05C7) on both the
haystack and the query, and keeps a map from each folded unit to its original
UTF-16 offset, so a hit still reports the writer's own offsets on the unfolded
line (and on the joined printed page). Case folding is unchanged; a query typed
with points still matches the pointed word.

**Repro.** `uatfind · find: a word typed without niqqud finds the pointed word
in the source`, `… the pointed line is listed as a source hit`, `… clicking the
hit lands the caret on the pointed word` — failed before, pass after. Commit
`fix(app): find ignores niqqud and reports the writer's own offsets`.

**Not fixed, same family (CodeMirror's own panel).** Ctrl+F in the *body* box
with the default scope (`source`) still opens CodeMirror's search panel, which
has no niqqud folding, so the default route remains niqqud-sensitive while the
find drawer is not. Making that route agree means either routing every find
through the drawer or replacing the panel's matching; it is a decision, not a
one-line fix. Listed under "UI questions" below.

## 3. A list jump from a notes box lands at the end of the notes, not at the place clicked

**Symptom.** With a notes box focused, click a heading in the document map
(outline). The body's caret does not move and the notes box's caret goes to the
end of the note's text. The same happens to any list that jumps by offset
(notes list, marks list, a find hit) while the focused box is narrowed.

**Cause.** `goToOffset` (`ksav/app/src/rowlists.ts`) called `jumpTo`, which
dispatches a selection on `runtime.view` — the *focused* view. A narrowed box
(a notes box, or a pane leaning to one note) does not hold the whole document:
its state holds only the pieces it shows, so the document offset is clamped to
`view.state.doc.length`, i.e. the end of the piece.

**Fix.** When the focused view is narrowed (`narrowedTo(state)` is non-null),
the jump is dispatched on the primary view and takes the focus with it
(`runtime.setView`). When it is not narrowed the old path is unchanged.

**Repro.** `uatfind · outline: the jump lands in the body on the heading
clicked, even from a notes box` — failed before, passes after. Commit
`fix(app): a list jump aims at the document, not a narrowed box`.

## 4. Clicking a heading in the outline never scrolls the preview

**Symptom.** A three-page document, preview pane beside the source, caret in
the body. Click a heading in the document map: the caret moves to the heading's
line, the preview does not move (scrollTop 0 → 0), and there is no message. The
same document with the caret placed inside the heading's text and Ctrl+Alt+P
("where did this print?") scrolls the preview to page 2. So the outline jump
alone lacks the reveal.

**Cause.** The engine's `/outline` gives the offset of the heading command's
`#`. `goToOffset` calls `revealCaret()`, which asks the engine's `/reveal` for
that caret position — and a position inside a command name prints nowhere
(`points: []`), so `revealCursor` returns quietly (it is a `quiet` call).

**Fix.** In `renderOutline`, before the rows are drawn, each jump's `at` is
moved to the start of the heading's title within its line (after the `[`), when
the line holds the title; otherwise the engine's offset is kept. The caret now
lands on the heading's words, the reveal answers, and the preview follows.

**Repro.** `uatfind · outline: a heading clicked in the map scrolls the
preview to its page` (60-paragraph document, preview split, compile waited for)
— preview scrollTop was 0 before the change (measured with a probe on the same
build), > 0 after. Commit `fix(app): an outline click lands on the heading's
words, so the preview follows`.

## 5. Every command in a menu takes seconds to insert (not fixed)

**Symptom.** With the caret at the end of a short document, open the Insert
menu and click "כותרת 1" (h1). The menu closes; the document stays as it was for
about 8 seconds; then `#כותרת1[]` appears. Clicking "ציון מקור בסוגריים" in the
Sources menu (or anything else in a menu of commands) feels dead for the same
reason. The same actions from the command palette or a key (Ctrl+1) are
instant.

**Cause.** `whyNot` in `ksav/app/src/shellmenu.ts` asks the engine's
`insertedit plan` for every command row while the menu is being drawn (to grey
out the ones the caret cannot take, with the reason). Opening the Insert menu
made 53 `/insertedit` requests (measured); the engine answers one at a time
(20 concurrent `insertedit plan` calls took ~3 s), so the plan the clicked
command actually asks for queues behind the whole prefetch. 25 prefetched plans
are ~4–8 s of queue.

**Repro (script).** Open the Insert menu, click `.menu-item[data-action="h1"]`,
and poll the document: `#כותרת1` shows up after ~8 s. `page.on("request")`
counts 53 requests to `/insertedit` for one menu open.

**Why not fixed here.** The prefetch is the mechanism that greys illegal
commands with a reason ("a heading inside a footnote"), and there is no batch
endpoint on the engine. A safe fix is a decision: drop the eager prefetch and
show the reason only once known, batch the questions engine-side, or abort
pending prefetches when the menu closes/one is clicked. Listed under "UI
questions".

## 6. Replace in a notes box does nothing when the query also matches the body (not fixed)

**Symptom.** Body and notes box on screen; document
`פתיחה בטקסט עם מילה ייחודית.\nועוד #הערה[… ייחודית] סוף.`. Focus the notes
box, Ctrl+F, search `ייחודית`, fill Replace with `אחרת`, click "החלף הכול":
the document is unchanged, and the status line says "החלונית עורכת הערה אחת
בכל פעם — לא את הטקסט שביניהן". Nothing in the note was replaced either. With
a query that matches only inside the note, Replace All does work.

**Cause.** `makePaneView`'s dispatch refuses a change from a narrowed pane that
reaches outside its span, and CodeMirror's `replaceAll` sends one ChangeSet
holding both matches (the body one is outside the note piece). The refusal is
whole-or-nothing, so the in-note match is dropped with it. Also, Ctrl+F in the
notes box searches the whole document state, so "next" steps through hits in
the body that the notes box cannot show.

**Why not fixed here.** Filtering a ChangeSet to the visible pieces, or scoping
the panel to them, is a change to how a notes box's editor behaves; the guard
is deliberate (a notes box that edits the body would be worse). Listed under
"UI questions".

## 7. Find in the body box selects text it does not show (not fixed)

**Symptom.** In the body box (writer mode) Ctrl+F a word that occurs only
inside a footnote, press "next": the status line and the panel's own state move
to the match, the visible line `ועוד 1 סוף.` shows the marker and no highlight,
and the caret is now inside the hidden note text. The same happens with a find
drawer hit from the body. The writer sees the search "find" nothing they can
look at; typing at that caret edits the hidden note.

**Why not fixed here.** The right answer is to reveal the note (open/focus the
notes box at the match, as `followIntoNote` does for a note key); that is a
design decision about the find panel and the un-derived notes box (entry 8),
so it is listed rather than changed.

## 8. A document with a note opens without its notes box (this branch; known elsewhere)

On this branch, opening a document with a footnote draws only the body box
(`settings.tabs` already holds the body+notes tree) — the fix for that lives on
the notes branch (`6e373029 fix(app): draw the derived notes box when the note
index lands`) and is not in this branch's history. It is noted here because it
made every "notes box" scenario in this run start by adding a notes box by
hand, and because without it a note's text is nowhere on screen. Not fixed
again here to avoid a duplicate fix.

## UI questions (no control added or redesigned)

1. **Find vs Replace and the search scope.** Edit ▸ Find opens the find drawer
   when the scope is `preview` or `both` and CodeMirror's panel when it is
   `source`; Edit ▸ Replace always opens CodeMirror's panel (its replace field
   focused) whatever the scope. Should Replace follow the scope too, and if so
   what does "replace in the printed page" mean — a message, or the source line
   the hit traces to?
2. **Niqqud-insensitive search in CodeMirror's panel.** The drawer now folds
   niqqud; the default Ctrl+F panel does not. Should Ctrl+F always use the
   drawer, or should the panel get the same folding?
3. **The menu prefetch (entry 5).** Prefetching plan legality for every command
   row makes a menu click wait seconds. Drop the prefetch, or batch the
   questions?
4. **A find hit inside a hidden note (entry 7).** Reveal the note box on the
   hit, or say the match is in a note?
5. **Replace-all from a notes box (entry 6).** Replace inside the pieces the box
   shows and say how many were left outside, or refuse up front?
6. **Styles panel, "רמת כותרת" then a size.** After setting a level-1 size the
   panel writes a tuple of one (`(1.4em,)`); the engine clamps the other levels
   to it, so choosing "רמה 2" shows the same 140 in the size box with no sign
   that it is inherited. Typing then appends to it (`140` + `120` → 1401.2em).
   Should the field clear on focus, or should the panel show inherited values
   as placeholders?

## What was used and found working (so the gaps above are readable as gaps)

Command palette (Ctrl+K: filtering, arrow/Enter/End, running an action, the
hidden-count line, the no-results state, reopening clearing the query); help
(F1: generated sections, search, click-to-insert a command, no-results text,
reopening resets the query); the commands drawer (Ctrl+Shift+K, search, insert);
keys drawer; marks pane rows and their jump; word count updating as text is
typed and cleared; spell menu (Ctrl+. and right-click, pick a suggestion, undo
restores, add to dictionary); note context menu from the notes list and from the
notes box text; styles panel controls (a few knobs written to the document,
undo, English documents writing `#headings_config`, marks section class/part
choosing, per-level size); hydra (contextual keys, with the disabled reasons);
the sources menu's commands and the Girsa-absent messages (citePhrase,
linkifyCitations, refreshSources) — the messages are right, the delay above is
the one wrong thing about that menu.

Shortcuts taken that would be costly to reverse: none.
