# keng3 — each engine's own strengths, continued

Branch `work/keng3`, worktree `~/.cache/ksav-crew/w-keng3`.

Writer-only: **no cargo build/check/clippy/test, no npm test, no tsc**.
`rustfmt --edition 2021` was run on every edited Rust file. Every Rust test
below is **unrun**. Three small ConTeXt probes were run from the TeX tree in
`/tmp/keng3-probe`: `\startlinenumbering` compiles, a heading inside the
two-column `P` tabulate cell fails with `Missing \endcsname inserted` from
`\getgparameters`, and the bold-text fallback compiles.

## Commits (newest first)

- `d11ab663` `fix(engine): a collected channel's quotation heads its entry in both TeX writers`
- `5601d038` `fix(engine): keep notes, channel titles, and numbered text around ConTeXt pairs`

## What was fixed

### 1. Notes filed into a region nothing prints were dropped in LaTeX and ConTeXt

`model/channels.rs` `Channels::region_of` kept a note in any region named by
`אזור:`, a channel's `אזור:` option, or a collecting channel. `kept_at_end`
only prints regions whose placement is `SectionEnd`, `DocumentEnd` or `File`,
and `show` only runs for `#הצג_אזור`. So a note written
`#הערה(אזור: "טיפים")` with no declarations, or into a region placed at the
page foot with no `#הצג_אזור`, was stored in a `\ksavendnote` bin that was
never emptied: the note text was lost silently on both TeX writers. Typst sets
such a note at the page foot and warns (`layout::unknown_destinations`).

`Channels::kept_printed` now decides whether something will print the region
(shown by hand, or collected by a placement `kept_at_end` dumps). `region_of`
returns `None` otherwise, so the note takes the normal page-foot path and its
text survives. Tests:

- `tests/latex.rs`: `a_note_in_a_region_nothing_prints_is_still_set_at_the_foot`
  covers an undeclared region, a declared region with no collecting placement,
  a declared foot region, and a `#הצג_אזור` region (kept and printed).

### 2. A collected channel's `כותרת` was not printed

Both writers used a channel's `כותרת` only when it was on an `#אזור`
declaration; a channel's own title was dropped, while the capability table
called it native in LaTeX. `Channels::channel_title` reads it and `show` in
both writers emits `\ksavchanneltitle{…}` before that channel's
`\ksavendnotes` bin. New macros in `ksav.sty` and `ksav-env.tex`. The
capability table now calls `כותרת` native in ConTeXt too. Test:

- `tests/latex.rs`: `a_collected_channels_title_is_printed_above_its_entries`
  checks title before entries in both writers.

### 3. The LaTeX text around a reledpar pair is numbered again

`model/latex.rs` previously set `numbered = … && !has_parallel(flow)`, so a
document with a parallel block had no `\beginnumbering` around any ordinary
paragraph. A critical note (`\edtext`) or line number outside a pair was then
in unnumbered text: `\edtext` outside numbered paragraphs fails, and line
numbers disappeared from all text outside the pair.

`body_text_mapped` now opens `\beginnumbering` before the first non-parallel
block, closes it before each parallel pair, and reopens it after, while
`parallel_side` marks its `\pstart … \pend` chunks as already inside numbered
text so no nested `\pstart` is opened. A probe of two numbered segments around
a reledpar `pages` environment compiled under LuaLaTeX. Test:

- `tests/latex.rs`: `the_text_around_a_parallel_pair_is_still_numbered` checks
  the emitted segment order and the critical notes outside the pair; the
  source is also handed to `builds` (which needs TeX).

### 4. A ConTeXt heading inside a parallel cell lost the whole build

A heading inside a `#מקביל` chunk fails in ConTeXt inside the tabulate `P`
cell (`\getgparameters` / `Missing \endcsname inserted`), so the run stopped
and every text was lost. `context::Writer::heading` now, while
`parallel_depth > 0`, keeps the heading's words (and its number when set) as
plain `{\bf …}` text and writes a `\ksavwarn` line to the log. The warning
macro is added to `ksav-env.tex`; the ConTeXt `Parallel` capability sentence
names the limit. Test:

- `tests/parallel.rs`: `a_heading_inside_a_context_pair_keeps_its_text` checks
  the warning, the bold text and the capability sentence. Its bold fallback
  was compiled with this TeX Live.

### 5. A collected channel's quotation head

When a channel's `ראש` asks for `ציטוט`, the note's `ציטוט:` now heads its
collected entry in bold (`\textbf{…}\ ` in LaTeX, `{\bf …}\ ` in ConTeXt),
for numbered and markerless channels alike, instead of being printed only on
a critical note at the page foot. `Channels::quotes_head` reads the raw
`ראש`, independent of `Channels::note_head` (which only describes a
numberless series). The capability table and
`tests/capability.rs::an_entry_head_is_reported_part_by_part` now mark the
kept quotation native. Test:

- `tests/latex.rs`: `a_collected_channels_quotation_heads_its_entry`.

## What was not done / needs a run

- **No Rust test was run.** The unit and integration tests above are written
  but unrun, by the task's writer-only rule. Also `cargo fmt` was not run;
  `rustfmt --edition 2021` was run on each edited file and exited 0.
- **Generated artefacts are stale.** `ksav/engine/facts.gen.json` and
  `ksav/app/src/engine.gen.ts` still carry the pre-kctx ConTeXt parallel
  sentence (and therefore also miss the new heading clause and the new
  `כותרת` native answers). The build batch should run
  `KSAV_BLESS=1 cargo test --test facts` in `ksav/engine`, then
  `node tools/emit-engine.mjs` in `ksav/app`; no generated file was hand-edited.
- Not attempted: ConTeXt line-keyed critical notes (ConTeXt has line
  numbering, but no `\lemma` equivalent; the capability report still calls a
  critical address approximate there); `ראש: "תווית"` labels; note settings
  such as `גלישה` / `טורים` beyond the existing TeX support. Those remain
  stated as approximate in `capability.rs`.

## UI needed (no screen or button changed)

- The compatibility report already reads `capability::Report`. After the
  generated files are regenerated, it will show the longer ConTeXt parallel
  sentence ("a heading inside a chunk is set as plain bold text") and will
  stop listing a collected `ציטוט` head or ConTeXt `כותרת` as approximate.
  Keep those sentences visible before an engine switch as `BACKENDS.md` §2
  asks.
- No new palette commands, buttons or screens were added.
