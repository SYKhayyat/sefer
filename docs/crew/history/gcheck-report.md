# gcheck report — unbuilt Girsa batch (work/gcheck)

Checked the range `c708d3a8..HEAD` (the merges into work/gmerge plus the direct commits made afterwards) by reading the changed Rust, TypeScript and JS files against the real types and signatures in the tree. No `cargo`, `npm test`, `tsc` or build was run, per the writer-only rules. `node --check` passed on the changed `.mjs` tools and tests; the BDB converter was exercised directly on its fixture and its output matches both its JS and Rust tests.

## Fixes committed

1. `916d61bc` — `girsa/crates/girsa-app/src/sending.rs`
   Removed an unused `use girsa_corpus::segment::Ordinal;` in the new branch-work citation test. It was the only new warning/error in that file under the workspace’s `unwrap_used`/`expect_used` and `-D warnings` setup.

2. `cca5571e` — `girsa/app/src/api.ts`
   - Added the four new `LaneRow` fields to `LaneState` (`enabled`, `available`, `vectors_persisted`, `needs_full_reindex`). Without this the existing `wire.test.mjs` fence fails: every `Serialize` row in `view.rs` must have matching field names in `api.ts`.
   - Added the new `FoundPage` wire fields to `Found` (`picked`, `semantic`, `fell_back`) and the optional `pick` argument to `api.find`.

3. `1f3b02d7` — `girsa/README.md`, `girsa/docs/coverage.md`
   Recounted `shell-lines` after the direct commits that followed the earlier recount: **13,576** (was 13,021). This is the count `the_numbers_in_the_readme_are_measurements.rs` checks; the rest of the marked counts (`commands` 162, `window-modules` 51, `window-tests` 42, integration counts, etc.) already match.

## Tests

- All changed JS/TS tests were read against the source guards they assert; the source changes already satisfy them (`bookview`, `controls`, `pane`, `scanpage`, `scope`, `shelf`, `sources`, `toc`, `aramaicfrombdb`, `timelineview`). No new tests were needed for these fixes; the existing wire and marked-number tests cover fixes 2 and 3. Tests are **written/existing but unrun** (no cargo/npm/tsc allowed).

## UI still needed (no UI was added)

- **Search panel**: a picker for `regular` / `semantic` / `hybrid` and a separate rendering of the `semantic` group (`LaneAnswer`) beside the existing regular hits, with `fell_back` shown when present. The Rust/API/wire already carry the fields.
- **Timeline**: draw `CommentatorRow.biography` and `CommentatorRow.place` (with their source/edition states) — the row now carries them but `timelineview.ts` does not render them yet.
- **Lane panel**: surface `LaneState.enabled`, `available`, `vectors_persisted` and `needs_full_reindex` (the state sentence, persisted vectors and reindex list have no controls/display yet).
- **Gedolah**: the engine now exposes `gedolah::available`, `kept_profiles` and `choose` (and `Profiles::keeps`), but there is no screen to pick classes from the shelf list or to list/forget kept shelf profiles without a sefer open.
