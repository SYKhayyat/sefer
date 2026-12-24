# Gmerge report — the batch branch `work/gmerge`

Worktree `~/.cache/ksav-crew/w-gmerge`, branch `work/gmerge`, base
`c708d3a8`. Writer-only: **no `cargo`, `npm test`, `tsc` or build was run at
all** (not `cargo fmt`, not `cargo check`, not a test). `rustfmt`, `node --check`
and the node tree-checkers were the only gates. Nothing was pushed.

## Merges (in the order the task gave, each `--no-ff`, all clean)

| Order | Branch | Merge commit | Conflicts |
| --- | --- | --- | --- |
| 1 | `work/gdeskm` (#44) | `c15a0ea7` | none |
| 2 | `work/gupd` (#21) | `1563cdaf` | none (`PLAN.md` auto-merged) |
| 3 | `work/gsem` (#19) | `f769c826` | none (`view.rs` auto-merged) |
| 4 | `work/gbio` (#46, #52) | `f2613271` | none (`PLAN.md`, `view.rs`, `PLAN-2026-12-17.md`, `coverage.md` auto-merged) |
| 5 | `work/gpara` (#47) | `2be59bbc` | none (`PLAN.md`, `PLAN-2026-12-17.md`, `docs/tools.md` auto-merged) |

No conflict needed a hand resolution; every overlap was in disjoint regions
of `PLAN.md`, `docs/PLAN-2026-12-17.md`, `docs/tools.md`, `docs/coverage.md`
and `girsa/crates/girsa-app/src/view.rs`. There are no conflict markers left.

Fix commit made on top of the five merges:

| Commit | What |
| --- | --- |
| `755f63d0` | *docs: recount the shell's lines after the batch merge* — `tools/readme-numbers.sh`; only `shell-lines` moved, 12,711 → **13,021**, in `README.md` and `docs/coverage.md`. `work/gsem` grew `app/src-tauri/src` (adapter_tests.rs, search.rs, lane.rs), so `the_numbers_in_the_readme_are_measurements` would have been red on the first batch test run. |

## What was read and checked after each merge (nothing built)

- **`rustfmt --edition 2021 --check`** on all 22 changed `.rs` files in the
  whole range — parses clean and formatting clean. This is the only parse
  gate; it cannot see type errors.
- **`node --check tools/build-a-shelf.mjs`**, **`node --check
  app/test/timelineview.test.mjs`**, **`node --experimental-strip-types --check
  app/src/api.ts`** and `app/src/timelineview.ts` — all parse.
- **`node tools/check-coverage.mjs`** — green (manifest `find` strings match
  after the merges, including `work/gbio`'s two new invariants).
- **`node tools/commands.mjs`** — green (162 declared / registered / called,
  0 untested).
- **`node tools/shape.mjs`** — green.
- **Ported by hand (Python re-implementation of the Rust gates, because the
  Rust ones cannot run here):**
  - `the_numbers_in_the_readme_are_measurements` — every marked number in the
    four pages matches the tree (35 markers), nothing unclaimed. This is what
    found the stale `shell-lines` fixed above.
  - `the_plan_says_each_thing_once` — no issue has both an entry and an open
    line; all 14 unfinished issues/findings are in `docs/PLAN-2026-12-17.md`.
  - `the_shelf_build_order_is_written_once` — the six steps, their order and
    the docs' `sh` blocks still agree.
  - `the_documentation_names_things_that_exist` link/anchor halves — 44 docs,
    every relative link exists, every `#anchor` names a heading; documented
    invocations of `girsa-link-parallels` still satisfy its (shortened) usage
    line.
  - `no_message_carries_the_indentation_of_the_line_it_was_written_on` — no
    new literal carries a stray run of spaces.

Type-level checks done by reading (the reports' own risk lists):

- `work/gdeskm`: `Profiles::keeps`/`kept_profiles`/`available`/`choose` use
  only existing types (`Class`, `Kept`, `Code::{NoSuch, NothingToKeep,
  ReadOnly}`, `refuse`, `Workspace::seat`, `tab.layout.panes()`,
  `PaneId: Copy`); borrow shape of `choose` (immutable `tab` borrow ends before
  `workspace.seat`) is sound; `GedolahView::of` uses `profiles.keeps(key)`.
- `work/gupd`: JS only + one Rust test file. `declareUnpacked`'s new default
  argument, all `unpackBeside`/`libraryContent`/`deltaOf`/`verifyUnpacked`
  callers and exports checked; `isMain` guard keeps the `-e` import in the new
  test from running `main()`.
- `work/gsem`: `FoundPage` has 18 fields and all five construction sites carry
  all 18 (checked by hand after the merge, including `find_rung`, `refused`,
  `nothing_asked`, `semantic_only`); the only Rust callers of `find` are the
  four adapter-test calls, all updated with the new `pick` argument;
  `Searcher::new(&bar, &lane, names)` types line up (`&Arc<Bar>` → `&Bar`,
  `RwLockReadGuard<Adjacency>` → `&Adjacency`, `Names<'_>`), `Pick` is `Copy`,
  `Answer` partial move (`asked.regular` after `fell_back`/`semantic` borrows)
  is NLL-legal, `Refused::said` is a `String` so `why.said.clone()` is right,
  `Mode` is `Copy` so `regular_group(server, mode, …)` after `chips { mode }`
  compiles; `LaneRow`'s only constructor in `lane_row` supplies the four new
  fields; the MCP `lane_status` name is not duplicated in `tools.rs`.
- `work/gbio`: `CommentatorRow`/`CommentatorsView` dropped `Eq` (they now hold
  `f64`-bearing `places::Answer`) — the only constructor sites are
  `CommentatorsView::of` and the unit-test closure, both updated; `places`
  cache: `Places`/`Refused` are `Clone`, `SystemTime: Eq`, `read_cached`
  returns `Result<Option<Places>, Refused>` matching `Places::open`; the
  scratch-shelf test's `Work` literal matches the current `Work` fields; TS
  union types parse.
- `work/gpara`: `recall` uses `HashSet`/`SegmentId: Display + FromStr` with
  `Err: Display`; `Finding` test literal uses the file's existing `id()`;
  `girsa-link` already depends on `girsa-corpus`; the end-to-end test's helpers
  (`scratch`, `catalogue`, `import`, `seif`, `id_saying`, `standing`),
  `parallels::at/compare`, `Compared::{pair, seat}`, `Tab::panes` field,
  `Repairs::{judge, undo}`, `Refused::Rejected` and `Method::MachineFound` all
  exist with the signatures used.
- Cross-branch: no duplicate definitions in the three-way-merged `view.rs`;
  the merged `PLAN.md` and `docs/PLAN-2026-12-17.md` contain no duplicated
  added lines; `coverage-manifest.json` indices checked by the checker.

Still uncertain (cannot be closed without the compiler): the reports' own
"compile confidence" lists stay as written — most likely compile points are
`work/gsem`'s `search.rs`/`tools.rs` borrow shapes and the new `girsa-nearby`
status test, and `work/gbio`'s scratch-shelf `Work` JSON. The unrun tests
written across the five branches are the batch build's first run.

## Pre-existing, not from these branches (left alone)

`docs/coverage.md` line 222 says "**0 of the 161** commands" in prose (not a
marked number) while the tree has 162 commands (`tools/commands.mjs` counts
162; README's marked number is 162). The same 161/162 gap is at the base
commit `c708d3a8`; nothing in these five branches changed it.

## UI needed — every item from the five reports, collected for the one design pass

Nothing in this batch adds a button, screen, DOM, layout or event. TypeScript
was touched only as types (`api.ts` biography/place unions by `work/gbio`).

### From `work/gdeskm` (#44, the Gedolah desk)
1. **Profile list / forget surface** — show `gedolah::kept_profiles(shelf,
   kept)`: one row per shelf with its `title` and `classes`, with a forget
   action calling the existing `forget_mefarshim` command. Fixes the present
   limitation that a kept shelf can only be forgotten from a strip on a tab
   with its sefer open.
2. **Commentary-class chooser** — use `gedolah::available(shelf, base_slug)`
   for the current sefer's list of commentator classes (name, English name,
   works count, whether open/kept), allowing whole-class selection beside the
   existing individual pane opening. Saving the selection needs a new Tauri
   command wrapping `gedolah::choose`, plus its typed `services.gen.ts`/`api.ts`
   entry. `choose` keeps absent classes and opens missing columns without
   shutting any; refusals are the existing codes `nothing-to-keep`, `no-such`,
   `read-only` — `app/src/trouble.ts` needs no new entry.
3. **Source Packet companion display** — once the `girsa-source` field is ruled
   and added (#64 stop-and-ask), open the companions named by an incoming
   citation; no new screen beyond that.
4. No new Hebrew strings were added for refusals.

### From `work/gupd` (#21, hash-verified library updates)
1. **Refresh library button** (never a background check, §14) running the
   `--refresh-otzaria` path: show current edition/provenance and content hash;
   on press ask once, then say either "already the newest (sha256 …)" or show
   the new release tag + provenance sha256/size and the expected download
   (~1.3 GB) for confirmation; progress; on completion show the delta counts.
2. **Offline update from a USB folder** — an "Update from folder…" picker for
   the app installer (same checks as `girsa-update`, including "this build has
   no release signing key compiled in") and the library bundle
   (`--otzaria-bundle`), showing the folder's provenance sha256/size and tag
   before anything is copied; nothing fetched.
3. **Shelf-between-two-libraries notice** — when `.shelf-build/*.started` or
   markers name another library, show the per-step "done for X / began and did
   not finish" account the tool already prints, plus the delta after a finished
   update.
4. **Content-hash refusal** — when the tree on disk does not match the recorded
   content hash, show expected vs on-disk hash and two actions: "Unpack from
   the archive again" (delete `.done`, re-unpack) and "Use this folder as it
   is" (`--otzaria <path>`).
5. **Library info** — edition, provenance URL, release tag and content hash in
   the library/about panel, beside the per-work source/edition already
   recorded.

### From `work/gsem` (#19, regular / semantic / hybrid search)
1. **Search mode control** — a three-way control on the search bar for
   **regular / semantic / hybrid**, default **regular**; send `pick` with the
   `find` command (`invoke("find", { query, page, pick })`; `pick` is optional
   and unknown values are refused). Update the TypeScript `Found` interface in
   `app/src/api.ts` with `picked`, `semantic` (same shape as `LaneAnswer`) and
   `fell_back`.
2. **Hybrid drawing** — two clearly separate groups on the results panel: the
   regular group is the existing hit list (unchanged fields); the semantic
   group is drawn from `semantic` exactly as the lane column draws
   `LaneAnswer` (its label `adjacent — found by meaning rather than by these
   words`, `measured`, `coverage`, optional `asking`, optional `shortlisted`,
   optional `unresolved`, and its `near` rows with nearness). Never merge rows,
   never sort one group into the other, never label a semantic row as a hit.
   When `fell_back` is present show that sentence above the regular results and
   do not present the regular group as a hybrid answer.
3. **Semantic-only drawing** — show only the semantic group; do not draw an
   empty lexical results list or an empty "0 results" header (backend sends
   `hits: []`, `total: 0`, `picked: "semantic"`, reason in `semantic.refused`
   when the lane could not look). An off / adrift / empty lane must read as a
   refusal with its reason and coverage, never as an empty list.
4. **Lane settings/status panel** — show the status contract from `LaneRow`:
   `enabled` and `available` separately (and `said`/why when enabled but
   adrift), `vectors_persisted` (null = "not counted while the lane is off"),
   `segments_embedded` of `segments_wanted`, and the `needs_full_reindex` list
   with an action to restart/reindex those seforim — **no command calls
   `Run::restart` yet**, so that command is needed too.
5. **Link-type scope** — when a link-type facet is active, either state on the
   semantic group that the lane does not filter by link type, or disable the
   semantic/hybrid choices (the engine passes only the sefer part of the scope).
6. **Paging** — decide whether the semantic group stays beside page 2+ of the
   regular results or is hidden there; the backend's semantic group is the same
   top-of-ranking on every page.
7. **MCP consumers** — no new UI for MCP itself: `search` documents `pick`, and
   `lane_status` is a new read-only no-argument tool.

### From `work/gbio` (#46 register/map, #52 biography)
1. **A person's biography on the timeline** — draw `row.biography` when a row is
   opened/expanded (or in a profile column): `told` — the text with `source` and
   `version` visible beside it (not in a tooltip only); `silent` — "nothing is
   written of this person" with the file's edition and the count of people it
   covers, not an empty box; `unread` — the refusal reason; `no_file` — the
   ordinary state today, a plain sentence, not an error.
2. **A name lookup for an author not in the register** (e.g. a base sefer's
   author) — the window has no command for it; needs one thin Tauri/service
   command wrapping `girsa_corpus::biography::answer(root, name)` (and
   `registered` from the register) plus a small lookup surface showing the same
   four states and the `source`/`version` of a `told`.
3. **The map surface (#46)** — draw the people whose `row.place` is `told`,
   with optional coordinates: a person with `told` and no coordinates belongs in
   the list/table of places but cannot be plotted; a shelf with no `places.json`
   keeps the timeline and says the map has nothing to place rather than drawing
   an empty map. Show a `told` place's `source` and `version` with the map or
   its list.
4. No new buttons: the timeline panel already opens from the toolbar /
   `Ctrl+Shift+O`; items 1–3 are the drawing work.

### From `work/gpara` (#47 parallels and compare desk)
1. **Parallels lane on the reading desk** — a selectable lane listing the
   current line's `parallel-to` links (engine: `girsa_app::parallels::at`).
   Each row shows a visible provenance badge — shipped / by-hand /
   **machine-found** (e.g. "נמצא אוטומטית") — and never renders a machine-found
   row as curated fact until `confirmed`. Rows keep the engine's confidence
   order (machine-found 0.4 sits below seeds and by-hand).
2. **Jump to parallel from the unit** — a row/action that moves the pane to the
   parallel's place (or opens the comparison desk on the pair). "Jump to
   parallel" is not a separate engine function yet beyond `seat`.
3. **Compare desk** — a two-column tab from `Compared::seat` (vertical split,
   neither column follows the other), each side at its own ref with its words;
   show the refusal text (`Refused`) when the two places are unjoined, joined by
   a non-parallel link, rejected, gone, or now one place; show `moved` when a
   ref was re-resolved under re-segmentation. Make the comparison position a
   sendable pair of refs (a Tauri command wrapping `parallels::compare`; MCP
   already has `parallels`/`compare`), so reopening from a pair works.
4. **Reader corrections on a machine-found row** — confirm, reject, retype,
   reanchor span, pin span all already go through `Repairs` keyed by the edge
   name; the UI needs the buttons/feedback, hides a rejected row from the lane
   (keeps it in the line's links list to undo), shows "rejected in your own
   layer" from the comparison, and hints that confirming makes it curated fact.
5. **Source Packet** — a comparison or parallel as a pair/tuple of refs in the
   packet is blocked on the cross-repository contract (#64); do not build until
   ruled.

### Cross-report notes for the design pass
- Three reports (`work/gdeskm` #44, `work/gpara` #47, and the compare desk)
  name the Source Packet field change as **#64 stop-and-ask**: it is a
  `girsa-source` / `sefer-crates` semver-bearing contract, deliberately not
  touched here.
- `work/gsem` decisions left to the owner: MCP regular reply is additive (not
  nested), semantic-only is a refusal never a lexical fallback, `fell_back`
  only for hybrid, `vectors_persisted` is `Option<bool>` (null when not
  available), `needs_full_reindex` is a list of slugs not a bool.
- `work/gbio` owner decisions still open: which open biography/places datasets
  and licence terms (none shipped; every shelf answers `no_file` today), and
  whether a window profile must carry attribution text as well as `source`.

## Gates skipped, and why

Every `cargo build/check/clippy/test`, `npm test`, `tsc` and `node
tools/verify.mjs` — the writer-only rule (no build at all; the batch build
compiles everything afterwards). What ran instead is listed above; the unrun
tests written by the five branches and all type checking are the batch build's
first job.
