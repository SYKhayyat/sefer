# Gdesk report — Girsa #44 and #46, engine side

Worktree: `~/.cache/ksav-crew/w-gdesk`, branch `merge-desk`.
No `cargo build/check/clippy/test`, `npm` or `tsc` was run per the task; `cargo fmt --all -- --check` ran clean. Tests below are written and **unrun**. No UI was changed and no `.comtai/` was committed.

## What was already in the tree (audited, not rebuilt)

- **#44** is already implemented engine-side in `girsa_app::gedolah` (`Profiles`, `seating`, `open`, `keep`, `forget`, `shelves_above`, `standing_on`, `columns`, `keeping`), `workspace::Gedolah`/`Seat`/`Standing`, `view::GedolahView`, and `app/src-tauri` commands; covered by `a_sefer_opens_with_the_mefarshim_kept_for_its_shelf.rs`, `workspace.rs` unit tests and browser `gedolah.test.mjs`. Profiles live in `personal/mefarshim.json`; classes are keyed by `girsa_corpus::commentator::key_of`; absent classes stay kept.
- **#46** is already implemented engine-side in `girsa_corpus::commentator` (`Register`, `Commentator`, `Attribution`, `Unplaced`, chronological ordering), `girsa_app::mefarshim::Marks::who` / `everyone` (per-anchor person join), `view::CommentatorsView`, and MCP `commentator` / `commentators` / `on_line`; covered by `the_commentators_are_a_register.rs`, `a_program_gets_the_same_engine.rs`, and the people/timeline tests.

## #46 — DONE for the engine gaps found (commit `6cf58400`)

- **English identity lookup**: `Register::find` now resolves the English stem the catalogue gives when every work agrees on it (`find("Rashi")` finds `רש״י`), folding ASCII case through `girsa_hebrew::normalize`; if two people share one English stem it returns `None` rather than guessing, and the normalized Hebrew author key remains the identity/join key.
- **English attribution qualifiers**: `attribution_of` now reads both `he_title` and `en_title` (the existing `DOUBT` table already listed `attributed to` but only `he_title` was passed). The qualifier keeps its spacing and the name as written (`"attributed to the Ramban"`, `to: Some("the Ramban")`) rather than collapsing to the first word.
- **Provenance**: each `Written` work now carries the catalogue's own `Source` (`sefaria` / `otzaria` / `mine`) so the register says which corpus text it came from; no fact is invented.
- Tests added in `the_commentators_are_a_register.rs` and one MCP assertion in `a_program_gets_the_same_engine.rs` (English query).

Left for #46 (unchanged, engine/data or ruling): real geographic place data and a map surface (timeline is already engine data); anonymous works remain counted rather than named; real-catalogue author grouping was not measured here.

## #44 — DONE for the engine gap found (commit `a1150d04`)

- **Empty profile entry masking**: `Profiles::nearest` skipped nothing when a shelf had an empty list (possible from a hand-edited/older `mefarshim.json`), so it returned that empty entry instead of the classes kept one shelf above. Empty entries are now skipped.
- **Kept-shelf listing**: added `Profiles::kept_shelves()` so an engine caller/UI can list the shelves that actually keep classes without needing a strip open on a sefer.
- Tests added in `gedolah.rs` unit tests.

Left for #44: the Source Packet clause is still not made — it is a cross-repository contract change (`sefer-crates` / Ksav) and an owner ruling per the docs; no packet or `sefer-crates` file was touched. The issue's fifth item (nikud/te'amim/theme/fonts as desk toggles) is still window-wide settings, not touched.

## UI needed (collected for the one design pass; nothing changed here)

- **#44**: a way to list and forget every shelf that has kept mefarshim from one place (can use `Profiles::kept_shelves()`), alongside the existing strip on a gedolah tab.
- **#46**: the existing timeline column already draws `commentator` names/years/era/doubt lines; it may show the English lookup name/doubt in English when the reader's language is English. No new mandatory surface was introduced by this pass.

## Compile confidence

`cargo fmt` parsed every touched file. Unrun tests: `the_commentators_are_a_register.rs` (two new tests), `a_program_gets_the_same_engine.rs` (one assertion), `gedolah.rs` (one unit test). Highest compile-risk areas: the new `Written { source }` field wiring and the `by_en` lookup; both use existing types (`Source`, `girsa_hebrew::normalize`) read before editing.
