# Girsa #19 — regular / semantic / hybrid search, engine layer

Worktree `~/.cache/ksav-crew/w-gsearch`, branch `merge-search`.
Commit: `b26784f4` — `search: a regular, semantic or hybrid search, with the two groups kept apart (#19)`.

Nothing was built, checked, clippy'd or tested (writer-only rules): `rustfmt --edition 2021 --check` on the edited/new Rust files passes; the tests are written alongside and **unrun**. No model was downloaded or loaded beyond the tiny topic stub in the test, no network was used, and `sefer-crates` / Girsa's Source Packet code (#64) were not touched. No `.comtai/` or other tool files were committed.

## Per item

### #19 engine layer: regular / semantic / hybrid search — **DONE (engine layer)**

Commit `b26784f4`.

- Added `girsa-nearby/src/pick.rs`:
  - `Pick { Regular, Semantic, Hybrid }`, default `Regular`, `ALL`, `as_str()` / `named()` using the lowercase words `regular` / `semantic` / `hybrid` (unknown words return `None`, never default).
  - `Request`: pick, text, chips, paging, resolver context, and `most` for the adjacent group.
  - `Searcher::new(&Bar, &Adjacency, Names)` and `Searcher::ask(&Request) -> Answer`.
  - Behaviour:
    - `Regular` runs only `Bar::ask_as_written`; no lane call, no semantic group, no lane coverage.
    - `Semantic` runs only `Adjacency::ask_and_why`; `regular` is `None` (semantic never returns lexical hits).
    - `Hybrid` runs both independently and keeps them in separate fields: `regular: Option<girsa_search::bar::Answer>` and `semantic: Option<adjacent::Answer>`. No shared row type, no conversion, no merged sort.
  - Text goes through `Chips::read` **once** in `Searcher::ask`; the cleaned text is given to both `Bar::ask_as_written` and the lane, so a sigil is not embedded.
  - Scope is translated from the search `Scope` to the lane's sefer list: include scopes pass their admitted works (or a non-matching sentinel when empty, so a contradictory scope is `NothingInScope` rather than whole-shelf); exclusion-only scopes pass the shelf minus exclusions.
  - `Answer` carries `picked`, `regular`, `semantic`, `lane_coverage: Option<Coverage>`, `unavailable: Option<Unavailable>`; methods `coverage() -> Option<&str>`, `fell_back() -> Option<&Unavailable>` (set for a hybrid answer the lane could not serve), and `unseen(Gap) -> Unseen` (adds the lane clause only when the lane was consulted).
- `adjacent.rs`: added `Unavailable { Off, Adrift(String), NothingChosen, NothingInScope, Failed(String) }` with one `said()` wording, and `Adjacency::ask_and_why` returning the existing `Answer` plus the typed refusal kind. `Adjacency::ask` now delegates to it and returns the same answer and the same English strings as before; no existing caller changed.
- Exported `Pick`, `Request`, `Searcher`, `Answer`, `Unavailable` from `girsa-nearby`.
- `girsa-nearby/Cargo.toml`: added `girsa-search` and `girsa-ref` dependencies (the arrow is still one-way: `girsa-search` does not depend on `girsa-nearby` or `girsa-lane`, so the ladder still cannot reach a vector).
- Updated `docs/architecture.md`, `docs/record/the-shape-of-it.md`, `docs/coverage.md` (the `integration-girsa-nearby` marker is now 2), and the stale “one dependent” sentence in `girsa-mcp/src/lib.rs`.

Not done (intentionally — no interface changes): the shell, MCP and CLI are not wired to `Pick`; no new control or wire field exists yet.

## Tests written (unrun)

`girsa/crates/girsa-nearby/tests/regular_semantic_and_hybrid_keep_their_groups.rs` (8 tests, in-memory index + temp shelf + topic-stub embedder):
- `regular_runs_the_literal_engine_and_does_not_consult_the_lane`
- `semantic_returns_no_lexical_hits_and_states_its_coverage` (no shared word with the target)
- `hybrid_shows_two_groups_and_a_meaning_only_row_is_not_in_the_lexical_one` (also checks hybrid's regular group equals regular-only)
- `a_hybrid_answer_with_the_lane_off_falls_back_and_says_why` (regular group + semantic refusal + `Unavailable::Off` + coverage + `Unseen` sentence)
- `a_semantic_search_that_cannot_run_refuses_and_does_not_show_regular_hits`
- `a_semantic_scope_that_names_no_sefer_in_the_lane_is_not_a_lexical_fallback` (`Unavailable::NothingInScope`)
- `a_hybrid_search_reads_the_sigil_once_for_both_halves`
- `a_scope_excluding_one_sefer_is_honoured_by_the_semantic_half`

Unit tests in `girsa-nearby/src/pick.rs`: default/round-trip and `Unavailable::said()` wording.

## Unsure to compile (nothing was compiled)

- Adding `girsa-search` and `girsa-ref` to `girsa-nearby` should resolve cleanly (both are existing workspace deps, no cycle), but no `cargo check` confirms it.
- The new integration test builds an in-memory `SearchIndex` with `writer.add(&segment, &[])` / `commit` / `reload` and `Bar::new(..., Catalogue::of(&works), ...)`; these mirror existing `girsa-search` tests, but the test itself has not been compiled. It also relies on `Shelf::open` seeing the manually written `works/index.jsonl`.
- `Searcher<'a>` holds `Names<'a>` by value (it is `Copy` in `girsa-app`); if borrow/const issues appear, changing `new` from `const fn` or storing `&Names` is a mechanical fix.
- `Answer::unseen(Gap)` and the `girsa_search::bar::Answer` pattern match in the test use the public fields/enum variants as read from source; no compile run checked them.

## Decisions for the owner

1. **Semantic-only does not fall back to lexical hits.** Picking `Semantic` when the lane is off/adrift/empty/out-of-scope returns no `regular` group; the semantic group's `refused` sentence and `Answer::unavailable`/coverage state the reason. `fell_back()` is only `Some` for `Hybrid` with regular results served. If you want semantic-only to show lexical results as an explicit fallback too, that is a small change (set `regular` and mark `fell_back`), but it risks lexical results reading as semantic.
2. **MCP and CLI are not wired.** `search` and the separate `adjacent` tool still behave as before; `Pick` is ready for `search` to take a `pick` argument if you want programs to choose too. This is left for the design pass to avoid changing the wire contract unasked.
3. **Link-type scope is invisible to the semantic lane.** The lane has only segment vectors and a sefer list; the engine passes the sefer part of the scope and ignores link-type filters for the semantic group. A hybrid search with a link-type facet can therefore show semantic rows outside that filter. The UI pass should either state that limitation or disable semantic/hybrid while a link-type filter is active.
4. **Paging.** The regular group honors `Paging`; the semantic group has no pages and returns the top `Request::most` (0 means `girsa_lane::MOST`), independent of the regular page. The UI needs to decide whether page 2 of regular results keeps the same semantic list or hides it.
5. **Empty query.** Regular refuses an empty query (existing `Bar` behavior). `Adjacency::ask` returns an empty-near answer with no refusal for blank text (existing behavior); no `Unavailable::NothingAsked` was invented. Shell/MCP already short-circuit empty queries; a future surface should too, or ask for a new refusal kind.
6. **`Pick` serde/wire format.** `Pick` exposes `as_str()`/`named()` (lowercase) but no serde derive was added to `girsa-nearby`; the shell can serialize the key itself in the design pass.

## UI changes needed (not made; for one design pass)

- Add a visible **search source selector** with `regular` / `semantic` / `hybrid`, default `regular`, next to the existing mode chip; regular keeps today’s behaviour exactly.
- **Hybrid**: one query, two clearly separated, independently labelled result groups. Regular group draws existing `Hit` rows and facets/page controls. Semantic group draws `Near` rows under `ADJACENT` with nearness, and carries `MEASURED`, `coverage`, `A_QUESTION` when it reads as a question, `SHORTLISTED`, and the unresolved-drop sentence. Never sort, merge or renumber the two groups together; never render a `Near` as a `Hit`.
- **Semantic**: draw only the semantic group with the same labels; if `semantic.refused` is set, show the refusal and coverage and no regular hits. The selector should make clear that an unavailable lane is a refusal, not an empty corpus.
- **Hybrid fallback**: when `fell_back()` is `Some`, show the regular group plus a visible fallback notice naming the typed reason (`Unavailable::said()`) and the lane coverage; do not draw the semantic group as though anything was searched.
- **Header coverage**: use `Answer::unseen(gap)` (or the semantic group’s `coverage`) so the lane clause appears only when the lane was actually consulted; a regular search keeps the existing literal-gap header without a lane clause.
- **Scope controls**: either disable/annotate semantic and hybrid while a link-type facet is active (see decision 3) and show how the sefer scope applies to both groups.
