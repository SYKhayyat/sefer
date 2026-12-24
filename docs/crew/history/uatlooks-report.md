# uatlooks — what the app looks like

Work only in `~/.cache/ksav-crew/w-uatlooks` (branch `work/uatlooks`).
Repros: `ksav/app/test/rules/uat-uatlooks.mjs`.
Run: `KSAV_DEV_URL=http://127.0.0.1:7908 node test/rules/uat-uatlooks.mjs`
(engine on `ksav serve 127.0.0.1:7907`). Screenshots: `~/.cache/ksav-crew/pi/looks-shots/`.

Measurements are computed styles and element geometry from the running app. The
script opens each document the way a writer does (File ▸ Open), lets the layout
derive (two reloads: the first derived open draws the notes box on the second
load in this branch), and reads the DOM.

## 1. A mark on the note's anchor bleeds into the note's own words

Family: `fix(prose): keep the anchor's mark out of the note's words in the notes box` (`8f18e031`).

**What it looked like.** A note written inside bold was bold in the notes box; a
note inside italic was italic; a note inside a quote was muted and italic; a note
inside `#מקור` was 12.75px; a note inside `#קטן` was 12.3px; a note inside
`#סימון` carried the yellow band; a note inside `#צבע(...)` was red. The notes box
shows the note body, but the mark decoration made for the prose around the marker
(whose range covers the whole call) also covered the note body.

**Cause.** `ksav-lang.ts::inSight` filtered a notes box's decorations only by
"touches a shown piece" (`showsAny`), so an ancestor mark that spans the note call
was kept in the note's body.

**Fix.** A notes box drops a mark decoration unless it lies wholly inside one
shown body. A mark belonging to the note itself is inside the body; one reaching
past it came from the anchor and is dropped.

**Repro.** `uatlooks · anchor style: …` — nine checks, all red before, green after.

## 2. A table cell lost the styles of most inline marks

Family: `fix(prose): draw a table cell's inline marks with the body's own classes` (`999e9636`).

**What it looked like.** In a table cell `#ציטוט`, `#מקור`, `#גופן_שונה`,
`#גודל_גופן`, `#הזחה`, `#אזהרה`, `#הצלחה`, `#תיבה`, `#מרווח_אותיות` rendered as
plain words. `#קוד` had no fill and no padding; `#קו_חוצה` had no line-through;
`#עילי`/`#תחתי` were browser sup/sub, not the `.pm-sup`/`.pm-sub` sizes. The body
showed all of them.

**Cause.** `ksav-lang.ts::INLINE_TAG` (the HTML string renderer used for table
cells) mapped only a dozen commands, and used bare `<strong>/<em>/<u>/<s>/<code>/
<sup>/<sub>` for them, while the body uses `.pm-*` classes with their own tokens.
The two paths disagreed about the same construct.

**Fix.** The table cell renderer now builds the same `.pm-*` classes as the prose
body (and the full set of body marks). Classes not in the table renderer before
(`pm-strike`, `pm-code`, `pm-quote`, `pm-source`, `pm-otherfont`, `pm-big`,
`pm-indent`, `pm-warn`, `pm-ok`, `pm-box`, `pm-sup`, `pm-sub`, `pm-tracked`) are
there.

**Repro.** `uatlooks · table cell: every inline mark keeps the body's class` and
the six style probes.

## 3. A note inside a table cell was a `*`, and the body's chips were numbered behind the notes box

Family: `fix(prose): number notes in tables and nested notes as the engine does` (`cfb7a549`).

**What it looked like.** The table cell draw a note marker as `*` (always), while
the notes box headed the same note `הערה 2`. The next body chip read `2` and the
one after `3`, although the notes box called them `3` and `5`: the body skipped
the nested note and the table note when numbering. The visible body markers were
`["1","2","*","3"]`; the depth-1 notes box heads were `["1","3","4","5"]`.

**Cause.** `renderInline` wrote a literal `<sup class="pm-fn">*</sup>` for a note
in a cell. The numbering counter (`numbered`) only advanced for notes the main
loop drew as chips; notes inside tables and notes nested inside another note were
skipped, so every later chip was behind the engine's index (which numbers all of
them).

**Fix.** One document-order numbering pass before drawing (`noteLabels`), counting
all notes the engine counts; the table renderer receives the note's label from
that pass. The `counted` basis is filled from the same sequence so an edit still
renumbers as before.

**Repro.** `uatlooks · note numbers: the body's chips are the notes box's
numbers` and `… no chip is a star`.

## 4. Parallel text printed as raw markup

