# keng2 — adversarial tests for notes on notes, tiers/streams and parallel texts

Branch `work/keng2`, worktree `~/.cache/ksav-crew/w-keng2`.

Writer-only: **no `cargo` build/check/test, no `npm test`, no `tsc`, no TeX
run**. `rustfmt --edition 2021` was run on every edited Rust file; all tests
below are **unrun**. TeX-backed tests skip when there is no TeX Live and fail
when `KSAV_REQUIRE_TEX` is set, as the existing tests do.

## Commits (newest first)

- `86388580` `test(engine): keep the bidi mark inside the paragraph under test`
- `e467d116` `fix(engine): a foot channel with no declared height reserves the working default`
- `85ab5ac7` Revert of the capability-sentence change below (generated files were not regenerated)
- `0f3a3a1b` `test(engine): hold the side-note source in a local string`
- `8c84415d` `test(engine): hard tests for deep notes, tiers, streams and parallel texts on all three writers`
- `699f5317` `fix(engine): find channels and bins across content, keep the default series, and pair named parallel chunks first`

## Bugs fixed

1. **Declarations and kept-note bins were invisible inside tables, parallels,
   calls and note bodies.** `model/channels.rs` `declarations` (now line 481)
   recursed only into list items and `Channels::find_bins` (line 251) only into
   paragraphs, headings and lists. A channel or region declared inside a
   parallel side was ignored, and a kept note in a table cell or a parallel side
   was recorded in a bin whose `\ksavendnotes`/`\ksavendnote` was never printed,
   so its text was dropped in silence. Both now walk tables, parallel sides,
   list entries, note bodies and `Call`/option content values (helpers
   `declarations_inlines`/`declarations_options`/`declarations_value`,
   `find_bins_options`/`find_bins_value`).
2. **The default channel declared as `הערה` became a second series.** In
   `Channels::of` (`channels.rs:48`) `#ערוץ("הערה", …)` took series B while a
   plain `#הערה` stayed series A, so the same channel had two counters and a
   placement declared for the default channel was ignored by plain notes. The
   default channel is now always series A, `letters()` does not repeat A, and
   `decl(None)` looks up `הערה` (`channels.rs:104`). `note_channel` maps a bare
   tier (`#הערה_בדרגה(2)`) to its channel (`הערה_ב`), and `note_series`,
   `note_head`, `note_placement` and `region_of` all use it, so a declared
   channel's placement, region and `ראש` reach the tier spelling too.
3. **A note inside a side note lost its hoisted text.** In `model/latex.rs`
   `note()` the side-note branch (now lines 970–1002) never flushed
   `self.hoisted`, so a nested note's `\footnoteXtext{…}` was either lost or
   printed after the next note. It is now emitted right after the
   `\ksavside{…}` call.
4. **A named parallel chunk could steal the slot of a later chunk's match.**
   `model/parallel.rs:107` `pairs()` paired left chunks in order and let an
   unmatched named chunk take the first unused right chunk, so with left
   `[א, ב]` and right `[ב]`, left `א` was paired with right `ב` and left `ב` was
   paired with an empty chunk. Named chunks are now matched over the whole side
   first, and only unmatched chunks fall back. `model/latex.rs:683` also skips
   emitting a reledpar `pages`/`pairs` environment when there is no chunk at all
   (two empty sides); reledpar refuses a `Leftside` with no `\pstart`.
5. **The stream alias and its channel spelling measured 0.25 cm apart.**
   `auto_notes_region_cm_scan` reserved `DEFAULT_REGION_CM` for `#הערת_מקור`,
   while `channel_region_cm` added `BAND_RULE_CM` to `DEFAULT_REGION_CM` for
   `#הערה(ערוץ: "מקורות")`, even though the prelude sends both to one call.
   `measured_alike` then kept any body with a stream alias whole as `Raw`, so
   its notes could not be typed or ported. A foot with no declared height now
   reserves `DEFAULT_REGION_CM` alone (`model/geometry.rs:639`), matching the
   streams' own default; `src/unit_tests.rs` pins the two spellings to one
   answer.

## Tests added (all unrun)

- `tests/model.rs`: `deep_notes_on_notes_with_tiers_and_streams_round_trip_on_typst`
  — six levels through `#הערה`, `#הערה_ב`, `#הערה_ג`, `#הערה_על_הערה`, an
  undeclared channel and `#הערת_מקור` with niqqud and mixed direction; model
  equality, same SVG/PDF pages from the model, no raw nodes, and every text
  printed.
- `tests/latex.rs`:
  - `five_deep_notes_in_one_series_hoist_in_order_and_build` — five default
    series levels, exact hoist order, LuaLaTeX build.
  - `deep_notes_in_each_series_with_niqqud_and_mixed_direction_build` — five
    series A–E, niqqud, `(Rashi 12a) --`, dropped bidi mark, LuaLaTeX build.
  - `a_deep_note_on_a_note_in_a_heading_keeps_every_text_after_it` — deep note
    in a heading, texts after heading before body, LuaLaTeX build.
  - `naming_the_default_channel_in_a_declaration_keeps_one_series`,
    `a_tier_note_follows_the_channel_it_names` (placement and critical `ראש`),
    `a_kept_note_in_a_table_or_a_parallel_is_printed`,
    `a_note_inside_a_side_note_hoists_after_it`,
    `a_channel_declared_inside_a_parallel_side_is_honoured`.
