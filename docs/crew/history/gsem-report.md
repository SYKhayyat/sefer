# Girsa #19 — regular / semantic / hybrid search, every surface, and the lane's status contract

Worktree `~/.cache/ksav-crew/w-gsem`, branch `work/gsem`.
Base was `c708d3a8`. **What the tree already had:** the engine layer of #19
landed in `b26784f4` (already an ancestor of the base): `girsa-nearby::pick`
with `Pick { Regular, Semantic, Hybrid }`, `Searcher`, `Request`, `Answer`
(separate `regular` and `semantic` fields, `lane_coverage`, `unavailable`,
`fell_back`), `Unavailable` and `Adjacency::ask_and_why`, plus its integration
test file. Nothing in that engine layer was redone. The gaps left were: no
surface offered the three choices, no status contract beyond off/adrift/on, and
nothing pinned "lexical search and status polling stay responsive while the
semantic index builds".

Nothing was built, checked, clippy'd, tested, type-checked or formatted by
`cargo` (writer-only rules). `rustfmt --edition 2021 --check` passes on every
changed Rust file (so they **parse**; nothing is known to compile or pass). No
network, no subagents, nothing pushed, no `.comtai/` or other tool files
committed.

## Commits (one per step)

| Commit | What |
| --- | --- |
| `c9ef0dff` | `mcp: search offers regular, semantic or hybrid, with the two groups kept apart (#19)` |
| `3aa0ae45` | `shell: find offers regular, semantic or hybrid, with the semantic group apart (#19)` |
| `76fd5611` | `girsa-lane: a search verb offering regular, semantic or hybrid (#19)` |
| `8c9ce1bb` | `lane: the status contract — enabled vs available, persisted vs needs a reindex (#19)` |
| `c1879812` | `lane: pin that search and status answer while the embedding job runs; record #19` |
| `bcb87734` | `mcp: borrow the note in the regular group rather than moving out of a reference` (compile fix in the first commit) |
| `7e0f1376` | `mcp: merge the regular group's fields by hand rather than trusting Extend` (compile safety in the first commit) |

## 1 · MCP `search`: `pick` = regular / semantic / hybrid — DONE (`c9ef0dff`)

`girsa/crates/girsa-mcp/src/tools.rs`:

- `search` takes an optional `pick`: `"regular"` (default), `"semantic"`,
  `"hybrid"`. A word that is not one of the three is refused by name
  (`no such pick: … — pick one of regular, semantic, hybrid`), never defaulted.
  The catalogue describes the argument and its enum.
- The three run through `girsa_nearby::Searcher` over `server.bar()` and
  `server.lane()`, so the sigils are read once (`Chips::read`) for both halves
  and the scope chip narrows the semantic half to the same seforim.
