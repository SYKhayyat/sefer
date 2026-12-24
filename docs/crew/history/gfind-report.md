# gfind report — Girsa #67, the engine side of E3, D2, D4, F5/G5, F4, F1

Worktree `~/.cache/ksav-crew/w-gfind`, branch `merge-gfind` (from
`merge` / `f5073e17`). No `cargo build/check/clippy/test`, no `npm`, no `tsc`,
no push/gh/web/subagents; `cargo fmt --all` ran after every edit and parsed every
touched file. Tests are written and **unrun**. No UI code (`girsa/app/src/*.ts`)
was changed. No new store: `personal/pinned.json` and `personal/collections.jsonl`
already existed. No corpus was read or downloaded.

## Audit first — most of these were already in the tree

Every one of the seven items was already implemented end to end in this tree
(girsa/main carries them; PLAN.md marks them done), so nothing was rebuilt. I
audited each against the issue text, found the engine-side pieces that were
still only in the Tauri adapter or the window (or counting the wrong thing), and
completed those. Six commits, one per item (F5 and G5 share one, as the task
groups them).

## E3 — group links by corpus class from the work's taxonomy — DONE (completed)

**Already there:** `girsa_corpus::taxonomy::class_of` / `CLASSES` (15 classes,
deliberate order, derived from `Work::categories`/`commentary_on`, never from
an edge) with unit tests; `LinkRow.class` in `crates/girsa-app/src/view.rs`;
`app/src/linksview.ts` (`LINK_CLASSES`, `classSaid`, `byClass`) and its tests in
`app/test/links.test.mjs`.

**Changed — `f4970d80`:** the class now travels on the engine's own link value,
not on the adapter's DTO mapping. `girsa_app::links::Link` gained `class`,
derived once in `links::link` from the far work's taxonomy (unknown far end →
`other`); the Tauri `links` command passes `l.class` instead of re-asking the
shelf per row; the MCP `links` rows carry `class` too, so the panel and a
program read one answer. Tests added (unrun): `a_link_carries_the_class_of_the_book_at_the_other_end`
in `links.rs`, and the class assertion in
`crates/girsa-mcp/tests/a_program_gets_the_same_engine.rs`.

**UI needed:** none — the panel already groups by class.

## D2 — classes, then sefarim, then words, with counts — DONE (completed)

**Already there:** the window's `byClass`/`grouped` render class headers with a
link count and sefer groups with counts inside each class
(`app/src/linksview.ts`, tests in `app/test/links.test.mjs`); the third level
(words) is `girsa_app::link_words::across` via the batched `linkWords` command.
The grouping and the class order, however, lived only in the window, so no
engine surface could answer the drilldown.

**Changed — `16084d12`:** `girsa_app::links::by_class` returns the drilldown
from the link rows — classes in `taxonomy::CLASSES` order (`other` last, empty
classes omitted), each with its link count and the sefarim inside it with
theirs in first-appearance order. The MCP `links` answer now carries `classes`,
counted over every row of the answer (before `limit`), and its tool description
names the classes. Tests added (unrun): `links_group_by_class_then_sefer_with_counts`
in `links.rs`; the `classes`-sums-to-total assertion in the MCP engine test.

**UI needed:** none — the panel already draws classes → sefarim → words with
counts. Optional tidy for the UI pass: drop the duplicated `LINK_CLASSES` order
and read the engine's `classes` instead.

## D4 — pin a commentary — DONE (already there; one engine surface caught up)

**Already there:** `girsa_app::pinned` (`Pinned` in `personal/pinned.json`,
`pinned_first`, `set_pin`, damaged-file-aside with `Code::Unreadable`), the
`pin_mefaresh` command, the pin applied by the `links` command after the lens
(order, never inclusion), `State::pinned` loaded at open, unit tests in
`pinned.rs` and the adapter test
`a_pinned_mefaresh_is_kept_in_the_personal_layer_and_comes_first`, and the star
in `linksview.ts` / `api.ts`.

**Changed — `02c4026a`:** the MCP `links` tool ignored the reader's pin and
listed rows in its own order, so the two surfaces disagreed. It now loads the
same file, moves the pinned sefer's rows first, and reports `pinned` and
`pinned_read` (a damaged file is reported, not folded away). Test added
(unrun): `the_commentary_pinned_first_for_a_sefer_comes_first_for_a_program_too`.

**UI needed:** none — the star already exists in the panel.

## F5 and G5 — save a result set as a folder — DONE (two real gaps fixed)

**Already there:** `Arranged.works` (distinct seforim, deduped), the Save button
in `app/src/search.ts` (`saveResults`: name defaults to the query, one
`folder_edit` call per sefer), `folder_edit` / `folder_forget` / `folders`
commands and the folder model in `girsa-note` (`Collection`, `Collections`);
G5's second verb (search this folder) already exists as F4.