Family: `fix(prose): draw parallel text as its two sides, not its markup` (`143fdcd7`).

**What it looked like.** `#מקביל(פריסה: "טורים", עיגון: "עוגנים")[צד שמאל][צד ימין]`
showed its command name, argument list and both brackets in the middle of the
body line. Both sides were readable, but the raw markup was on screen.

**Cause.** `PROSE_STYLE` had no entry for `מקביל` / `parallel`, so `proseClass`
returned null and the drawing skipped the call entirely.

**Fix.** `מקביל` (and its alias `parallel`) maps to `.pm-parallel`, which hides
the call head and brackets and gives each side a left edge rule.

**Repro.** `uatlooks · parallel: …` — command name, argument list and brackets
are not in the body text, both sides are.

## 5. Colours ignored the written colour, and the dark theme made them unreadable

Family: `fix(prose): draw the colour that was written, and keep text colours legible in the dark theme` (`7a711296`).

**What it looked like.** `#צבע(rgb("#1565c0"))[כחול]` was drawn the same red as
`#ב91c1c`. In the dark theme `.pm-color` was `#b91c1c` on `#0b1220` (contrast
2.89), `.pm-ins` was `#15803d` (3.73), `.pm-del` was `#b91c1c` (2.89). All three
were hard-coded literals with no dark-theme token.

**Cause.** `.pm-color`, `.pm-ins`, `.pm-del` were literal colours in `styles.css`;
prose mode mapped `#צבע(...)` to a class and dropped its argument.

**Fix.** `#צבע` (and a filled `#רקע`/`#סימון` with a colour argument) parses its
colour argument safely (hex or numeric `rgb`) and carries it on the decoration:
the light theme draws the written colour, the dark theme mixes the written colour
toward white for legibility, and fills pick dark or light ink from the fill's
luminance. `.pm-color`, `.pm-ins`, `.pm-del` use light/dark tokens. The table
cell renderer carries the same style.

**Repro.** `uatlooks · colour: …` — written blue is blue, and contrast is measured
against the editor background in both themes.

## Matters of taste (not changed)

- A note written inside another note shows its words open inside the parent's
  notes box with no marker chip, and the same words appear again in the child's
  own box. This is deliberate in the drawing code (a nested note is read as prose
  in the box that shows it), but it is why a reader sees the child's text twice.
- The body's raw-source view still shows the markup (expected); the notes box in
  the first-open derived layout is not drawn until the next reload on this
  branch (functional, already fixed on `work/uatnotes` — not a look).
- `#גודל_גופן(24pt)` is approximated as the same `pm-big` step as `#גדול`
  instead of the written point size; `#גופן_שונה` always uses David Libre.
  Approximation, not a lost style.
- `#ציטוט` and `.pm-parallel` are inline marks with an inline-start rule, so a
  quoted run that wraps onto a second line carries the rule only where the browser
  splits the inline box — consistent with how the app already draws inline
  callouts.

## Screenshots

All in `~/.cache/ksav-crew/pi/looks-shots/`:

- before: `note-mark-bleeds-into-notes.png`, `table-styles-lost.png`,
  `table-note-star.png`, `parallel-raw-markup.png`, `color-dark-contrast.png`,
  `dark-theme-rich.png`, `nested-notes-no-marker.png`.
- after the fixes: `note-mark-bleeds-into-notes-fixed.png`,
  `table-styles-lost-fixed.png`, `table-note-star-fixed.png`,
  `parallel-raw-markup-fixed.png`, `color-dark-contrast-fixed.png`,
  `dark-theme-rich-fixed.png`.

`nested-notes-no-marker.png` is the matters-of-taste item: the child note's words
appear inline in the parent's notes box with no chip, and again in the child's own
box. That behaviour was left as designed and reported above.

## Verification

- `npx vite build` — passed (`✓ built in 52.62s`); the rebuilt `dist/` is what the
  repro runs against.
- `KSAV_DEV_URL=http://127.0.0.1:7908 node test/rules/uat-uatlooks.mjs` —
  **39/39 passed** after the fixes. Before the fixes it was 13/39, with the red
  lines naming the five families above.
- Dark-theme contrast after the fix: `#צבע` blue `7.73`, red `6.66`; `.pm-ins`
  `10.74`; `.pm-del` `6.77` (all above 4.5). Light theme `5.56`–`6.26`.
- `npm run build:lex` could not complete in this container because the wasm
  linker `lld` is not installed (`error: linker `lld` not found`); no Rust source
  is changed by this work, and the existing bundled wasm was used for the
  verification build.
