# Gdeskm report — Girsa #44, the Gedolah desk (model and engine side)

Worktree: `~/.cache/ksav-crew/w-gdeskm`, branch `work/gdeskm`.
Per the task sheet no `cargo build`, `cargo check`, `cargo test`, `cargo clippy`, `npm test` or `tsc` was run. `rustfmt --edition 2021 --check` passes on every touched Rust file (so they parse), and `cargo fmt` was not needed beyond `rustfmt` on the two edited Rust files. Tests below are written and **unrun**. No UI was changed and no `.comtai/` or other tool file was committed.

## What was already in the tree (audited, not rebuilt)

Issue #44's main engine is already present from the prior desk and earlier Girsa history:

- `girsa_app::gedolah`: `Profiles` (`personal/mefarshim.json`), `Kept`, `seating`, `open`, `keep`, `forget`, `shelves_above`, `standing_on`, `columns`, `keeping`, `named`, `path_in`.
- `workspace`: `Gedolah { base, shelf, classes }`, `Class { key, name, en_name, works }`, `Standing { Open, Shut, Absent }`, `Tab::gedolah`, `Tab::standing`, `Workspace::seat` / `adopt` / `unseat`; a tab freezes its chosen classes and a session round-trips them.
- `view::GedolahView` and `app/src/gedolah.ts`; Tauri commands `keep_mefarshim` / `forget_mefarshim`; browser test `gedolah.test.mjs`; integration test `a_sefer_opens_with_the_mefarshim_kept_for_its_shelf.rs`.
- #46 `girsa_corpus::commentator` register and #50 `girsa_app::lanes` already merged beside it.
- Prior gdesk commits `a1150d04` (empty profile entries no longer mask shelves above; `kept_shelves()`) and `6cf58400` (#46 English lookup/provenance).

## Commits made on `work/gdeskm`

1. `02a4ace2` **gedolah: an empty profile entry is not a kept shelf, and every kept shelf can be listed (#44)**
   - Added `Profiles::keeps(&self, shelf) -> bool` as the one answer to *does this shelf keep classes* (empty entries ignored).
   - `GedolahView::of` used `profiles.of.contains_key(key)` directly, so a hand-edited/older empty entry displayed as a kept shelf/tab; it now calls `keeps`.
   - `Profiles::forget` removes an empty entry but returns `false` (nothing was kept).
   - Added `gedolah::kept_profiles(&Shelf, &Profiles) -> Vec<KeptProfile>` (`key`, `title`, `classes`) for a single surface listing every kept profile without a strip open on a sefer.
   - Tests added (unrun): unit test `an_empty_entry_is_not_a_shelf_that_keeps_anything`; integration tests `an_empty_profile_entry_is_not_shown_as_a_kept_shelf_or_a_kept_tab` and `every_shelf_that_keeps_classes_is_listed_with_its_title_and_classes`.

2. `f7653d2d` **gedolah: choose commentary classes from the shelf's list, not only from open columns (#44)**
   - Added `gedolah::available(shelf, slug) -> Vec<Class>`: groups the seforim the shelf places on a base into one `Class` per commentator (`key_of`), in printed order, with all his `works` on this base; unnamed commentaries are not classes here (as in `Column`/`Keeping::unnamed`).
   - Added `gedolah::choose(workspace, shelf, profiles, key, keys) -> Result<Vec<Class>, String>`: keeps an explicit chosen set of class keys for a shelf. A chosen class with nothing on the current sefer stays a class, named from another sefer the shelf has of his (no invented identity/title); the profile file is written before memory moves; missing columns for chosen classes are opened via `Workspace::seat`, and **no column is shut**.
   - Refusals are coded: `nothing-to-keep` (no tab/base or empty keys), `no-such` (shelf not above the base, or class not named by the shelf), `read-only` (layer rejected the write; nothing changed).
   - Tests added (unrun): `the_classes_a_sefer_offers_are_one_per_commentator_with_all_his_seforim_here`, `a_reader_can_choose_classes_from_the_shelfs_list_and_a_missing_one_stays_a_class`, `choosing_classes_refuses_a_wrong_shelf_an_unknown_class_and_a_layer_that_will_not_take_it`.

3. `23aaea5c` **docs: the gedolah engine now lists classes, chooses a set and lists kept shelves (#44)**
   - Updated `girsa/docs/record/the-shelf-and-the-search.md` and `girsa/PLAN.md` to describe the new engine capabilities and leave the remaining gaps accurate.

## Left undone, and why

- **Chosen set in the Source Packet (issue acceptance clause 4, PLAN item 3/#64).** `girsa-source` is the cross-repository contract and `girsa/BUILDER.md` §0.1 explicitly lists Source Packet field changes as STOP AND ASK (semver break in `sefer-crates`, coordinated release). No packet/`sefer-crates`/`girsa-desk` file was touched. The model needed is now clear: an optional field (no schema bump) on `SourcePacket` carrying the selected class keys / shelf key, populated by Girsa's send path and read back on a citation; it needs the owner ruling plus a Ksav-side consumer.
- **Desk-level reader settings (issue item 5).** Nikkud, te'amim, theme and fonts are already window-wide settings (`Session`/settings), not per-tab; changing that is a separate design decision and was not touched.
- **Genre grouping beyond commentators (Targum, Midrash, Halakhah classes).** The tree's "class" is deliberately a commentator (`key_of`), while Targum/Midrash/Halakhah are shelf/category facts and translation/variant lanes are #50's `girsa_app::lanes`. Grouping shelf categories into selectable classes would invent a taxonomy the corpus does not state, so it was not built here; a category-derived grouping would need a ruled mapping and real-shelf measurement.
- **Source as `(class, corpus)` (`Sefaria`/`Otzaria`/`Mine`).** `Kept` still identifies a class by commentator key only; a corpus-source filter would need separate class identity in `Class`/view (two works by one author in two sources) and a ruled behavior when the chosen source lacks the class. Not attempted rather than half-adding a duplicate-key class shape.
- **`Profiles::kept_shelves`/`kept_profiles` and `available`/`choose` are not called from any Tauri command or window module yet** (no UI changes per task). They are public engine functions ready for the shell.
- No real corpus measurement: only fixture shelf; real author grouping/unnamed counts remain unmeasured.

## UI needed (collected for the one design pass; nothing here changes the window)

- **Profile list/forget surface:** somewhere to show `gedolah::kept_profiles(shelf, kept)` — one row per shelf showing `title` and its classes, with a forget action calling the existing `forget_mefarshim` command. This fixes the current limitation that a kept shelf can only be forgotten from a strip on a tab with its sefer open.
- **Commentary-class chooser:** use `gedolah::available(shelf, base_slug)` for the current sefer's list of commentator classes (name, English name, works count, whether open/kept), allowing whole-class selection (and existing individual pane opening); saving the selection needs a new Tauri command wrapping `gedolah::choose` (plus its typed `services.gen.ts`/`api.ts` entry and the `nothing-to-keep`/`no-such`/`read-only` refusal wording if not already in `trouble.ts`). `choose` keeps absent classes and opens missing columns without shutting any.
- **Source Packet companion display:** once the `girsa-source` field is ruled and added, Ksav/Girsa need no new screen here beyond opening the companions named by an incoming citation; that is deferred with the packet clause above.
- **No new Hebrew strings were added for refusals** — `choose` uses existing codes `nothing-to-keep`, `no-such`, `read-only`, so `app/src/trouble.ts` needs no new entry for the existing command surface.

## Compile confidence (nothing was built or type-checked)

Risks I checked by reading:

- New `gedolah.rs` code uses existing types/APIs only: `Class`, `Kept`, `Shelf::works`, `Shelf::personal`, `Workspace::seat`, `taxonomy::shelf_title`, `Code::{NoSuch, NothingToKeep, ReadOnly}`, `refuse`, `key_of`, `named`.
- `Profiles::forget` still has one `remove`; empty-entry behavior asserted in the unit test.
- `KeptProfile` derives `Debug, Clone, PartialEq, Eq, Serialize`; `Kept` already implements those and Serialize.
- `GedolahView::of` only changed one expression (`profiles.keeps(key)`).
- Tests use existing fixture constants and `girsa_hebrew::normalize` already used in the file; `Standing` already imported. One new test indexes `profiles.of[&key]` exactly as existing tests do, and `rows` are looked up by key rather than assuming BTreeMap order.
- Clippy with `-D warnings` was not run; no `unwrap`/`expect` was added in library code, only in tests.

Gates skipped: every cargo/npm/tsc check (rule), including `cargo fmt --check` as a whole-workspace command; I ran `rustfmt --edition 2021 --check` on the touched Rust files and it returned 0. `node --check` was not needed (no TypeScript changed).
