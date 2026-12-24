# UAT big documents — work/uatbig

Worktree: `~/.cache/ksav-crew/w-uatbig`. Engine: the prebuilt binary
`~/.cache/ksav-crew/uat-bin/ksav serve 127.0.0.1:7910`. Front end:
this tree's `src/` built with `npx vite build` (no cargo, no `build:lex`: the
checked-in wasm lexer was unchanged) and served by a static+proxy server on
`127.0.0.1:7911` that forwards API routes to 7910. Driven through headless
Chrome at `/etc/profiles/per-user/$USER/bin/google-chrome` with real clicks and
key presses.

Document used: `avodah-zarah-mishnayos.org` from
`ksav/app/test/rules/corpus`, imported through File ▸ Import from Org (the
app's own conversion) and repeated 2–6 times: 92–277 KB and 482–1446 notes,
Hebrew with niqqud.

Repro file: `ksav/app/test/rules/uat-uatbig.mjs`

    cd ksav/app
    KSAV_CHROMIUM=/etc/profiles/per-user/$USER/bin/google-chrome \
    KSAV_DEV_URL=http://127.0.0.1:7911 node test/rules/uat-uatbig.mjs

Final result: 11/11 assertions passed.

## Bug 1 — a settled screen of notes asked the engine for the same words for ever, and the browser ran out of connections

**What a writer sees.** Open a large document with many notes on a line and
leave it alone. The mouse hover texts of the note chips keep being asked for at
about a hundred requests a second, with no end. On the 482-note document
(before the fix) a 5-second window saw 1897 `/words` requests. On a larger
window with the preview open the browser started answering
`net::ERR_INSUFFICIENT_RESOURCES`, the spell check, bracket analysis and
compile failed with "Failed to fetch", and the "משהו נשבר" crash panel covered
the app. The same storm makes a keystroke wait: the engine's 8 workers are
queueing hundreds of whole-document structure requests.

**Cause.** `src/words.ts` kept the last 48 answers (`KEPT = 48`), while one
screen of a sefer with many notes holds 59 chips (`document.querySelectorAll
(".pm-fn").length`). The drawing is made again for every answer that lands, and
each drawing rebuilt the chips; a source that had been evicted was asked again.
A cache smaller than one screen can never settle: the fix's test reads
`window.__asked.words.length` and 48 leaves it climbing for as long as the app
is open.

**Repro before fix.** `uat-uatbig.mjs`:
`uatbig · words: each note is asked for its words once, not once per redraw` —
1897 asks for 482 notes.

**Fix.** `ksav/app/src/words.ts`:
- `KEPT` is 512: a few screens of chips, so a redraw finds the answers in hand.
- At most 6 `words` requests are in the air at once (`slotGo`/`slotDone`); the
  first paint of a large document asks for every chip at once, which is what
  exhausts Chrome's connection pool.

**Commit.** `3a2641d9` — fix(app): keep a screen of note-chip words, so a sefer
stops asking for them for ever.

## Bug 2 — every keystroke asked the engine four whole-document questions, and typing in a large sefer lagged by a quarter of a second a letter

**What a writer sees.** In the 277 KB / 1446-note document a normal typed
character took about 250–540 ms to appear; a burst of ten letters took 5.4
seconds and `insertText` of four letters 478 ms. At 92 KB it was already about
200 ms per character. The keyboard path was blocked by synchronous work in
every keystroke, so fast typing fell behind the writer, not just behind the
engine.

**Cause.** The editor's update listener called `updateContextBar()` on every
document change and every selection. `drawContextBar` asks the engine
`structure` (near), `structure` (at) and `headingedit` / `listedit` through the
`remembered` shelf, and each miss calls `fetch` with `JSON.stringify` of the
whole document (the engine's `structure` service requires `text`; the `doc`
field only lets it skip rebuilding its index). Measured at 277 KB: a single
`fetch` of a 93 KB body cost 8.7 ms synchronously, so four or five of them per
keystroke cost 150–300 ms before the engine had even answered. Requests seen
for 4 keystrokes before the fix: 8 `/structure`, 4 `/insertedit`, 4
`/headingedit` (each carrying the whole document). Because the key included the
caret position, every new character missed the shelf and asked again.

**Repro before fix.** `uat-uatbig.mjs`:
`uatbig · typing: a burst of six keystrokes does not send the structure
questions per key` — `structure=12 insertedit=7 headingedit=6` (24 whole-
document requests for six characters); it is now ≤ 8 (one quiet-beat drawing).
The same file checks that all six characters still land in order.

**Fix.** `ksav/app/src/contextbar.ts`: `updateContextBar` now schedules
`drawContextBar` on a 250 ms quiet beat (`CONTEXT_QUIET_MS`), coalescing any
number of caret moves or keystrokes into one drawing. `onEditAnswer` still
redraws when an answer lands; the drawing reads the same shelf and asks the same
questions, so the ribbon shows the same thing once the writer stops.

Measured with the rebuilt front end: at 277 KB, 10 characters went from 5.4 s
to about 1.8–2.6 s of wall time (the remaining cost is the incremental scan and
the two CodeMirror views, not the strip), and `insertText` from 478 ms to
64 ms.

**Commit.** `7514fa6d` — fix(app): draw the context strip on a quiet beat, not
on every keystroke.

## What was measured and what was not

- Opening: a 92 KB / 482-note document (import + reload into the derived
  window) took 15–19 s; 277 KB / 1446 notes 18–22 s on an idle engine. Most of
  it is engine work (see the `/notes` and `/compile` timings below); no
  front-end change was made for it and it is not fixed here.
- Preview: opening the preview on the 46 KB / 241-note document and pressing
  the stale banner ran one `/compile` that took 12.2 s and returned 13 pages;
  the banner then cleared. After a reload no compile is requested until the
  banner is clicked. This is the engine's compile time (not fixed; the app was
  not changed).
- Scrolling, switching boxes, undo in the notes box of the large document, and
  fast typing all land their text and none of them threw. The scroll-position
  check refreshed the reading from the DOM in each frame; no blank area was
  seen after the document settled.
- Memory: the JS heap after opening the 277 KB document was 58–79 MB with no
  growth seen across the checks. Not a long soak.
- UI questions (not changed): the preview banner after a reload always starts
  "stale" even though nothing was edited; none of the strip's questions can be
  answered without sending the whole document because the engine's `structure`
  request requires `text` (a doc-key-only form would remove the cause rather
  than move it off the keystroke path).

Shortcuts taken that would be costly to reverse: none.