- Reply shape:
  - `picked` is always present: `"regular"`, `"semantic"` or `"hybrid"`.
  - **Regular** (and the regular half of **hybrid**) is exactly what it was —
    all lexical fields (`hits`, `total`, `showing`, `not_shown`, `mode`,
    `searched_for`, `scope`, `note`, ladder offers, …) stay at the top level.
    `regular_group()` is the single builder of that shape.
  - **Semantic** (and the semantic half of hybrid) is a separate `semantic`
    object built by `semantic_group()` — the same builder the `adjacent` tool
    now uses, so the two surfaces cannot word the lane's answer two ways:
    `these_are` (the lane's label), `measured`, `lane` state, `model`,
    `coverage`, `refused`, `reads_as_a_question`, `ranked_from_a_shortlist`,
    `could_not_open`, `showing`, `adjacent` rows — plus `unavailable`
    (`{kind, said}`) when the lane could not look.
  - A **semantic-only** answer has **no `hits` and no `total` key at all** —
    the lexical engine did not run, and nothing can be read as *no lexical
    hits*.
  - A **hybrid** answer whose lane cannot look keeps its regular group at the
    top level and says why in `fell_back: {kind, said}` (the issue's
    `fallbackReason`), and its `semantic` object still carries the lane's own
    `refused` sentence and `coverage`. `fell_back` is never set for a
    semantic-only refusal (that is a refusal, not a fallback).
  - `did_not_search` now joins the lane clause to the literal one through
    `girsa_nearby::Unseen` whenever the lane was consulted (`lane_coverage`);
    a regular search still carries only the literal clause.
  - In a hybrid answer where the regular half is refused on its own (bad
    pattern, no lexicon) while the lane answers, the reply keeps the semantic
    group and carries `refused: "the regular half was refused: …"`, instead of
    dropping the lane. A regular-only refusal keeps the old tool-error shape.
- `girsa-mcp/src/lib.rs`: `Server::lane` doc updated (search reaches the lane
  only when asked, and then only in the separate `semantic` group).
- New test file `girsa/crates/girsa-mcp/tests/a_search_offers_regular_semantic_or_hybrid.rs`
  (unrun): catalogue enum; default is regular with no `semantic` key; explicit
  `regular` equals the default; semantic-only has no `hits`/`total`, carries
  the lane label/coverage/refusal and `unavailable.kind == "off"`, and no
  `fell_back`; hybrid's regular group equals the regular answer, its
  `semantic` group says off, `fell_back.kind == "off"`, `did_not_search`
  contains the lane clause; unknown pick is refused naming all three.
- Updated the existing `the_semantic_lane_is_its_own_tool_and_discloses_its_coverage`
  comment (the `mode` enum assertion is unchanged: `pick` is separate from
  `mode`).
- `docs/coverage.md`: `integration-girsa-mcp` 9 → 10 (new test file).

## 2 · Window backend `find`: optional `pick` — DONE (`3aa0ae45`)

`girsa/app/src-tauri/src/commands/search.rs`:

- `find(shared, query, page, pick: Option<String>)`. `pick` missing or
  `"regular"` runs the **unchanged** literal path (`bar.ask`) and touches
  nothing in the lane. `"semantic"` / `"hybrid"` go through
  `girsa_nearby::Searcher` with `Chips`, `Paging`, `Context`, `most =
  girsa_lane::MOST`; the state guard is dropped first and the guards are taken
  shelf-then-lane (the one lock order). `"semantic"` never calls the bar.
- `FoundPage` gains three additive fields:
  - `picked`: `"regular" | "semantic" | "hybrid"`;
  - `semantic: Option<LaneAnswer>` — **the same view type `lane_ask` returns**,
    built by one shared builder (`commands::lane::lane_answer`), present for
    semantic and hybrid including a refusal, `None` for regular;
  - `fell_back: Option<String>` — the `Unavailable::said()` sentence, only for
    a hybrid answer whose lane could not look.
- Semantic-only returns a `FoundPage` with no lexical hits (`hits: []`,
  `total: 0`, `header: ""`) plus `picked: "semantic"` and the semantic group;
  `refused` stays `None` (the reason is on the semantic group).
- Every existing field of a regular answer is byte-for-byte what it was. The
  `pick` argument is optional, so the current frontend (`invoke("find",
  {query, page})`) keeps working with the default regular search.
- `find_rung` builds a regular `FoundPage` (`picked: "regular"`, no semantic
  group); its refused helper call updated.
- `girsa/crates/girsa-app/src/view.rs`: `LaneRow` gained the status fields
  (see §4).
- New adapter test `a_search_can_be_regular_semantic_or_hybrid_and_never_one_list`
  (unrun, in `app/src-tauri/src/adapter_tests.rs`, over the fixture shelf with
  the lane off): default is regular with null `semantic`/`fell_back`; semantic
  has `picked: "semantic"`, empty hits/total, refusal containing "off",
  coverage string, null `fell_back`; hybrid has a regular page equal to the
  regular answer, a `semantic` object refusing, and `fell_back` saying "off";
  an unknown pick is refused. The existing `find` call was updated to pass
  `None`.

No TypeScript or visual control was touched (rule). The UI pass needs are in
§UI below.

## 3 · CLI `girsa-lane search` — DONE (`76fd5611`)

`girsa/crates/girsa-nearby/src/bin/girsa-lane.rs`:

- New verb `search <text>` with `--regular` (default), `--semantic`,
  `--hybrid`; two flags together are refused naming the three. It goes through
  `girsa_nearby::Searcher` (so it is the same join the window and MCP use), and
  prints the regular group and the semantic group under their own headings,
  never merged. A hybrid answer whose lane cannot look prints the regular
  results and `the semantic half did not run: <sentence>`.
- Semantic-only does not require the search index (it uses
  `Adjacency::ask_and_why` and the same `pick::Answer` shape), so a reader
  with no index can still use it. `open_bar` builds the same catalogue the
  shell does (`Catalogue::of(shelf.works())`, `shelf_key_of` arrangement,
  `tagged(&notes)`, personal passed for citation mode).
- `ask <text>` is unchanged (semantic only) and now shares one printer
  (`print_semantic`) with `search`.
- `state` prints the status contract (§4) under the existing state and
  coverage lines.
- No test file added; the binary only prints. `rustfmt` passes.

## 4 · Status contract: enabled vs available, persisted vs needs a reindex — DONE (`8c9ce1bb`)

`girsa/crates/girsa-nearby/src/adjacent.rs` (re-exported from the crate root):

```rust
pub struct Status {
    pub enabled: bool,                   // Settings::on — the reader's setting
    pub available: bool,                 // State::On — a model is loaded, can answer
    pub why_not: Option<String>,         // State::Adrift sentence when enabled but not available
    pub vectors_persisted: Option<bool>, // None when not available (nothing counted against a fingerprint)
    pub segments_wanted: usize,
    pub segments_embedded: usize,
    pub needs_full_reindex: Vec<String>, // seforim whose vectors were made by another model
}
```

`Adjacency::status()` builds it from the same `State` and counted `Coverage`
the answers already use; it decides and caches nothing. `vectors_persisted` is
`None` (not false) when the lane is off or adrift because the stores are keyed
on the model's fingerprint and there is no model to count them against. The
`needs_full_reindex` list is `Coverage::other_model` — those seforim are
skipped, nothing is added to them, and `Run::restart` is the full reindex.

Exposed on the surfaces that report the lane:

- **Shell**: `LaneRow` (`girsa-app::view`) gains `enabled`, `available`,
  `vectors_persisted`, `needs_full_reindex`; `lane_row` fills them from
  `Adjacency::status()`. Additive JSON fields; existing fields (`state`,
  `said`, `coverage`, `other_model`, `chosen`, …) are unchanged.
- **MCP**: new no-argument tool `lane_status` in the catalogue and the door —
  returns `enabled`, `available`, `why_not`, `lane` (off / on, but no model
  will run / on), `model`, `vectors_persisted`, `segments_wanted`,
  `segments_embedded`, `needs_full_reindex`, `coverage`.
- **CLI**: `girsa-lane state` prints `enabled`/`available`, `vectors
  persisted: yes/no (N of M segments)` or `not counted (no model to count
  against)`, and the `needs a full reindex` list.
- Tests (unrun): a `lane_status` case in the new MCP test file (off lane:
  enabled false, available false, `vectors_persisted` null, `needs_full_reindex`
  empty, coverage mentions the lane), and
  `the_status_separates_enabled_from_available_and_names_what_needs_a_reindex`
  in `girsa-nearby/tests/regular_semantic_and_hybrid_keep_their_groups.rs`
  (embedded lane: both true, persisted true, 7/7; off lane: both false and
  `vectors_persisted` None; adrift lane: enabled true, available false,
  `why_not` present, persisted None; same stores under another model's
  fingerprint: available true, persisted false, embedded 0, all three seforim
  in `needs_full_reindex`).

## 5 · Non-exclusive async indexing pinned — DONE (`c1879812`)

The implementation was already there (`lane_embed` clones the lane, shared
model, the state guard is dropped before the thread starts, the job only
takes the lane write lock for the final `refresh`). The old adapter test only
proved the job runs on its own thread and stops. New adapter test
`a_search_and_the_lane_status_answer_while_the_embedding_job_is_inside_the_model`
(unrun) starts a `SlowEmbedder` with a 2 s batch, waits until the model call is
in flight, then calls `lane_state` (expects enabled/available true) and a
regular `find` (expects hits) and asserts both finished in under 1 s, then
stops the job and waits for the claim to release.

`docs/record/the-semantic-lane.md` gained a section recording the
regular/semantic/hybrid choices and the status contract.

## Unsure to compile (nothing was compiled)

1. `girsa-mcp/src/tools.rs`: `search` builds a `serde_json::Map` and merges the
   regular group's object fields; `Searcher::new(server.bar(), server.lane(),
   server.names())` relies on the three borrows of `server` unifying. Checked
   against the earlier `pick.rs` test's use of `Searcher::new`, but not compiled.
2. `semantic_group` takes `&girsa_nearby::adjacent::Answer`; `Answer`'s fields
   are `pub`, and the `adjacent` tool now builds through it. Field borrows in
   `json!` are by reference; `note.as_ref()` in `regular_group` is the one
   place a borrowed `Option` had to be fixed by hand.
3. The new MCP test assumes `girsa_fixture::indexed()`'s personal layer has no
   lane setting, so the lane is `Off` and `did_not_search` contains "semantic
   lane" (from `Coverage::NOTHING_YET`). Same fixture the existing MCP tests
   use.
4. `girsa/app/src-tauri/src/commands/search.rs`: the semantic/hybrid branch
   takes `shelf_handle.read()` then `lane.read()` (same order as `lane_ask`),
   builds `Names::new(&shelf, timeline.as_ref(), language, cite)` and passes
   `&lane` to `Searcher::new`; deref coercions from `&Arc<RwLock<T>>` and
   `&RwLockReadGuard` are used the way existing code already does. The
   early-return/`match` move of `semantic` and `fell_back` into three
   exclusive arms is the one borrow-checker shape I would look at first.
5. `FoundPage` gained public-within-crate fields; the `Serialize` derive is
   unchanged. `LaneAnswer` is moved into it.
6. `girsa-lane` CLI: `open_bar` uses `girsa_app::find_index`,
   `girsa_search::facets::Catalogue::filed`, `girsa_note::note::Notes::open`
   and `Catalogue::tagged` exactly as the shell's `open_bar` and MCP's
   `Server::open` do; the binary's dependency list already has all of them.
   `girsa-lane` is one of `girsa-nearby`'s bins.
7. The new `girsa-nearby` status test constructs an `OtherModel` embedder with
   fingerprint `topics-stub-2` and the same dims as the stub, expecting
   `Vectors::open` to report `made_by_something_else` for the three stores the
   first stub wrote (read from `vectors.rs`: a header mismatch sets `made_by`
   and returns before reading records, so `embedded == 0`).
8. `girsa-nearby/tests/...` uses `Lane::open` on a directory that does not
   exist yet for the off case (settings/chosen readers handle a missing path —
   `Settings::open` returns default on a read error; `Chosen::open` likewise).
9. The new adapter tests assume `fixture_state(&personal, true)` opens a shelf
   and a lane (it calls `open_corpus`, which builds `Adjacency` from the fresh
   personal layer), and that `SlowEmbedder` (already in the file) is shared.
10. `docs/coverage.md`'s `integration-girsa-mcp` marker is now 10; hand-counted
    `ls girsa/crates/girsa-mcp/tests/*.rs | wc -l` = 10. No other integration
    count changed (no new integration files elsewhere).
11. Not run at all: `cargo check/test/clippy/fmt`, `npm test`, `tsc` — per the
    task sheet. The existing Tauri/MCP tests that construct `FoundPage` or
    call `find` directly were the only callsites updated (one call in
    `adapter_tests.rs`); `lib.rs`'s invoke handler lists the command by name
    and needs no change.

## Decisions for the owner

1. **MCP regular reply is additive, not restructured.** `picked` is new at the
   top level and `semantic`/`fell_back` appear only for the picks that have
   them; existing callers reading `hits`/`total`/`mode` keep working. If you
   would rather have the two groups nested (`regular`/`semantic`) for every
   pick, that is a breaking change to the MCP wire and was not done unasked.
2. **Semantic-only is a refusal, never a lexical fallback.** Picking semantic
   when the lane is off/adrift/empty/out-of-scope returns no lexical hits and
   says why in `semantic.refused` + `semantic.unavailable` (MCP) or
   `semantic.refused` (shell). `fell_back` is set only for hybrid. This
   matches the engine layer's earlier decision.
3. **A hybrid with a link-type scope filter.** The lane has no link column;
   `scoped_to` passes only the sefer part of the scope. The UI pass must either
   state that limitation on the semantic group while a link-type filter is
   active or disable semantic/hybrid for it (the previous report's decision
   note is still open).
4. **Paging.** The regular group honours `Paging`; the semantic group is the
   top `girsa_lane::MOST` and is the same on every regular page. The UI pass
   decides whether page 2 keeps the same semantic list or hides it.
5. **Empty query.** The shell returns `nothing_asked` with `picked` and no
   semantic group; the MCP `search` still requires a non-empty `query`. No new
   refusal kind was invented for a blank semantic ask.
6. **`vectors_persisted` is `Option<bool>`**, null when the lane is not
   available (off or adrift). This is deliberate: counts come from stores
   keyed on the model's fingerprint, and `false` while off would be a claim
   nobody counted. If the UI wants a plain boolean, map null to "unknown".
7. **`needs_full_reindex` is a list of slugs, not a bool**, because the
   condition is per sefer (a store made by another model opens empty and
   refuses appends until `Run::restart`). There is no bulk restart command in
   the shell yet; the report lists it as UI work.
8. **CLI `search --semantic` does not need the index**; it uses the lane answer
   directly. `--regular` and `--hybrid` do need the shelf's index
   (`find_index`), like any literal search.

## UI needed (for the one design pass; nothing here changes the window)

- **Search mode control**: a three-way control on the search bar for
  **regular / semantic / hybrid**, default **regular**. Send `pick` with the
  `find` command (`invoke("find", { query, page, pick })` — `pick` is optional
  and unknown values are refused). Update the TypeScript `Found` interface in
  `app/src/api.ts` with `picked`, `semantic` (same shape as `LaneAnswer`);
  `fell_back`.
- **Hybrid drawing**: two clearly separate groups on the results panel. The
  regular group is the existing hit list (unchanged fields); the semantic group
  is drawn from `semantic` exactly as the lane column draws `LaneAnswer`:
  its label (`adjacent — found by meaning rather than by these words`),
  `measured`, `coverage`, optional `asking` (question caveat), optional
  `shortlisted`, optional `unresolved`, and its `near` rows with nearness.
  Never merge rows, never sort one group into the other, and never label a
  semantic row as a hit. When `fell_back` is present, show that sentence above
  the regular results (the semantic half did not run, and this is why) — and
  do not present the regular group as a hybrid answer.
- **Semantic-only drawing**: show only the semantic group; do not draw an
  empty lexical results list or an empty "0 results" header (the backend sends
  `hits: []`, `total: 0`, `picked: "semantic"`, and the reason in
  `semantic.refused` when the lane could not look). An off lane / adrift lane /
  empty lane must read as a refusal with its reason and its coverage, never as
  an empty list.
- **Lane settings/status panel**: show the status contract from `LaneRow`:
  `enabled` and `available` separately (and `said`/why when enabled but
  adrift), `vectors_persisted` (null = "not counted while the lane is off"),
  `segments_embedded` of `segments_wanted`, and the `needs_full_reindex` list
  with an action to restart/reindex those seforim (a command to call
  `Run::restart` does not exist yet).
- **Link-type scope**: when a link-type facet is active, either state on the
  semantic group that the lane does not filter by link type, or disable the
  semantic/hybrid choices; the engine passes only the sefer part of the scope.
- **Paging**: decide whether the semantic group stays beside page 2+ of the
  regular results or is hidden there; the backend's semantic group is the same
  top-of-ranking on every page.
- **MCP consumers**: `search` now documents `pick`; `lane_status` is a new
  read-only tool with no arguments (catalogue count is now 27 read tools + 10
  writes when writable). No new UI is needed for MCP itself.
