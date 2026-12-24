# ghunt3 — bugs found and fixed in Girsa's Rust crates (corpus, search, updater, packets)

Worktree: `~/.cache/ksav-crew/w-ghunt3`, branch `work/ghunt3`.
Writer-only pass: **no** `cargo build/check/clippy/test`, `npm test`, `tsc` or other build was run.
What ran: `rustfmt --edition 2021` over every Rust file I edited (parses; formatting clean) and
`git status`. Every test below is **written and unrun**.

The first pass of this task died in the machine crash after eight commits and before it wrote this
report. It was resumed on the same worktree and branch: the eight commits below were already in
`git log`, the tree was clean, and the two last commits are new from this session.

## Commits already on the branch from the crashed pass (8)

1. `a4dec3b7` **display: a line break is a space in the plain text, and offsets cross it**
   `girsa-app/src/display.rs` — `display::plain` concatenated the runs' words alone, so every `<br>`
   glued the two words either side of it into one in a quote sent to Ksav (`sending`) and in an
   Otzaria heading's title (`contents`). `plain` now writes a space for a `Style::Break`, and
   `plain_offset` moves the pane's own character offsets over those spaces so a highlight starting
   after a break still starts on its letter. Files: `display.rs`, `contents.rs`, `sending.rs`.

2. `cd711e05` **the window's language names a work in the citation offer and the lane**
   `commands/lane.rs`, `commands/search.rs`, `questions.rs`, `girsa-app::naming`, `session.rs` —
   `landing_row`'s `called` closure, the lane's embedding titles and the coverage rows all used
   `work.he_title`, so an English window was told Berakhot in results and ברכות in the near misses.
   One rule now, `Language::work_title`, falling back to the slug.

3. `bac93b3d` **bookview: an edit made while a save is in flight is queued, not dropped**
   `girsa/app/src/bookview.ts` — the font, look and note saves shared one `saving` flag and returned
   at it, so a second edit during the first round trip was lost. `SaveQueue`: one save at a time, a
   later edit to the same field replaces the queued one. Test in `test/bookview.test.mjs`.

4. `9ad38c30` **contents: a failed fetch for another sefer leaves none of the old one**
   `girsa/app/src/tocview.ts` — `show()` cleared the drawn list on a slug change but kept `entries`
   and the daf grid, so a failed contents fetch for another sefer left the previous sefer's entries
   on screen. Both cleared before the ask. Test in `test/toc.test.mjs`.

5. `9b7139f5` **pane: a jump waits for the load it asked for instead of joining another**
   `girsa/app/src/pane.ts` — `load()` returned whatever fetch was in flight, so a scroll's page-load
   and a jump's band coalesced onto one promise and `goToId`'s three retries could exhaust without
   landing. Loads now joins only the same band; a different band waits and asks its own. Test in
   `test/pane.test.mjs`.

