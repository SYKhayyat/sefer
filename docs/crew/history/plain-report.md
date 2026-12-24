# Report — #373 retire app/src/plaintext.ts

Commit: `f8ffab35` on `work/ds9-plaintext` (one commit for the issue).
Worktree: `~/.cache/ksav-crew/w-plain`.

## What changed

- **Deleted `ksav/app/src/plaintext.ts`** (`plainText`, `plainTextIn`,
  `plainTextApart`, `countsOf`, `tallyOf`, `markupPassCount`) and
  `ksav/app/test/plaintextcost.test.mjs`.
- **Added `ksav/app/src/words.ts`**: the view's one door to the engine's `words`
  service. It caches per backend instance (`WeakMap<Backend, Shelf>`), bounded by
  48 requests and 4M characters of text, shares one in-flight request for the
  same `(text, from, to)`, and returns `""` on a refused/missing backend without
  caching the failure. `wordsCached` is a pure cache read (never asks).
- **The seven readers now ask the engine's `words`:**
  - demo line: `noteschooser.ts::fillNotePreview` (already async);
  - word count: `wordcount.ts::countNow` (debounced `setTimeout`, now async; stale
    answers dropped by comparing the document text; `tallyOf` moved here);
  - notes/marks/find/history rows: `panelrows.ts` (`gist`, `flat`, `lineAround`,
    `noteList`, `markList`, `historyList`, `findList` are async), called from
    `rowlists.ts` (`renderNotesPane`, `renderMarksPane`, `renderFindPane`) and
    `snapshots.ts::renderHistory`;
  - review excerpt: `review.ts::excerpt` (async), `panelviews.ts::reviewPanel`
    (async, excerpts fetched together with `Promise.all`), `reviewpanel.ts`
    (async);
  - note chips: `ksav-lang.ts::FootnoteWidget` (`toDOM` reads `wordsCached`, asks
    in the background on a miss and writes the title when it lands);
  - note-delete hint: `notedelete.ts::firstWords` (key still consumed and marker
    selected synchronously; hint arrives when the engine answers);
  - pinned-note title: `narrowing.ts::noteSpan` (reads cache; a miss schedules one
    shared 250 ms debounce over the latest note source).
- **Main refresh path** (`main.ts::refreshSidePanes`) awaits the now-async pane
  renderers and re-checks the document text between them.
- **Ratchets lowered:**
  - `boundary.test.mjs`: `READERS` 83 → 82; `plaintext` entry removed from
    `MODEL` (`DEBT` 5 → 4); `plaintext` removed from `GRAMMAR`; `NO_SERVICE_YET`
    comment updated.
  - `owners.mjs`: `UNOWNED` 22 → 21; `UNOWNED_MODULES` 16 → 15.
  - `ownership.mjs`: `plaintext` and `panelrows` removed from `CLASSIFIED`;
    `words` question `view` → `[]`; `wordcount` reason updated.
  - `expected.mjs`: the `owners · the words a range holds · the view does not
    answer it too` row removed.
  - `readers.mjs`: `MODEL_OF_VIEW` 16 → 15; `READERS` 42 → 40; `plainText(` left
    the population regex/comment.
  - `mutants.mjs`: `boundary-debt-without-service` now edits `spans`/`scan`.
  - `incremental.mjs`: the `markup` work counter (`markupPassCount`) retired with
    plaintext; `counters.ts`/`compile.ts` no longer expose it and
    `counters.test.mjs` no longer asserts it.
- **Long-way definition:** already moved to the engine in `2f09cba9`
  (`engine/src/words.rs::tests::long_way` +
  `the_words_are_the_long_ways_over_the_corpus`, over `note-oracle.json`). Our
  Rust change is comments only (records that the TS definition is gone and that
  this is the definition, not a blessing of the old bug). `words.rs` already has
  the nested-argument sentence test (and the two-level case).