- `tests/context.rs`:
  - `five_deep_notes_keep_every_class_and_level_in_context` — classes A–E,
    niqqud, mixed direction, dropped bidi mark, exact hoisted order, ConTeXt
    build.
  - `a_stream_and_a_tier_on_a_note_keep_their_classes` — stream note and tier
    note on a note, classes A–C, ConTeXt build.
- `tests/parallel.rs`:
  - `named_chunks_pair_by_name_before_a_lone_chunk_takes_a_slot` — LaTeX and
    ConTeXt pair order with a missing counterpart.
  - `empty_sides_print_only_what_they_carry` — one empty side and both empty on
    Typst, LaTeX and ConTeXt (no phantom reledpar/ConTeXt pair).
  - `parallel_notes_niqqud_and_mixed_direction_on_all_three_engines` — notes on
    notes three deep in one series, a stream note on the other side, niqqud,
    mixed direction, bidi marks; Typst compile/page text and model roundtrip,
    LaTeX series/order + LuaLaTeX build, ConTeXt classes/order.
  - `a_long_parallel_document_keeps_every_paragraph_and_builds` — 40 paragraphs
    left vs 30 right: 80 `\pstart`/`\pend`, 10 empty right chunks, all left and
    right text on every writer (Typst model roundtrip only), LuaLaTeX build.
  - `a_two_document_parallel_keeps_its_declarations_and_notes` — the leading
    document's channel declaration reaches both sides, both notes kept and
    printed, Typst compiles with the part.
  - `a_parallel_document_with_niqqud_builds_with_context` — ConTeXt build with
    niqqud, mixed direction and chunk anchors.
  - `the_capability_table_holds_the_three_engines_to_their_answers` unchanged.
- `src/unit_tests.rs`: the channel/stream reserve equivalence assertion in
  `a_channel_reserves_the_page_foot_only_when_it_lands_there` (not a new test
  name; the existing expected value was corrected from `DEFAULT_REGION_CM +
  BAND_RULE_CM` to `DEFAULT_REGION_CM` and an equality with `#הערת_מקור` was
  added).

## Findings not fixed (need a run or a design choice)

1. **ConTeXt parallel pairs are one boxed block — notes inside them and pages
   across them.** `model/context.rs:696` emits one `\startksavpair…\ksavpair…
   \stopksavpair` per chunk and `model/ksav-env.tex:15` defines it with
   `\defineparagraphs[ksavpair][n=2,distance=1em]`. Reading the TeX Live
   implementation
   (`~/.cache/ksav-crew/texlive/share/texmf/tex/context/base/mkiv/tabl-mis.mkiv`,
   `\startparagraphs`/`\stopparagraphs`) shows it packs both cells into
   `\scratchbox` as `\vtop`s and typesets
   `\inheritedparagraphsframed{\box\scratchbox}`: the pair is one box, so it
   cannot break across a page, and a note inside a cell stays inside that box
   rather than reaching the page foot. This was not compiled here, so it needs
   a TeX run to confirm the note loss, and then either a stream/column
   implementation for parallel chunks or a capability sentence saying so.
2. **A channel declaration plus a stream alias is still outside `measured_alike`.**
   With `#ערוץ("מקורות", מיקום: "רגל", גובה: 2cm)` and
   `#הערה_זרם("מקורות")[…]` (or `#הערת_מקור[…]`), the source is measured by the
   stream scan (`DEFAULT_REGION_CM`, 3.0 cm) while the emitted channel spelling
   is measured from the declaration (2.25 cm). The model therefore keeps that
   body whole as `Raw` (pages stay the same, but the notes are not typed or
   portable). The stream scan needs to read the channel declaration for the
   names the stream commands write into; this was not changed because it touches
   the pinned reserve arithmetic in `unit_tests.rs` / `height_spellings.rs`.
3. **An undeclared `אזור:` in the TeX writers.** `Channels::region_of` files any
   `#הערה(אזור: "x")` into a bin even when `x` is neither a declared region nor
   a declared channel. With no `#הצג_אזור("x")`, `Channels::placement("x")` is
   `None`, so `kept_at_end` prints nothing for that bin (Typst prints the note at
   the page foot with a warning). Worth a decision and a test; not touched.
4. **Capability sentence for the ConTeXt pair was reverted.** Changing
   `capability.rs` `Support::Approximate` text requires regenerating
   `ksav/engine/facts.gen.json` and `ksav/app/src/engine.gen.ts` (both still
   carry the old sentence), so the text change was reverted rather than leaving
   generated files stale. The UI note below depends on regenerating them.

## UI needed (no screens or buttons changed)

- After regenerating the two generated files, the compatibility report's
  ConTeXt parallel sentence should name the pair's box limits (a pair cannot
  break across a page; a note inside a pair is set inside that box), and the
  engine switcher should keep that sentence visible before a switch as
  `BACKENDS.md` §2 asks.
- No new buttons, palette commands or screens were added; the existing
  completion palette should continue to treat `#הערה_א…ז`, `#הערה_על_הערה`,
  `#הערה_בדרגה`, `#הערה_זרם` as supported on all three engines (already
  reported by the previous engines pass; this pass added no vocabulary).
