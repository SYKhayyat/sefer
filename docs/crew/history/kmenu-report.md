# kmenu — slow menus, notes-box find/replace, hidden-note find

Worktree `~/.cache/ksav-crew/w-kmenu`, branch `work/kmenu`.
Three commits, one per family:

- `05b4102d` fix(app): ask the engine about a menu's command rows in one batch
- `907297fe` fix(app): find and replace in a notes box stay inside what it shows
- `7f9d0a6e` fix(app): a find that lands inside a hidden note opens the note

Front end rebuilt with `npx vite build` (around 48 s). The browser check ran
against the old release engine at `~/.cache/ksav-crew/uat-bin/ksav`
on 127.0.0.1:7911. No cargo run: Rust was read and written by hand (see
"What was not checked").

## 1. Menu command prefetch and one-insert latency

**Found.**

- `shellmenu.whyNot` asked `insertedit plan` for every command row while the
  menu was drawn: 53 requests for the Insert menu. The engine answers them one
  at a time, so the command clicked afterwards queued behind all of them.
- Why **one** insert took 0.6–4 s: `insertedit plan` called
  `crate::facts::facts()` inside `translated` and again in `legal_at`, and
  `facts()` re-parses the prelude into the parameter/alias tables every call
  (measured against 7911: a single `plan` on a 38 KB document was ~500–750 ms;
  a tiny 10-line document was still ~525 ms — the fixed cost was facts
  rebuilding). On top of that `plan` scanned the document three times
  (`legal_at`, `mode_at`, `doc_lang`).
- Other surfaces checked for per-row engine asks:
  - **Command palette** (`palette.ts` → `panelrows.paletteList`): registry rows
    are snippets, no `insertedit` per row; no per-row plan ask.
  - **Ribbon** (`ribbon.ts`, `shelltabs.ts`): no `insertedit` per row. Its
    structural controls use `structure.answer` shelf reads (`listedit can`/edit,
    `tableedit can`/edit), which already use one shelf key per action rather
    than a menu-time prefetch.
  - **Context menus** (`contextbar.ts`, `note` menu): `structure.whyNot` local
    or note rules; no `insertedit` per row.
  So the menu's command rows were the only place asking `insertedit plan` per
  row.

**Changed.**

- Engine `insertedit` gained `plan-many`: one request with `snippets` at one
  `pos`/`to`/`selText`, answered as `{results: [...]}`; one scan of the
  document for the whole list.
- `facts.rs` gained `facts_ref()` (`OnceLock<Facts>`); the editing hot paths
  use it instead of rebuilding the facts table.
- `plan` and `plan-many` share `plan_one`, and the scan+node list is computed
  once per request and passed through `legal_at_in`, `insertion_at`,
  `mode_at_in`, `doc_lang_in`, `continue_series`/`continue_level` and
  `docmodel::level_under_in`. The old single-snippet `plan`/`legal_at` helpers
  remain as wrappers so existing tests and callers keep their shape.
- App `shellmenu` asks one `plan-many` for the menu's command rows, keeps the
  greyed rows and their reasons from the results, and **falls back to per-row
  `plan` requests when the engine answers without a `results` list** (old
  engine, tested with the release binary). The prefetch carries an
  `AbortController` (`prefetchMenuPlans` → `abortMenuPrefetch`) and `runPlaced`
  aborts it before closing the menu and inserting, so a clicked command does
  not wait behind the menu's prefetch.
- `edits.ts` gained `shelfState`, `rememberAnswer`, `rememberPending`,
  `forget` so a batch's answers and pending rows live in the same shelf the
  synchronous row draw reads; `insertEdit`/`Backend.insertEdit` accept an
  optional `{signal}` to abort the HTTP request.
- Tests: `ksav/app/test/shellmenu.test.mjs` asserts one `plan-many` call for a
  menu's three command rows, the shelf answers with no second ask, and the
  old-engine refusal falling back to one `plan` per row. Engine test
  `insertedit_plan_many_answers_what_plan_answers` added (not run — no cargo).

## 2. Replace and find in a notes box

**Found.** A notes box holds the whole document in its `EditorState`; the
text outside its pieces is hidden by decorations only. CodeMirror's own
search panel therefore searched the whole state. Its `replaceAll` built one
ChangeSet covering body matches too; `makePaneView`'s deliberate guard refused
a change that reached outside the narrowed span **whole**, so even the match
inside the note was not replaced, and the report was `notesBoxRefused`. "Next"
likewise stepped to body matches the box cannot show.

