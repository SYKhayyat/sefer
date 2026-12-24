# gbio — commentator register (#46) and biography lookup (#52)

Branch `work/gbio`, worktree `~/.cache/ksav-crew/w-gbio`. Writer-only
session: no cargo build/check/clippy/test, no npm test, no tsc, no browser, no
network. Working tree clean at the end.

## Commits added

- `82e2d6be` *commentator: a map asking about many people reads places.json once*
- `d8d58e02` *commentator: the timeline row carries what is written of him and where he was*
- `33104c7f` *commentator: the record says what the place cache and the timeline row now carry*

## What was already in the tree (not redone)

**#46 — register, per-anchor join, timeline**

- `girsa_corpus::commentator::Register` (`b9c7093`): people grouped by
  `girsa_hebrew::normalize`, life span from earliest start to latest end,
  attribution as a typed field with the qualifier as written, `also_called`,
  English name lookup when unambiguous, `unplaced` names counted
  (`d2c8abf5`, `6cf58400`).
- Per-anchor join (`3c7d28c2`): `girsa_app::mefarshim::Marks::who` /
  `everyone` and MCP `on_line` — who has a unit at a segment, each class with a
  person where the catalogue names one.
- Whole register over MCP `commentators` in chronological order with a stretch
  window (`cf903550`), `chronological()` monotone by start year with undated
  last.
- Timeline surface in the window (`bbc4d3f7`): `view::CommentatorsView`,
  `commentators` shell command (`commands/people.rs`), `TimelineView`
  (`app/src/timelineview.ts`), filter, doubts as written, anonymous/unplaced
  foot.
- Places data model (`c0f97ab5`): `girsa_corpus::places`, `places.json` at the
  corpus root, optional coordinates, source + version required, four-state
  answer; MCP `commentator` carries `place`.

**#52 — biography loader and tool**

- `girsa_corpus::biography` (`biographies.json`, version + source, four-state
  answer, duplicate lives and sourceless/versionless files refused whole,
  metadata-stamped cache), MCP `biography` (works for a base-text author with
  no register entry) and `commentator`'s `biography` field; tests in
  `a_biography_says_where_it_came_from.rs` and
  `a_biography_is_told_with_its_source.rs`.

## What this session added

### 1. `places::answer` is cached by the file's metadata (`82e2d6be`)

`places.rs` opened and parsed `places.json` on every call, where `biography`
already re-read only on a metadata change. The same `Stamp`/`Cached` shape is
now in `places`, so a timeline or map asking about many people in a row parses
once, and a replaced or removed `places.json` is seen on the next question.
Held by `a_replaced_places_file_is_read_again_on_the_next_question` in
`crates/girsa-corpus/tests/places_are_optional_and_say_where_they_came_from.rs`.

### 2. The window's timeline row carries biography and place (`d8d58e02`)

`view::CommentatorRow` (what `commentators` hands the window) stopped at the
register fields. It now carries:

