# gfix report — work/gfix

Base: `430b2765` (Merge branch 'work/ghunt2' into work/gmerge). Five commits, one per issue, working tree clean.
No cargo build/check/test, npm test or tsc was run (writer-only task). `rustfmt --check` on every edited `.rs` file passed; `node --check` on every edited `.mjs` test passed; the `Loads` algorithm was sanity-checked in a throwaway inline node script mirroring pane.ts (no build). All tests listed below are written and **unrun**.

## 1. `display::plain` glued words across `<br>`

Commit `a4dec3b7`.

- `girsa/crates/girsa-app/src/display.rs`: `plain()` now writes a space for a `Style::Break` run instead of emitting nothing, so `<b>…</b><br>הכל` reads `… הכל` in `sending::shown` and in `contents::titled`.
- Same file: added `plain_offset(text, pointing, at)`, which translates the pane's character offsets (where a `<br>` is no character) into offsets in `plain`'s text (where it is one space). `girsa/crates/girsa-app/src/sending.rs` (`send`) applies it to `from_char`/`to_char` before slicing, so a highlight starting after a line break does not lose a letter now that `plain` has gained a character there. This was a real regression risk of the plain fix: the frontend's DOM ranges count `<br>` as 0 characters (the same count `Shown` keeps), so without the translation a quote selected mid-word after a break would start one letter early per break.
- Other tag-stripping in the crate, checked:
  - `display::bits`/`Shown::of` — the only other scan. It deliberately keeps counting 0 characters for a break, because `Shown` maps the pane's own highlight offsets to file spans (used by `fixing::correction`, `inside`, `spans`, `link_words`). Changing it would shift corrections on any line with a `<br>`. The equality test `what_was_drawn_is_what_the_pane_would_have_drawn` now asserts the two conventions explicitly (plain `"ראשון שני"`, Shown `"ראשוןשני"`).
  - `markup.rs` escapes, does not strip.
  - `enough::around_within` already turned a Break run into `" "` (existing test).
  - Outside the crate (not touched, reported): `girsa-corpus/src/lexicon.rs::without_markup` and `girsa-corpus/src/import/otzaria.rs::strip_tags` also drop tags with no space for `<br>`. They strip title/heading markup; a `<br>` there would glue too, though headings in the corpus are one line. `girsa-link/src/parallels.rs::strip_markup` already pushes a space after a tag.
- Tests written: `display::tests::a_line_break_in_a_plain_line_is_a_space` (plain/`<br/>`/`<br />`, nested markup, `plain_offset` boundaries); break assertions added to `what_was_drawn_is_what_the_pane_would_have_drawn`; `sending::tests::a_quote_across_a_line_break_keeps_the_two_words_apart` (whole quote has the space; mid-word selection after a break lands on the right letters); `contents::tests::a_heading_with_a_line_break_in_it_keeps_the_two_words_apart`.

## 2. Work titles ignored the window's language

Commit `cd711e05`.

- `girsa/crates/girsa-app/src/session.rs`: added `Language::work_title(he, en, slug)` — `title_of`'s rule plus the slug fallback (never the empty string). Unit assertions added to `the_language_says_which_of_a_sefer_s_two_names_to_print` / `a_sefer_with_only_one_name_is_still_named`.
- `girsa/crates/girsa-app/src/naming.rs`: added `pub fn work_title(shelf, slug, language)` (lookup + `Language::work_title`), and `Naming::named` now calls it, so place rows and work rows share one rule.
- `girsa/app/src-tauri/src/commands/questions.rs`: `folders()`'s whole-sefer member now calls `girsa_app::naming::work_title` instead of its inline copy (same behaviour; existing adapter test still pins it).
- `girsa/app/src-tauri/src/commands/search.rs`: `landing_row` takes `language` (already in scope in `find`) and its `called` closure uses `naming::work_title`; both call sites pass it. Made `landing_row` `pub(crate)` so the wording test can drive it with a constructed `Landing`.
- `girsa/app/src-tauri/src/commands/lane.rs`:
  - extracted `pub(crate) fn lane_titles(shelf, slugs, language)`; `lane_embed` uses it instead of `work.he_title`.
  - `lane_row`'s `coverage.chosen` rows also used `covered.title` straight from `girsa-nearby` (which stores `he_title`); now named with `naming::work_title` from the shelf and `state.session.language`.