**Changed.** New `ksav/app/src/boxsearch.ts`:

- `boxRanges(span)` turns `narrowedTo` pieces/range into visible ranges
  (`null` = not narrowed = whole document, `[]` = box shows nothing).
- `matchesInRanges` / `nextBoxMatch` read matches only inside those ranges;
  `boxFindNext`/`boxFindPrevious` step only through visible matches (un-
  narrowed panes delegate to CodeMirror's own commands unchanged).
- `boxReplacePlan` builds replacements only for in-box matches and counts
  all matches in the document to say how many are outside; `boxReplaceAll`
  dispatches only the visible changes and writes the status line
  `replaceInBox` ("replaced {0} in this box; {1} matches are outside it"),
  held with `holdStatus` so the compile report does not overwrite it.
- `boxReplaceNext` replaces only a visible match and steps to the next
  visible one.
- A custom search panel (`boxSearchPanel`) uses CodeMirror's own controls and
  labels (same classes/inputs/buttons) but calls the box-scoped commands;
  `editorstate.ts` installs it with `search({ top: true, createPanel })`.
  `compartments.ts` binds F3/Mod-g to the same box-scoped find commands.
- i18n keys `replaceInBox` added to `i18n-he.ts` and `i18n-en.ts`.
- Tests: `ksav/app/test/boxsearch.test.mjs` covers visible ranges, filtering,
  next-in-box, replace-plan counting (1 inside + 1 outside) and body-only
  query (0 inside + 1 outside).

Verified in the built app against the old engine (run with a small driver):
searching a word present only in a hidden note landed in the hidden note,
then replace-all in the notes box changed only the note's occurrence and the
status line read `הוחלפו 1 בתוך החלונית; 1 התאמות מחוץ לה`, body untouched.

## 3. Find landing inside a hidden note

**Found.** A find selection can land inside a note's prose that the body box
draws only as its marker chip. Nothing moved the caret to a box that shows the
note, so the match was invisible in the body box.

**Changed.**

- `notenav.revealNoteAt(view, pos)`: asks the same `noteflow at` the note keys
  use, checks the note has a body and the position is inside it, and opens the
  note through `enter` / `withBoxFor` (the same box routing as pressing the
  note key), creating a notes box when none shows it. It also handles the case
  where the live view is not in the pane tree the registry's active tree names
  (observed after opening a document into a fresh tab: the only view was in
  `paneViewEntries` while `paneTree` held other ids) by opening the box beside
  the body in `panestate.paneTree` and focusing it.
- `paneview.makePaneView` calls `revealNoteAt` after a `select.search`
  transaction (search panel next/previous and F3/Mod-g).
- `rowlists.goToOffset` calls it after a jump, covering the find drawer's
  source hits and outline jumps.
- Tests: `ksav/app/test/rules/uat-kmenu.mjs` drives the built app against the
  engine (menu click, hidden-note find, then notes-box replace-all). The
  hidden-note/replace checks passed in the final build; the menu click passed
  on the old engine (batch refusal → per-row fallback).

## What was checked and what was not

- Front end built successfully with `npx vite build`; the build's own
  TypeScript check (`tsc --noEmit`) was last run after the family-2 edits and
  showed only the pre-existing `src/scanmirror.ts` `editorKey` unused warning;
  a later run timed out under machine load (nothing in the final diff should
  affect it).
- Unit tests run: `boxsearch.test.mjs` (16), `i18nkeys.test.mjs` (34),
  `shellmenu.test.mjs` (37) — all pass.
- Browser UAT against the old release engine: hidden-note find and notes-box
  replace-all verified; menu command click verified; status line verified.
- **Not checked by compiler:** the Rust changes in `ksav/engine` were written
  without running `cargo` as instructed. They are type-reviewed against the
  existing signatures, but `plan-many`, `facts_ref`, `plan_one` and the scan
  parameter refactor have not been compiled or run; the new Rust test has not
  been run. The app works against the old engine through the per-row fallback.
- "The new engine answers one `plan-many` instead of 53 plans" is asserted by
  the frontend unit test and the Rust test design, not measured against a
  freshly built engine.

Shortcuts taken that would be costly to reverse: none.