- `biography: girsa_corpus::biography::Answer` (#52)
- `place: girsa_corpus::places::Answer` (#46)

both asked by `person.key` — the same normalized key MCP `commentator` joins
on — and both in the four states (`no_file` / `unread { why }` / `silent
{ version, people }` / `told` with `source` and `version`). The TS row type in
`app/src/api.ts` gained `BiographyAnswer`, `PlaceAnswer` and the two fields;
`app/test/timelineview.test.mjs`'s helper row got the shape. **No window code
(DOM, layout, events) was changed.**

Held by `the_timeline_row_carries_what_is_written_of_him_and_where_he_was_with_their_source`
in `crates/girsa-app/tests/the_people_are_told_in_order.rs`: a scratch shelf
(not the shared fixture) with two invented works and clearly fake
`biographies.json` / `places.json` files spelling the author with the other
quote mark; asserts `no_file` before, `told` with source/version/coordinates
after, `silent` for the person not in the files, and the same on the wire.

### 3. Record updated (`33104c7f`)

`PLAN.md` entries for #46 and #52, `docs/PLAN-2026-12-17.md` items 14 and 15,
and two new `tools/coverage-manifest.json` invariants with matching
`docs/coverage.md` rows:

- *A person's row in the timeline carries what is written of him with its source*
- *A replaced places file is read again, not answered from the last parse*

## Status per issue

### #46 — PARTIAL (the map surface and places data only)

Everything in the acceptance section is in the tree: "Rashi" resolves with era,
corpus coverage, canonical names and attribution status; "Berakhot 2a" gives
the classes with units there and a person behind each; the chronological
timeline renders undated people last and does not invent dates. The register
row now also hands the window the place answer.

**Left:** the map surface (a window surface, deliberately not written here),
and a `places.json` — the corpus carries no geography, so no places file ships
and every shelf answers `no_file`. As the ordered plan already said, the
timeline is the always-available surface.

### #52 — PARTIAL (data and drawing only)

The lookup, the standalone base-text-author tool, the cache and now the row
that carries the answer to the window are in the tree.

**Left:**

1. **The data file.** No `biographies.json` ships, so every shelf answers
   `no_file`. See the data note below.
2. **The window drawing it.** Listed under UI below.

## Open data only, with the source shown — data note

- `~/.cache/ksav-crew/research/bio/report.md` (23 December) is
  **status: in progress**: Wikidata (CC0 claim, quotes recorded), Hebrew
  Wikipedia (CC BY-SA 4.0 claim), Sefaria (pending), Wikisource / 1906 Jewish
  Encyclopedia (pending). Per the task, those licence claims are treated as
  **unverified**; no dataset was shipped from them.
- A local Otzaria biographies file exists at
  `~/.local/share/otzaria/biographies-app.json.gz` (v0.3.1, 4,305 entries,
  built 2026-10-26). Its own header states
  `AGPL-3.0 with an attribution term: any use of these biographies must credit abaye (see NOTICE)`,
  and its credits include a CC BY-NC-SA 2.5 source. That is not open data of
  ours to lift (and #52's own comment says to source or license our own), so
  **it was not used, read into the tree, or converted**. Nothing was invented
  to fill the file.
- Possible later source for the **places** file only: the local Sefaria
  schemas carry `compPlace` / `pubPlace` per work, which the corpus import
  does not currently carry into `Work`; Sefaria's licence is listed as pending
  in the research report, so this is a data decision, not taken here.

## UI needed (for the one design pass; nothing was changed in the window)

1. **A person's biography on the timeline.** When a row is opened/expanded
   (or in a profile column), draw `row.biography`:
   - `told`: the text, with `source` and `version` visible beside it (not in a
     tooltip only).
   - `silent`: "nothing is written of this person" with the file's edition and
     the count of people it does cover — not an empty box.
   - `unread`: the refusal reason, so a malformed file is seen rather than
     reading as "no biography".
   - `no_file`: the ordinary state today; a plain sentence, not an error.
2. **A name lookup for an author not in the register** (e.g. the author of a
   base sefer): the MCP `biography` tool answers this, but the window has no
   command for it yet. Needs one thin Tauri/service command wrapping
   `girsa_corpus::biography::answer(root, name)` (and `registered` from the
   register) plus a small lookup surface that shows the same four states and
   the `source`/`version` of a `told`.
3. **The map surface (#46).** Draw the people whose `row.place` is `told`, with
   optional coordinates: a person with `told` and no coordinates belongs in the
   list/table of places but cannot be plotted; a shelf with no `places.json`
   keeps the timeline and says the map has nothing to place rather than drawing
   an empty map. A `told` place's `source` and `version` should be shown with
   the map or its list.
4. No new buttons were added by this session. The timeline panel already opens
   from the toolbar / `Ctrl+Shift+O`; items 1–3 are the drawing work.

## What was run, and what was not

Ran:

- `cargo fmt -p girsa-corpus` and `cargo fmt -p girsa-app` (format only).
- `node --check app/test/timelineview.test.mjs` (passes).
- `node tools/check-coverage.mjs` (green: "every surface is where the manifest
  says, and every pinning test mentions what it pins"; JSON manifest parsed).
- `node tools/commands.mjs` (green; no command surface changed).

**Not run** (writer-only rule): `cargo build/check/clippy/test`, `npm test`,
`tsc`, any browser or Tauri window. The new Rust test and the edited `view.rs`
are unverified by a compiler; the new TS union types are unverified by `tsc`.
The most likely compile points are the scratch-shelf `Work` serialisation in
the new test and the `PlaceAnswer` union in `api.ts` (structural, copied from
the serde shapes already asserted in the MCP biography test).

## Things for the owner to decide

1. **Biography dataset and terms** — which open collection (Wikidata? Hebrew
   Wikipedia? a licensed sefer such as toldot tannaim?) and whether its licence
   claim is verified; then `biographies.json` can be generated/shipped at the
   corpus root (shape is in `crates/girsa-corpus/src/biography.rs`). The
   research report is still in progress and unverified.
2. **Places dataset and terms** — which registry (or Sefaria schema places,
   once its terms are settled) for `places.json`; the map UI is waiting on it.
3. Whether a window profile should carry the licence/attribution text as well
   as the `source` string today records; if so that is a small schema addition
   to `biography`/`places`, not made here.