**Gaps found and fixed — `9e137d87`:**
- `Arranged.works` named only the seforim with a hit on the **current page**
  (20 hits), so *save these results as a folder* saved a page's worth and not
  the result set. `Arranged::over(hits, totals)` now takes the answer's
  per-sefer totals (the engine's facets count every hit in the result set by
  sefer); `commands/search.rs` passes them, so `works` is every sefer the
  result set holds, once each. `Arranged::of` stays page-only for answers with
  no totals (a widened rung's answer drops the facets).
- Saving one work at a time passed the sefer's title as `folder_edit`'s folder
  title, so a folder created from results was titled with the **first sefer's
  name** instead of the query, and it cost one append to `collections.jsonl`
  per sefer. New engine verb `Collections::hold_works(name, title, works)`:
  titles a new folder by the given name (empty falls back to the name), keeps
  an existing folder's title and members, puts each work in once in the given
  order, and writes the folder in one append. New command `folder_hold`
  (registered in `lib.rs`).

Tests added (unrun):
`saving_a_result_set_as_a_folder_titles_it_by_the_name_and_holds_each_sefer_once`
(`girsa-note`), `the_works_of_a_result_set_are_the_whole_set_and_not_only_this_page`
(`results.rs`), `a_result_set_saves_as_one_folder_titled_by_its_name` (adapter).

**UI needed:** the search panel's Save button should make one call to
`folder_hold` with the query as name/title instead of looping `folder_edit`
(this fixes the folder title and the N writes); `api.ts` needs `folderHold`
plus its browser-mode case. No layout change.

## F4 — scope search to a folder or saved set — DONE (completed)

**Already there:** `girsa_search::scope::Scope` with `Asked` grouping and
`only_by`/`without_by`/steps; `find_scope`, `find_scope_set`,
`find_scope_folder`, `find_scope_drop` commands; the scope panel's folder rows
(`app/src/scopeview.ts`, `folderKey`, `folderSeforim`, tests in
`app/test/scope.test.mjs`); saved queries restore their scope on recall
(`query_recall`); the adapter test for `find_scope_folder`. A saved result set
is a folder, so folder scope covers both.

**Changed — `bc709afa`:** the folder→scope rule lived in the Tauri adapter only.
`girsa_search::scope` now owns it: `folder_key` (`folder:<name>`),
`folder_seforim` (a place reduces to the sefer it stands in, saved queries are
ignored, slugs not on the shelf are dropped, a sefer named twice is one step,
`None` when nothing on the shelf is named) and `Scope::with_folder` (ticking
narrows, unticking drops that step, unticking a ruled-out folder with nothing
picked restores the shelf, unticking beside other picks rules the folder out —
the same transitions the command had). `find_scope_folder` calls it, and the MCP
`search` tool gained a `folder` argument (refused by name when the folder is
missing or empty) and reports `scope` on the answer (empty = whole shelf).
Tests added (unrun): `a_folder_names_its_seforim_and_a_place_is_the_sefer_it_stands_in`
and `ticking_a_folder_narrows_to_it_and_unticking_takes_that_step_back` in
`scope.rs`; `a_search_can_be_scoped_to_one_of_the_readers_folders` in the MCP
engine test.

**UI needed:** none — the scope panel already lists folders and the scope
sentence/chips already name the folder's title (in the header area).

## F1 — group hits by sefer — DONE (counts fixed)

**Already there:** `girsa_app::results::Arranged` (`groups`, `best_groups` as
indices into the page hits, first-appearance order, a `best_form` projection),
`FoundPage.arranged` on every answer, the window's *Group by sefer* toggle
(`app/src/search.ts`, default stays hits, group head opens the first hit), unit
tests in `results.rs`.

**Gap fixed — `22d5e7e8`:** the group count was the page's rows, so a sefer with
132 hits read `3` on page one and `3` on page two. `GroupSpan` gained `count`,
filled by `Arranged::over` from the answer's whole-result per-sefer totals
(falls back to the page's rows when the answer has no totals, or the totals do
not name the sefer). Tests added (unrun):
`a_group_counts_the_sefers_hits_across_the_whole_result_set` (`results.rs`) and
`a_search_answer_carries_the_whole_result_sets_seforim_and_counts` (adapter,
over the real fixture index).

**UI needed:** show `group.count` on the group head in `app/src/search.ts`
instead of `group.hits.length`, and add `count: number` to `api.ts`'s
`GroupSpan`. No new control.

## What is unbuilt / unrun

- **Nothing was compiled or run** (task rule): no `cargo build/check/clippy/test`,
  no `npm test`, no `tsc`. Only `cargo fmt --all` ran, after each edit, clean.
- Rust changes to build/verify: `girsa-app` (`links.rs`, `lens.rs` test literal,
  `results.rs`), `girsa-note` (`collection.rs`), `girsa-search` (`scope.rs`),
  `girsa-mcp` (`tools.rs` + two tests), `app/src-tauri` (`commands/links.rs`,
  `commands/questions.rs`, `commands/search.rs`, `lib.rs`, `adapter_tests.rs`).
- Highest compile-risk spots (types/borrows read by hand, not by rustc):
  - `girsa-mcp/src/tools.rs::links`: `touching.links` moved into
    `pinned_first` and assigned back (`Touching` has no `Drop`, so the partial
    move should be fine); closure borrows `first` (`Option<String>`).
  - `app/src-tauri/src/commands/search.rs::find_scope_folder`: the
    `state.shelf()?` read guard lives across `with_folder` and is dropped at
    the end of its block before `state.chips.scope = scope`.
  - `girsa-app/src/links.rs::by_class` and its two new unit tests (fixture
    works built from `shelf::tests::work` with categories set by hand).
  - `girsa-mcp` tests: `Server::open` over a fresh temp personal layer with
    `pinned.json` / `collections.jsonl` written first.
- JS tests were not touched; the two UI follow-ups above (F5 `folder_hold`,
  F1 `group.count`) are described, not made.

## Notes / decisions for the owner

- **"These results" in F5 is the whole result set**, not the page on screen —
  the site's own `rSaveList` saves every book in the results, and the engine's
  facets already count every sefer in the set. A program or window that wants
  only the page can slice `Arranged::works` to the page; the current default is
  the whole set.
- **No new store.** The pin stays `personal/pinned.json` and folders stay
  `personal/collections.jsonl`; nothing else was written into the data model.
- `find_scope_folder` and MCP `search{folder}` still answer `Asked::Which`, the
  same question a shelf/sefer row does, so a folder and a sefer ticked together
  are an *or* (existing scope semantics, unchanged).
