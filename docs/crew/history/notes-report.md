# Notes writing view — report

## What was broken and why

Reproduced in headless Chromium against the running dev server (1440×900, from the
derived new-user layout and from UAT.ksav), before the fix:

- **Deferred note prose was left in the body box.** `ksav-lang.ts::drawStretch`
  replaced only `#גוף_הערה(...)[` with a chip and hid the closing `]`, leaving the
  definition's prose on screen at the bottom. In the browser the body box showed
  `ראש 1 סוף. עוד גוף. 1שורה ראשונה שורה שנייה`; the note text belonged in the notes
  box only.
- **Unclosed notes were not notes in the writer drawing.** The footnote coverage pass
  required `bodies.length > 0`, so `#הערה[לא נסגר …` stayed raw in the body box even
  though `notes.ts` already reads an unclosed note's body to the end of the document.
- **Nested notes were still chips in the notes box.** `opened()`/`showsWithin` only
  recognised a note whose own body was a piece of the narrowing. A note written inside
  another note's shown body was drawn as a `FootnoteWidget` inside the outer note's
  prose instead of its own prose, so the notes box was not WYSIWYG for notes on notes.
- **Headings written inside a note lost their heading style in the notes box.** The
  CSS rule that keeps an outer body heading mark from sizing the note's text
  (`.cm-notes-list .pm-h1/.pm-h2/.pm-h3 { font-size: inherit; font-weight: inherit; }`)
  also cancelled `#כותרת_בהערה` (and any heading written inside the note).
- **Deferred definitions in the notes box drew a redundant prose chip over the
  narrowing gap** even though the narrowing already hid the call's head; the body could
  also keep an overlapping decoration over the definition head.
- Verified as already safe but included in the new checks: multi-line inline notes,
  notes inside list items, and inline notes scrolled into view from off screen were
  already covered by their marker in the body box.

## What changed

- `ksav/app/src/notes.ts`: exported `unclosedBody` so the writer drawing uses the same
  reading of an unclosed note body as the note index.
- `ksav/app/src/ksav-lang.ts`:
  - Deferred definitions are collected up front and, in a body box, a definition is
    one marker chip over the whole `#גוף_הערה(...)[…]` call; a notes box that shows the
    body draws its prose instead and hides only the call's own scaffolding when nested.
  - Unclosed note commands are treated as notes whose body runs to the end of the
    document: marker chip in the body box (except while being typed, preserving #479),
    editable prose in the notes box.
  - Notes shown open in a notes box include notes nested inside a shown body; their
    own `#הערה[` / `]` markup is hidden and their words drawn as prose. Masks now skip
    open notes so inner markup is not swallowed.
  - Deferred/closed/unclosed note coverage is skipped for open notes, and nested notes
    are not chipped inside the notes box.
  - Headings written inside a shown note body get `pm-in-note` alongside their heading
    class.
- `ksav/app/src/styles.css`: restores heading size/weight for `.cm-notes-list
  .pm-h1.pm-in-note` / `.pm-h2` / `.pm-h3`.
- Tests:
  - Updated `ksav/app/test/prose.test.mjs` for the body box covering the whole
    deferred definition rather than exposing its prose.
  - Added `ksav/app/test/notewriting.test.mjs` (unit/state-level):
    deferred chip, unclosed note, nested note in notes box, note in list, and notes-box
    WYSIWYG markup/heading checks.
  - Added `ksav/app/test/rules/noteswriter.mjs` (browser rule): drives UAT.ksav and
    custom multi-line/deferred/nested/unclosed/in-list/off-screen documents in the
    derived new-user layout, checks notes box whole + WYSIWYG + editable in place,
    body box marker-only, and UAT 9–10 (Ctrl+Enter paragraph in a note, Enter in a
    footnote in a list does not write `פריט`).
  - Registered the browser rule in `ksav/tools/gate.mjs` and bumped the gate check
    count in `CONTRIBUTING.md`, `ksav/README.md`, `HANDOFF.md` from 73 to 74.
- Commit: `267097e4 fix(writer): show notes whole in the notes box and only markers in the body`.

## Verification

- Reproduced the failures before the change and re-ran the same browser probes after:
  deferred body prose gone from the body box; unclosed note now a chip in the body and
  whole in the notes box; nested note text shown whole and WYSIWYG in the notes box;
  heading inside note keeps heading weight; in-list/multi-line/off-screen notes remain
  marker-only in the body.
- Ran the new browser rule against the dev server with
  `KSAV_DEV_URL=http://127.0.0.1:5173/` and the named Chromium: **34/34 passed**.
  It runs against the built bundle in CI (no `KSAV_DEV_URL`), where it uses the normal
  `openApp` path.
- Not run, per the task's writer-only rule / batching instruction: `cargo build/check/test`,
  `npm test`, `tsc`, and the new unit test `notewriting.test.mjs` (syntax checked only).
  I also did not run the whole suite or rebuild `dist`.
- Cleaned up the temporary dev server/engine processes and symlinks started for the
  browser run.

## Screenshots

Before (headless Chromium, dev server):
- `~/.cache/ksav-crew/pi/notes-before-uat.png`
- `~/.cache/ksav-crew/pi/notes-before-multiline.png`
- `~/.cache/ksav-crew/pi/notes-before-nested.png`
- `~/.cache/ksav-crew/pi/notes-before-deferred.png`
- `~/.cache/ksav-crew/pi/notes-before-unclosed.png`
- `~/.cache/ksav-crew/pi/notes-before-inlist.png`

After:
- `~/.cache/ksav-crew/pi/notes-after-uat.png`
- `~/.cache/ksav-crew/pi/notes-after-multiline.png`
- `~/.cache/ksav-crew/pi/notes-after-nested.png`
- `~/.cache/ksav-crew/pi/notes-after-deferred.png`
- `~/.cache/ksav-crew/pi/notes-after-unclosed.png`
- `~/.cache/ksav-crew/pi/notes-after-inlist.png`
