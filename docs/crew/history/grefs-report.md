# Grefs task report — Girsa #45, #47, #46 (data and engine layers only)

Worktree `~/.cache/ksav-crew/w-grefs`, branch `merge-grefs`.
No cargo build/check/clippy/test was run, per the task; `cargo fmt --all` ran
and parsed every touched file. Tests are written and **unrun**. Nothing from
`sefer-crates` or Girsa's Source Packet code was touched.

## #45 — quoted sources as live refs

**Status: PARTIAL (engine-level parts done; some listed below need a decision,
real data, UI, or the #64 packet work)**

Already in the tree and skipped: typed `girsa_link` edges distinguish the
commentary anchor (`comments-on`) from quoted-source edges; `girsa_app::quoted::in_the_words`
puts the citation on the words where the line's link stands behind it and follows
the redirect table; `links` MCP already carries `quoted`; the chain/fork follow
moved and deleted places.

Done in this pass:

- **Reverse citation mapping (issue item 3)** — `git show f17de181`.
  `girsa_app::quoted::cited_by(shelf, &Standing) -> Citations` reads the incoming
  half of the link graph, groups by citing work, excludes the commentary anchor
  (`comments-on`) and claimed parallels (`parallel-to`), excludes rejected links,
  and returns `incoming_unknown` / `incoming_damaged` rather than an empty list
  when the cache is missing. The incoming half is asked through `Standing`, so
  both ends follow the redirect table. Exposed over MCP as the read-only tool
  `cited_by` (beside `links`), shaped like `links` with a `kinds` summary and
  each citing row.
- **A mekor naming two seforim** — same commit. `citing::offered` keeps every
  reading of an ambiguous title; `linkify` still keeps only the certain ones
  (its existing rule and test are unchanged). `quoted::in_the_words` accepts an
  ambiguous citation only when exactly one reading has a link of the line behind
  it; two readings with links still stay ink.
- **Follow-up** — `9a3905f5`: duplicate identical readings are not an
  ambiguity, and the unread text field was dropped from `offered`.
- **Tests (unrun)**: engine integration tests in
  `crates/girsa-app/tests/a_quoted_source_in_the_words_is_a_live_reference.rs`
  (`the_works_that_cite_a_place_are_its_citations_and_not_its_anchors`,
  `the_citation_index_follows_a_place_pushed_down`,
  `an_ambiguous_mekor_is_settled_when_only_one_sefer_has_the_link`), unit test
  `an_ambiguous_citation_keeps_both_readings_for_a_caller_with_evidence` in
  `citing.rs`, and MCP wire test `a_place_is_told_which_works_cite_it` in
  `crates/girsa-mcp/tests/a_mekor_in_the_words_is_told_with_where_it_leads.rs`
  (fixture now writes its quote row into the landing file too).

Left / not done:

- **Stored per-unit quoted refs (item 1)**: the graph stores the typed edges
  (anchor vs quote) distinctly, but the words-in-text extraction is still worked
  out per ask, not materialised as a second per-unit record. Decision whether
  to store a derived index (cost/staleness) was not taken; no duplicate store
  was invented.
- **Source Packet (item 5)**: SKIPPED — packet field changes are the #64 task
  on `merge-bugs` (and `sefer-crates`), explicitly out of bounds here.
- **Window render (item 2)**: UI not changed. Needed: reader draws a line's
  `quoted` spans as live links (click opens `Place::opens()`; gone/moved marked)
  and can offer the reverse `cited_by` list.
- **Chain walk past a moved place** stays in stored names by design; not
  changed.
- **Not verified on a real shelf**: how many written mekoros a link stands
  behind, and cost of the reverse query on a long inbound file.

## #47 — parallels relation and compare desk

**Status: PARTIAL (existing engine implementation verified/covered; detection,
packet and UI remain)**

Already in the tree and skipped: `EdgeType::ParallelTo` with provenance,
correction-layer reject/retype/draw, redirect-aware `girsa_app::parallels::at`
(lane) and `parallels::compare` (two places side by side, ref pair,
`Compared::pair`, `Compared::seat`); MCP `parallels`, `compare`; existing
resegmentation/rejection/`shared_words_are_not_a_parallel` tests.

Done in this pass:

- **Range-anchor test** — `git show 71ee5332`.
  `a_parallel_claimed_between_two_runs_is_offered_on_every_place_inside` in
  `crates/girsa-app/tests/shared_words_are_not_a_parallel.rs` pins the issue's
  unit: an `Anchor::span` parallel claim is offered on each segment inside the
  run and the comparison opens from either place. No engine code change was
  needed; this closes a gap in coverage.

Left / not done:

- **Detection (item 1/3, initial set)**: SKIPPED — needs an owner ruling
  (documented as ordered-plan item 5): our own echo-detection rule, a judged
  sample to measure false parallels, and whether `Method` gets an
  algorithmic/editorial provenance value (currently `SefariaSeed`,
  `OtzariaSeed`, `ByHand`; no value for an algorithm-made claim).
- **Source Packet pair (item 4)**: SKIPPED — #64 packet work on `merge-bugs`.
- **Window surfaces**: UI not changed. Needed: a selectable parallels lane / a
  "jump to parallel" action on the unit, and a two-column compare desk using
  `parallels::compare` + `Compared::seat` (no shell command/button exists).
- **Not verified on a real shelf**: multiple claims/runs per place.

## #46 — commentators register

**Status: DONE for the data/engine layer; map data/UI remains (PARTIAL at issue
level because a map surface and real place data do not exist)**

Already in the tree and skipped: `girsa_corpus::commentator::Register` (keys by
normalizer, era/years, ordered `chronological`, `also_called`, `en_name`,
per-work attribution with `Doubted`, `unplaced`), per-anchor `Marks::who` +
MCP `on_line`, MCP `commentator` / `commentators`, and the window timeline
(`CommentatorsView`).

Done in this pass:

- **Optional place data model + loader** — `git show c0f97ab5`.
  New `girsa_corpus::places` module (schema/loader only, no invented real
  content): optional `places.json` at the corpus root, versioned and with
  source/provenance per row (entry override or file default), joined by the
  register's normalized key, optional `latitude`/`longitude` beside the
  required place name. Refuses whole a file with no version/source, a nameless
  or placeless entry, half a coordinate, a coordinate off the map, or two
  entries under one normalized name. `places::answer` reports four states
  (`no_file`, `unread`, `silent`, `told`) instead of an empty place. MCP
  `commentator` now carries `place` beside `biography`.
- **Tests (unrun)**: `crates/girsa-corpus/tests/places_are_optional_and_say_where_they_came_from.rs`
  using clearly fake names/places only (`Test Person`, `Exampleville`,
  `Another Person`, `Nowhere`).
- **Formatting follow-up** — `f6251d41`.

Left / not done:

- **Map surface**: UI not changed; no map draws `places`. Needed: a map view
  reading the `place` answer, with the timeline staying the always-available
  surface.
- **Real geography data**: `places.json` is absent from the corpus; we did not
  invent biographies/places/attributions. Needs real, sourced place/coordinate
  data and an owner decision on the file's contents/verification.
- **`commentators` list rows / window timeline DTO** do not include `place`
  yet (only the single-person `commentator` answer does); adding it to the
  list/timeline is a small follow-up once real data exists.

## Owner decisions / real data needed (summary)

1. #45: whether per-unit quoted refs should be materialised in storage (vs
   derived per ask, as now); whether the chain walk keeps stored names; Source
   Packet quoted refs wait on #64.
2. #47: the detection ruling — algorithmic echo/parallel rule, judged sample,
   and provenance vocabulary/confidence in `Method`; initial parallel set needs
   a real corpus. Source Packet pair waits on #64.
3. #46: source and content of real place/coordinate data for `places.json`
   (schema name/fields are a new proposal and can be changed), and the map
   surface.
4. UI changes (none made): #45 live quoted-mekor rendering + reverse "who
   quotes this" surface; #47 parallels lane/jump + compare desk; #46 map.

## Compile confidence

Only `cargo fmt --all` ran (it parsed all touched files). The following are the
places I cannot compile-check here: new `cited_by`/`Offered` scan code in
`girsa-app`, the new MCP tool/catalogue branch, and the new `places` module.
I read the real types/signatures before writing; no build/clippy/test was run
per the task rules.