- Tests written (`girsa/app/src-tauri/src/adapter_tests.rs`): `a_citation_near_miss_names_the_sefer_in_the_window_language` (English → `Berakhot`, Hebrew → `ברכות`), `the_lane_names_its_seforim_in_the_window_language` (English title, Hebrew title, slug fallback for an absent sefer), `the_embedding_job_names_its_sefer_in_the_window_language` (one chosen sefer, English window, embed progress `what == "Berakhot"`).
- Same pattern found by grep, not fixed (need language threaded through a crate API or a command signature):
  - `girsa-nearby/src/adjacent.rs::Adjacency::refresh` stores `Covered.title = work.he_title`; the window is fixed at `lane_row`, but `girsa-lane` CLI / `girsa-mcp` still read the Hebrew title from `Coverage`.
  - `girsa-app/src/reading.rs::gap_over` sets `Scanned.title = work.he_title` (the gap list in the window); `gap_over` has no language parameter.
  - `girsa-search/src/facets.rs::Catalogue::of` sets facet `title = work.he_title`; `search::find` passes `row.label` into `SeferTotal` and the facet rows, so sefer names in the search facets are Hebrew in an English window.
  - `girsa-mcp` / `girsa-chain` printers use `he_title` (not the window).

## 3. `bookview.ts` dropped a second edit during a save

Commit `bac93b3d`.

- `girsa/app/src/bookview.ts`: added exported `SaveQueue` — one save runs at a time; edits wait under a key; a later edit to the same field (`font:<slug>`, `look:<slug>`, `note:<slug>`) replaces the waiting one so the latest value goes; one field's edit does not overtake another field's earlier one; a throw past the job's own handling does not strand the queue. `saveFont`/`saveLook`/`saveNote` now push jobs instead of returning at `if (this.saving) return;`. `saveNote` captures `input.value` at click time. No visible change: same `bookSaving` / saved / trouble notes in the same places.
- Test written: `girsa/app/test/bookview.test.mjs` (async `run()` now) exercises `SaveQueue`: second edit queued, latest per field wins, cross-field/slug order, and an edit behind a throwing save still runs. Loaded only by `node --check`; not run (would need esbuild via `npm test`).

## 4. `tocview.show()` kept the old sefer's contents on a failed fetch

Commit `9ad38c30`.

- `girsa/app/src/tocview.ts`: in `show()`, when `changed` (slug differs from the previous one), `this.entries = []` and `this.drawDaf()` run before the fetch is asked, so a failed `seferContents` for the new sefer leaves neither the old entries in hand nor the old daf grid on screen (the drawn list was already cleared).
- Test written: `girsa/app/test/toc.test.mjs` — source guard (same style as `pane.test.mjs`) that the changed-slug branch clears `entries` and calls `drawDaf()` before `api.seferContents(slug)`. Checked by `node --check` and a standalone node check of the regex against the file; full suite not run.

## 5. `pane.ts` jump joined another band's fetch

Commit `9b7139f5`.

- `girsa/app/src/pane.ts`: added exported `Loads` — one fetch at a time; a request for the **same** band joins the in-flight fetch, a request for a different band waits for the current fetch (catching its failure, which belongs to the other caller) and then runs its own fetch. `load()` now runs through `this.loads.run(at, count, …)` instead of `if (this.fetching) return this.fetching;` (field removed). `goToId` and `goToWords` await the single load they need; the `for (tries < 3)` loops are gone. `extend` and `goToFraction` keep their existing behaviour (coalescing, error reporting).
- Test written: `girsa/app/test/pane.test.mjs` (async `run()` now) — `Loads`: different band does not join the in-flight fetch and fetches after it finishes; same band shares one fetch; a failed band does not stop the band waiting behind it; plus source guards that `load()` uses `this.loads.run(`, no longer references `this.fetching`, and `goToId` awaits `this.load(` with no three-try loop. `node --check` passed; algorithm mirrored in a throwaway node script and passed. Full suite not run.

## UI needed

None of the five fixes needed new UI or new wording. Two design decisions found along the way, recorded here because they touch user-facing behaviour and need a deliberate answer rather than an invented one in a writer-only pass:

1. **Ctrl+F phrase across a `<br>`.** `inside::find` and `where_marked` search `Shown::of(...).text()`, where a `<br>` is 0 characters (the pane's own offset currency), so a phrase whose two words are separated by a line break in a segment reads as one glued word to the find bar even though `display::plain` now reads them apart. Fixing it means either the pane drawing a character for a break (changes every highlight/correction offset on those lines) or a separate drawn-text for find that maps back to `Shown` offsets — a frontend/coordinate decision, not a one-line change.
2. **Remaining work names outside the window's language**: the sefer names in search facets (`girsa_search::facets::Catalogue`), the OCR gap list (`reading::gap_over`'s `Scanned.title`) and `girsa-nearby`'s stored `Covered.title`. The window-facing lane coverage now overrides `Covered.title`, but the other two need `Language` threaded through those crate APIs (or a command-layer lookup) before they can follow the window; no wording changes needed.

Existing `girsa-app` test `what_was_drawn_is_what_the_pane_would_have_drawn` was updated deliberately to state the plain-vs-Shown break difference; no other pre-existing assertion was weakened.
