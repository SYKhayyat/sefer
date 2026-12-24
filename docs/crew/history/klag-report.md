# klag — the ribbon's readouts and the note marker wait for the engine's answer

Worktree `work/klag` (branch `work/klag`), one commit on top of `63ae6f13`
(merge of `work/kedit`). Follows `kedit3-report.md`'s "UI needed" items 1 and 3.

Nothing was compiled or run beyond parsing: no `cargo`, no `npm test`, no `tsc`.
Run were `node --check test/ribbonanswer.test.mjs` and
`node --experimental-strip-types --check` over the six edited `.ts` files (all
parse). Every TypeScript edit and the new test are **unverified by a compiler**.

## The commit — `1afb057b`

### Item 1 — the ribbon redraws when an editing answer lands

- `ribbon.ts` needs an import (and its dependency on `edits.ts`) — done: an
  `onEditAnswer(() => { refreshAlignState(); refreshParagraphStyleBox(); })`
  listener. `refreshAlignState` covers the alignment buttons, the toggle faces
  and the font boxes (`refreshFontBoxes` is a pure local wrapper scan, so it
  never lagged, but it redraws with them).
- The paragraph-style readout was inline in `contextbar.ts::updateContextBar`
  (`#heading-level` and `#heading-level-number`). It is now
  `ribbon.refreshParagraphStyleBox()` — one function, called by the context
  strip on every caret move and by the ribbon's `onEditAnswer` listener. The
  context strip's style-list rebuild, `reconfigureShortcuts` and
  `refreshStylesPanel` stay where they were.
- The context strip already called `onEditAnswer(() => updateContextBar())` and
  that already reached `refreshAlignState`; the ribbon listener makes the
  ribbon's own readouts independent of the strip having been drawn, which is
  what the report asked for.

### Item 3 — a note marker is planned before it is written

- `edits.ts` gains `rememberedNow(key, text, ask)`: the awaited form of
  `remembered`, which keeps the answer on the same shelf key so the synchronous
  readers get the engine's answer instead of their fallback.
- `insertion.ts` gains `snippetAtNow(doc, from, to, snippet)` — the awaited
  form of `snippetAt`, catching a dropped ask and answering the marker as
  written (the same fallback `snippetAt` uses).
- `notes.ts` gains `noteChosen` and `noteMarker`, the pure spelling of the note
  marker (language translation, then the deferred-marker rewrite) that
  `applyPick` already used — one function now, so the marker that is planned and
  the marker that is written are the same string. `applyPick` itself is
  unchanged in behaviour (same signature, still pure and synchronous).
- `noteschooser.ts::applyNotePick` is now `async` and awaits `snippetAtNow` for
  the marker (`noteMarker`) before calling `applyPick`, so the shelf read inside
  `applyPick` hits the engine's answer. `insertion.InsertWiring.applyNotePick` is
  typed `void | Promise<void>` and `insertSnippet`'s `note` branch awaits it.

## Tests written (unrun)

`app/test/ribbonanswer.test.mjs`:

- the shelf read of `alignment.edgeAt` answers `null` before the stub's answer
  lands and the engine's edge after `settledEdits()`, and an `onEditAnswer`
  listener is told;
- `headings()` / `headingAt()` likewise: empty then the stub's heading row;
- `snippetAtNow` answers the engine's `plan` result, and the synchronous
  `snippetAt` for the same arguments then hits the shelf with one ask in total;
- two source-shape assertions: `ribbon.ts` registers `onEditAnswer` calling
  `refreshAlignState(); refreshParagraphStyleBox();`; `noteschooser.ts` awaits
  `snippetAtNow(` before `applyPick(`.

## Not checked

- The test was not executed (the suite needs the esbuild `.tmp-test` build,
  which this writer-only task forbids). `node --check` parsed it.
- The `async` change to `applyNotePick` was not type-checked; the one place
  `wireInsert` registers it (`main.ts`) accepts a function returning a promise
  where `void | Promise<void>` is declared, and the `smartnav.test.mjs` stub
  returning `void` is still assignable and `await`-able.
- The shelf's `insertedit:snippet:<from>:<to>` key ignores the snippet text:
  `rememberedNow` and `remembered` both ask for the marker's own string, and the
  two agree by construction (`noteMarker`), but a different snippet at the same
  from/to would read the previous answer. Pre-existing key shape; unchanged.

## UI needed

None. No button, screen or visible behaviour was added beyond the lag removal
the report already listed.

Shortcuts taken that would be costly to reverse: none.

## Resume — the shelf key names its question (`e32c1c71`)

A review of the commit above found the shelf key for `insertedit plan` at a
range was `insertedit:snippet:<from>:<to>`: it left out the snippet itself, so a
different snippet at the same range (a footnote then an endnote, say) read the
first one's answer. `insertion.ts` now builds that key in one place,
`snippetKey(from, to, snippet)`, and it names everything the answer depends on:
`from`, `to`, the snippet and `dirLang()` (the `whenSilent` tiebreak the engine
was given). Both `snippetAt` and `snippetAtNow` use it.

The rest of the shelf keys were checked for the same mistake; three more left
something out and are fixed in the same commit:

- `insertion.ts::docLangAt` — `doc-lang:<pos>` omitted `dirLang()`, which is the
  engine's `whenSilent` and decides a document with no letters in it.
- `shellmenu.ts::whyNot` — `insertedit:legal:<command>:<pos>` omitted
  `dirLang()`, same reason.
- `structure.ts::onTable` — `tableedit:<action>:<pos>:<cell>` omitted `fromEnd`,
  which is what the engine's `caret-in` is asked, so two carets in the same
  cell at different distances shared a slot.
- `headings.ts::asked` — `headingedit:<action>:<args>:<pos>` omitted `at`, the
  caret the edit is asked about when it differs from the predicate's caret
  (its only caller passes the same one today, so this was latent).

Checked and already complete: `alignment.ts` (`edge-at` — doc text + pos),
`contextbar.ts` (`canMakeList:${from}:${to}`), `headings.ts` `headings`,
`contents-depth`, `level-under` and `can:*`, `notenav.ts` (`at:<pos>`,
`delete-into` carries from/to/forward/mode), all other `structure.ts` keys
(`listedit:at`, `tableedit:at`, `listedit:<action>:<args>:<pos>`,
`tableedit:<action>:<args>:<pos>`, `para-in-note:<pos>`, `structure:<op>:<pos>`),
`edits.ts` `brackets:analyze` (keyed on the text), `insertion.ts`
`command-of` (text is the snippet).

### Test (unrun)

`app/test/ribbonanswer.test.mjs` section 2b: two different snippets at the same
`from:to` (footnote then endnote) each ask the engine and get their own answer,
and the synchronous `snippetAt` for the second snippet hits the landed answer
with no third ask. Parsed with `node --check`; not executed.

Not checked: no cargo, no tsc, no test run (writer-only task). The two `at`
positions in `headings.ts::asked` and the `fromEnd` in `onTable` are from
reading the code; their tests would be Rust-side or need a table fixture.

UI needed: none.
Not checked: the test was not run (no build allowed).

Shortcuts taken that would be costly to reverse: none.
