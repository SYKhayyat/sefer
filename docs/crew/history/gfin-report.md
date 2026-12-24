# gfin report — cluster C, window-free parts

Worktree: `~/.cache/ksav-crew/w-gfin` (branch `merge-finish`).
Rules followed: no `cargo build/check/clippy/test`, no `npm`, no push/gh/web/subagents; `cargo fmt` run; tests written but **not run**; no `.comtai/` files touched or committed.

## Per item

### #47 — a link the reader drew can be rejected, not only undrawn — DONE (already covered, no new commit)
Verified still present in this tree, so I did not duplicate or change it:
- `girsa/crates/girsa-link/src/repair.rs`: `Repairs::drawn()` now replays every record on the pair through `apply_records`, so a `Judged { verdict: Rejected }` on a drawn edge comes back `rejected: true` (the removed skip was in `95681f30`).
- `girsa/crates/girsa-app/src/parallels.rs`: `compare` returns `Refused::Rejected` for a rejected parallel (including a rejected drawn one), and `at` omits rejected claims.
- Test already in tree: `a_drawn_parallel_the_reader_rejects_says_rejected_and_undraw_leaves_the_rejection` in `girsa/crates/girsa-app/tests/shared_words_are_not_a_parallel.rs` (added in `bbc4d3f7`; implementation in `95681f30`). Recent `71ee5332` adds the span-anchor parallel test.
- No new commit; existing commits: `95681f30`, `bbc4d3f7`.

### #52 — an author with no register entry can still be asked about; biography file not re-read every call — DONE (already covered, no new commit)
Verified still present in this tree:
- `girsa/crates/girsa-mcp/src/tools.rs`: the `biography` tool asks `girsa_corpus::biography::answer(server.root(), &name)` directly, bypassing `commentator`'s register refusal, and reports `registered`.
- `girsa/crates/girsa-corpus/src/biography.rs`: `answer` goes through `read_cached`, a process-wide `Mutex<BTreeMap<PathBuf, Cached>>` keyed by file path and invalidated by metadata stamp (modified time, length, Unix inode). `Biographies::open` is only called on miss/replaced file.
- Tests already in tree: `a_biography_is_told_with_its_source.rs` asserts the base-text author is refused by `commentator` and answered by `biography`; `a_replaced_file_is_read_again_on_the_next_question` in `a_biography_says_where_it_came_from.rs` covers cache reuse and replacement/removal.
- No new commit; existing commit: `bbc4d3f7`.

### #45 — tests for both sides of a fork — DONE (already covered, no new commit)
Verified still present in this tree:
- `girsa/crates/girsa-app/tests/a_quoted_source_in_the_words_is_a_live_reference.rs::a_fork_side_or_witness_that_moved_or_was_deleted_is_named_where_it_is` was added in `be77eae2`. It builds two sides (Taz/Shach) with a witness, then deletes one side's line (asserts `gone`, empty address), pushes the other side down (asserts new id + printed address), and deletes the witness's line (asserts `gone`). Both sides go through `girsa_app::chaining::forked` → `side` → `Names::of_stored`, the hop's own function.
- Recent `f17de181` / `9a3905f5` cover the other #45 leftovers (reverse `cited_by` index, ambiguous mekor settled by the line's links).
- No new commit; existing commits: `be77eae2`, `f17de181`, `9a3905f5`.