- **Fences/tests moved with it:**
  - `rules/scanners.mjs` no longer bundles plaintext or compares the TS answer;
    the row is retired because the engine's `words` service is the only answer
    and `engine/src/words.rs` holds the fence. Also removed its now-unused
    `wordsByEngine`/`rangesOf`.
  - `rules/expected.mjs` dropped the now-passing owners words row.
  - `enginefacts.test.mjs`: removed the `plainText` behavior assertions (covered
    in `engine/src/words.rs`); prohibition now allows only `spans.ts` and adds a
    check that `plaintext.ts` is absent.
  - `spans.test.mjs`: plain-text assertions moved to `spell.checkableText` (the
    speller's prose surface); no local word stripper.
  - `drawcost.test.mjs`: chip assertions now check the engine answer via the
    shared cache (`wordsOf`), no `.words` method on the chip, one ask per source
    and no scan-memo use.
  - `panelrows`, `find`, `marks`, `review`, `panelviews`, `writer`, `narrowing`
    tests await the async readers and use the new `app/test/fakewords.mjs` stub
    (`stubWords`, restored in `finally`).
  - New `app/test/words.test.mjs` covers cache hit/sharing/failure/no-backend/
    fresh-backend and `tallyOf`.
  - `layout.test.mjs` and `paneRefresh.test.mjs` source assertions updated for
    `wordsOf` and `export async function renderNotesPane`.

## How each synchronous / typing-path caller avoids a round trip per keystroke

- **Note chips (`FootnoteWidget.toDOM`)**: sync DOM draw; reads `wordsCached`
  keyed by the note's source. Unchanged notes are cache hits; the note being
  typed in is drawn open, not as a chip, so a keystroke does not ask. A new
  source asks once in the background and fills `title` on the drawn node.
- **Pinned-note title (`narrowing.ts::noteSpan`)**: runs inside a CodeMirror
  state update, so it never awaits. It reads the cache; a miss sets a pending
  source and arms **one** module-level 250 ms timer (reset only when idle), so a
  burst of typing produces one ask after the pause, not one per character. The
  next span read gets the cached answer.
- **Note-delete hint (`notedelete.ts`)**: Backspace/Delete on a marker consumes
  the key and selects the marker synchronously; only that marker press asks for
  the note's words (cached by body), never ordinary typing.
- **Word count (`wordcount.ts`)**: the existing 200 ms debounce stays; the ask is
  awaited inside the timer callback, one per pause, and a stale answer is dropped.
- **Notes / marks / find / history rows (`panelrows.ts`)**: asked on the
  debounced `refreshSidePanes` beat or panel open/compile, not on keystrokes;
  per-source cache dedupes unchanged notes/marks/lines.
- **Review excerpt**: asked when the review panel is built (open/decide/debounced
  side-pane refresh), all excerpts in parallel, cached by mark body.
- **Chooser demo line**: already async when a pick preview is requested; one
  words ask for the current document.

## What is unbuilt / unrun (writer-only task)

- No `cargo build`, `cargo check`, `cargo clippy`, `cargo test`, `npm test`,
  `tsc`, `esbuild`, `node test/run.mjs`, or rule fences were run.
- Only `node --check` was run on every changed `.mjs` (all passed), plus a
  read-only Node static count of the two ratchet populations to confirm
  boundary readers = 82, readers discovered = 40, model modules = 15, unowned
  decisions = 21, client model modules = 15.
- Rust change is comment-only; `cargo fmt` was not needed/run.

## Unsure / UI needed (for the one design pass; no UI redesign made here)

1. **Pinned-note pane title**: on a cache miss the title is `""` (rendered as the
   existing `narrowedNoTitle` text) until the debounced words answer lands. No
   pane-head/status refresh is triggered when that answer lands; it appears on
   the next head refresh/read. Needed UI: a pending title state, or refresh the
   pane heads (and any status line showing the narrowing title) when the answer
   arrives.
2. **Note chip hover title**: first draw has an empty `title` until the engine
   answer lands, then the already-drawn node is filled in. Needed UI: decide
   whether to show a pending affordance or accept the brief empty tooltip.
3. **Note-delete hint**: the hint text now appears a round trip after the first
   press instead of immediately. Needed UI: a pending hint or keep the selection
   feedback only.
4. **Async panels**: notes/marks/find/review/history now fill after their engine
   words answers; on first open the surface can be briefly empty (previously
   the rows were built synchronously in the view). Needed UI: loading/empty
   distinction if visible delay matters.
5. **No batching in `words.ts`**: first open of a large notes/marks pane asks
   one small `words` request per distinct note/mark body (in parallel), and the
   history modal asks one per snapshot body (whole documents). Cache prevents
   repeats across keystrokes/redraws, but there is no single batched
   multi-range service call; if that burst matters a batched engine op or a
   per-document prefetch would be the follow-up.