6. `6aed6e51` **a sefer is named in the window's language in the facets, the gap list and the lane sentence**
   `commands/search.rs` (facet rows named through `naming::work_title`), `reading::gap`/`gap_over`
   (`scan_gap` passes the session's language), `girsa-lane::coverage` (`said_named`), `girsa-nearby`
   (`Names`), `commands/lane.rs`, `adapter_tests.rs` and `tests/never_a_silent_gap.rs` and
   `tests/adjacent_is_never_the_answer.rs`.

7. `3cbfb04a` **find: a phrase across a `<br>` is one phrase, and the hits are still the pane's offsets**
   `girsa-app/src/display.rs`, `inside.rs` — `<b>…</b><br>הכל` read as one glued word to Ctrl+F, so a
   phrase typed with a space between the two words found nothing and what the engine marked there
   could not be located. `Shown::spaced()` gives the drawn text with each break as one space plus
   the map back to the pane's own character offsets; `inside::find`, `where_marked` and `marked_in`
   fold over that text and map matches back through it. Tests (unrun) in `display::tests` and
   `inside::tests`.

8. `e2676352` **corpus: a line break in a title or a heading is a space, not a glue**
   `girsa-corpus/src/markup.rs` (new, one shared scan `words`), `lexicon.rs`, `import/otzaria.rs` —
   `lexicon::without_markup` and `otzaria::strip_tags` were two copies that dropped every tag,
   `<br>` included, so a spelling split over two lines of a title list or a heading came out glued.
   One scan now writes `<br>` (any case, with or without slash / space) as one space and trims the
   ends. Tests (unrun) in `markup::tests`, `lexicon` and `otzaria`.

## Commits from this session (2)

9. `6320dac2` **search: a correction is taken from every root, not only the first that has one**
   `girsa-search/src/corrected.rs` — `Corrections::of` keeps **every** root that has a corrections
   file (a build is handed all roots and is not told which one is the personal layer), but
   `Corrections::text` returned on the first layer that had anything to apply. A correction held in
   a second root on a segment the first root also corrects was dropped from the index with no
   report: the search found the first root's reading and not the second's, and the second's stale
   count was never shown either. Each layer now corrects what the one before it left, in the order
   the roots were given; `applied`/`stale` are summed; `None` still means *nothing here changes
   what gets indexed*.
   Test (unrun), added to `girsa-search/tests/a_typo_you_fixed_is_findable_by_the_word.rs`:
   `corrections_from_two_roots_on_one_segment_are_both_applied` — two scratch roots each with one
   correction on the same segment (different words), both land, `applied == 2`, `stale == 0`.

10. `e336bde2` **scope: a click of a second row naming the same seforim is kept, not dropped**
    `girsa-search/src/scope.rs` — `Scope::add` deduped on the direction (`exclude`) and the seforim
    alone. A row that named the same seforim through a *different question* — a sefer row and an
    author row covering one sefer, or a folder whose members happen to be one shelf — was dropped:
    the click did nothing, `holds()` answered no so the row never drew as ticked, and unticking it
    had no step to take back. The dedupe now asks for the same row as well: `exclude`, `asked`,
    `key` and `slugs` together (identical rows still collapse to one step).
    Test (unrun), in `scope::tests`: `two_rows_naming_the_same_seferim_are_two_steps`.

## Found but not fixed (recorded, not decided)

* **Instrument scans read only the corpus root.** `girsa-search/src/bar.rs` `over_the_text` (the
  dilug and notarikon instruments) opens a work with `import::read_back(&self.root, slug)` and never
  consults `self.personal`. `Bar` already holds the personal root and citation mode resolves it
  through `Citations::root_of`, so a dilug or notarikon scoped to one of the reader's own seforim
  fails with *the work could not be read* about a sefer that is on the shelf. Fix needs the same
  root choice `Citations::root_of` makes, threaded through `over_the_text`. Left unfixed here: it
  needs a `Bar` with a personal root and its own test (unrun would still be fine, but it touches
  the instrument path a re-read should do).
* **Section names whose last word is a numeral.** `girsa-corpus/src/sections.rs` `read_as` tries
  the whole title, its **last word**, and its abbreviation as numbers (`read_as_a_number`), to
  rescue `טור יו"ד` arriving as `20` and `אדרת אליהו נח א` arriving as `58`. The last-word fallback
  is meant for names like `חלק א`, but a section titled `אורח חיים` has the last word `חיים`, which
  is also 68, and `יורה דעה`'s last word `דעה` is 79. So a bare `68` (or `79`) at the front of an
  address in the Tur is read as that chelek. Not tested or fixed — the right guard needs a decision
  about which titles may be read by a last word that is a real word (probably only a bare numeral
  letter like `א`/`ב`/`ג`, or only when the title's first word is a label word).
* **Windows-only lockstep not checked:** none.

## UI needed (collected for the design pass)

* None of the ten commits above adds or needs a control or a screen. The scope fix (10) changes a
  tick's state in the existing scope panel but no layout or wording; no new button.

## Checks run / not run

* Run: `rustfmt --edition 2021` on the three Rust files edited this session (all parse;
  `git status` clean after each commit), `git log`/`git show` to verify the earlier eight commits.
* Not run: any `cargo` command, `npm test`, `tsc` or build — per the writer-only rules. All tests
  named above are unrun and may need a compile fix on the batch build (zero compiler confirmation,
  `gcheck` owns that).