### #21 / F19 — a stopped link import must not leave old caches or half-rewritten shards (every write atomic) — DONE (new commit `a3771160`)
This was still real: `95681f30` had only moved `invalidate_derived` before the first write; `Shards::flush` still opened each `edges.jsonl` with truncate and appended in place, so a run stopped after a spill left short/mixed shards. Fixed in `a3771160`:
- `girsa/crates/girsa-link/src/shards.rs`: `Shards` now stages every touched shard in its beside-the-tree `.part` file (`girsa_corpus::beside::temp_path`) and publishes by `fs::rename` over the real shard. New `spill` (append to `.part`, leaves real shard untouched) and `publish`; `flush` = spill + publish so existing single-flush callers/tests still see the file. A later flush in the same run seeds the `.part` from the published shard, preserving the first-flush-replaces / later-flushes-append contract. `Drop` removes unpublished `.part` files on graceful exit.
- `store::Writer::spill` and `inbound::Writer::spill` added; `girsa-link-import` and `girsa-link-orient` now call `spill` in their mid-run batches and `flush` once at the end. `girsa-link-types` uses `inbound.spill` mid-run and `inbound.flush` at end.
- `inbound::Writer::flush` writes `inbound.built` only after publishing, and writes the marker with `girsa_corpus::beside::write`; `sort_and_index_at` writes `inbound.jsonl` and `inbound.landing` via `beside::write`; `touching::write` writes `touching.bits` via `beside::write`; `girsa-link-import::write_unsettled` uses `beside::write`.
- `invalidate_derived` removes stale `.part` files left by a killed run.
- Tests added (unrun): `a_spill_writes_beside_the_shard_and_leaves_the_old_one_standing`, `a_run_that_stops_after_a_spill_leaves_the_old_shard_whole` (`shards.rs`), `a_run_stopped_after_a_spill_leaves_the_old_shard_whole` (`store.rs`), `a_spilled_cache_is_neither_published_nor_marked_built` (`inbound.rs`), plus a spilled-and-stopped integration test in `a_stopped_link_import_never_leaves_a_built_marker.rs` and assertions added to the existing FIFO-stop test. `FINDINGS.md` F19 table and section updated.
- Commit: `a3771160`.

## What is unsure to compile (nothing was run)
- All `.rs` changes: `cargo fmt --all` succeeded; no compiler or test run per rules. Highest-risk spots: `Shards::spill`/`publish` types/borrows, the new integration-test `Edge` construction and `SegmentId` `.parse()`, and the new `inbound.rs` test calling private `inbound_path` from the child test module. Everything else is a renamed/added method call on code whose signatures I read.
- Existing callers of `Writer::flush` (all tests/fixtures outside the three binaries) were deliberately left on `flush`; they compile unchanged and still publish. Mid-run production callers were switched to `spill`.

## Decisions for the owner
- **Residual stop window inside publish**: each shard write is atomic (old or complete new, never a prefix), and a stop before the final flush leaves the old graph whole. The final publish is a sequence of per-file renames, so a SIGKILL strictly inside that loop could still leave some shards new and some old. Closing that last window completely would need a whole-tree staging directory + swap (like `girsa-link-orient`) or a tree-level "published/whole" marker; I did not do that because `links/` also holds derived caches, `unsettled.jsonl`, companions and masks, and the plan/FINDINGS describe beside-and-rename per shard. Flag if you want the tree-swap/marker follow-up.
- **Legacy repeated `flush` cost**: binaries now use `spill` mid-run so a run writes each byte once. A caller that still calls `flush` repeatedly (only tests after this change) copies the published shard back into `.part` before appending; fine for small tests, would be quadratic for a huge caller — none remains in `src/bin`.
- **#47 UI/backend note**: the links panel already offers Reject on `mine` rows, and backend rejection of drawn links is tested. But its "Undo the rejection" calls `link_repair("undo")` → `Repairs::undo_named`, which removes every record under the pair's key *including* the `Drawn` record, so undoing a rejection on a drawn link would also undraw it. Fixing that needs a new action (`unjudge`/remove only `Judged`) and a UI call-site change; left as a decision for the UI pass.
- **#52 UI gap**: MCP `biography` and the cached corpus reader exist, but no window surface shows the text with its source/version (people panel currently only lists commentators/eras; no `biography` command/TS call). Described below for the design pass.

## UI needed (no UI changed; collected for one design pass)
- **#47**: once the window/item-4 ruling lands, a control on a line to ask for a comparison and open the two columns via the existing `Compared::seat`; a distinct "undo the rejection only" action for a rejected drawn link (see above).
- **#52**: in the people/commentator panel, show a person's biography `text` with its `source` and `version` beside it, and render the non-told states explicitly (`silent`, `unread` with why, `no_file`); allow asking about an author with no register entry (base-text author) via the same cached biography path.
- **#45** (leftovers, not new): draw a quoted mekor as a live reference in the line text (awaits window ruling/item 4).
