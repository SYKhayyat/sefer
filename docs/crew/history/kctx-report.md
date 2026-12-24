# kctx — ConTeXt parallel texts across pages, and stream names read from channel declarations

Branch `work/kctx`, worktree `~/.cache/ksav-crew/w-kctx`.

Writer-only: **no `cargo` build/check/clippy/test, no `npm test`, no `tsc`**.
`rustfmt --edition 2021` was run on the edited Rust files. ConTeXt probes
were run directly from the TeX tree (`~/.cache/ksav-crew/texlive/bin/context`,
`pdftotext`, `pdfinfo`), in temporary files under `/tmp/kctx-probe` (not in the
repo). All Rust tests below are **unrun**.

## Commits (newest first)

- `b6ddf98b` `fix(engine): read a channel declaration for the name a stream note writes into`
- `1e186b90` `fix(engine): set ConTeXt parallel pairs as page-breaking split tabulate rows`

## Finding 1 — ConTeXt parallel pairs

### The old construct, confirmed with a probe

`model/context.rs` wrote one `\startksavpair … \ksavpair … \stopksavpair` per
chunk, defined in `model/ksav-env.tex` with
`\defineparagraphs[ksavpair][n=2,distance=1em]`. Reading
`tex/context/base/mkxl/tabl-mis.mkxl` confirms `\defineparagraphs` typesets each
cell as a `\vtop` and puts both in one `\hpack` in `\scratchbox`.

Probe `pair.tex` (A5, RTL, `defineparagraphs`, three `\input tufte` plus a
`\footnote` on each side):

- the PDF has three pages, but page 1 holds only the first `\input tufte` and
  the start of the second; the rest of the pair is **absent** from the PDF
  (`pdftotext`: 1 complete tufte waypoint "from the goats" per side instead of
  3; third tufte gone);
- the two footnotes were set on **page 2**, not page 1; page 3 is an empty
  page with only its number.

Probe `pair2.tex` (a pair that fits the page): both footnotes print at the
**page 1 foot** — so a fitting box does carry notes to the page foot; the loss
is in the unbreakable/overflowing box (and in the wrong-page placement when it
overflows). This corrects the earlier guess that a note inside a fitting box is
always stuck inside the box.

### The constructs read and probed

Read in the TeX tree: `page-str.mkxl` (output streams), `page-mvl.mkxl`
(columnsets and subcolumnsets), `page-mix.mkxl` (page/mixed columns),
`tabl-tbl.mkxl` (tabulate, including the experimental `P` split-paragraph
column), `tabl-mis.mkxl` (`defineparagraphs`). Probes in `/tmp/kctx-probe`:

| Construct | Probe result |
| --- | --- |
| Page streams (`\startoutputstream`/`\flushoutputstream`) | Flushed content enters the vertical list and **breaks across pages**, and a note in it prints on its own page (`ptexp1.tex`). But streams are **buffered and flushed one after another**; they cannot alternate two texts in parallel columns or keep them in step. |
| Page columns (`\startmixedcolumns`) | A **single sequential flow** through columns, not two parallel texts. Default `notes=no` postpones notes to the next page (`mixnote2.tex`: note on page 1 printed page 2); `notes=yes` dies in Lua in RTL (`mixnote3.tex`: `page-mix.lua` error). |
| Column set (`\startcolumnset`) | Single sequential flow across pages with notes at the page foot (`colnote3.tex`), still not two parallel texts. |
| Subcolumnsets (`\definesubcolumnset`) | Two independent flows in assigned columns, but every content page is followed by an **empty page** (LTR `subcol_flush.tex` and RTL `subcol_rtl_flush.tex`: pages 2/4/6 blank); in RTL the notes of the second substream are **lost** (`subcol5`/`subcol7`: only one `\footnote` prints). No chunk synchronisation. |
| Tabulate `P` split-paragraph columns | One row per pair: a row **breaks across pages** with the two columns kept in step, all text kept (`tabsplit.tex`, `tabsplit2.tex`, 2–3 pages). Notes in a row that fits print on that page's foot (`tabnote1/3.tex`). Limits: a note in a row that **spans pages** prints at the foot of the row's **last** page (`tabnote4`: mark page 2, note page 3; `tabsplit_rtl`: marks page 1, notes page 2); lowercase `p` loses notes completely (`tabp.tex`); a nested `\starttabulate` is refused with "Nested tabulate is not (yet) supported" (`tabblk_table.tex`) while a Natural `\bTABLE` nests and prints (`ntbinnest.tex`). |

No construct gives page-breaking *and* line-for-line chunk sync *and* keeps
every note on its mark's page. Tabulate `P` is the one that breaks across pages
and keeps the two texts in step; its residual note limit (a note inside a
chunk that crosses a page waits for that chunk's last page) is stated in the
capability sentence.

### What was implemented

- `ksav/engine/src/model/ksav-env.tex`: replaced `\defineparagraphs[ksavpair]`
  with `\startksavpair` / `\ksavpair` / `\stopksavpair` opening
  `\starttabulate[|P(\ksavpairwidth)|P(\ksavpairwidth)|]`, where
  `\ksavpairwidth = (\hsize - \emwidth)/2`, plus `\ksavempty` (`\strut`) for an
  empty cell. The writer emits the literal `\stoptabulate` after each pair
  because tabulate finds its end token in the input stream and a macro cannot
  supply it (`tabl-tbl.mkxl` `tabl_tabulate_pickup_generic`).
- `ksav/engine/src/model/context.rs`: `parallel()` writes one tabulate row per
  pair and the literal `\stoptabulate`; empty chunks write `\ksavempty` so an
  empty first cell does not shift the row's remaining cell into the left
  column; `parallel_depth` makes a table inside a parallel cell a Natural
  `\bTABLE` (nestable where a tabulate is not), and makes a pair nested inside
  a pair print both sides in ordinary flow rather than nest tabulates.
- `ksav/engine/src/model/capability.rs`: ConTeXt `Parallel` sentence is now:
  "the two texts are set side by side in a two-column table, one row per
  chunk: a pair breaks across pages, a note in a chunk is set at the foot of
  the page where that chunk ends (a note in a chunk that crosses a page waits
  for that chunk's last page), and there is no chunk synchronisation across
  pages".
- Tests updated/added (unrun):
  - `tests/parallel.rs`: capability assertion checks the new sentence;
    `context_pairs_are_a_two_column_tabulate_that_breaks_across_pages` checks
    the emitted pair, the literal `\stoptabulate` and the environment's `P`
    tabulate; `a_table_inside_a_context_pair_is_a_natural_table`;
    `a_long_parallel_chunk_with_notes_builds_with_context` (builds with
    ConTeXt when available); `empty_sides_print_only_what_they_carry` now also
    checks `\ksavempty`.

### Limits still standing

- A heading inside a parallel chunk fails in ConTeXt with the document's
  heading setup (`Missing \endcsname inserted` from `\getgparameters` inside a
  `\vtop`); it fails the same way with the old `defineparagraphs` construct
  (`dpblk_heading.tex`, `tabblk_heading.tex`). Not changed here.
- `P` is marked experimental in `tabl-tbl.mkxl` ("not public yet and only meant
  for Wolfgang, Mikael and Hans to play with"). It works in the shipped TeX
  Live (LuaMetaTeX 2.11.08, TeX Live 2025); worth knowing on a TeX Live bump.
- A note in a chunk that crosses a page prints at the foot of the chunk's last
  page, not the page carrying its mark; the capability sentence says so.

## Finding 2 — stream names and channel declarations

Before: with `#ערוץ("מקורות", מיקום: "רגל", גובה: 2cm)` and
`#הערת_מקור[…]` / `#הערה_זרם("מקורות")[…]`, the stream scan used
`DEFAULT_REGION_CM` (3.0 cm) while the emitted channel spelling
`#הערה(ערוץ: "מקורות")` measured 2.0 + `BAND_RULE_CM` (2.25 cm). The two bodies
measured differently and `measured_alike` kept the whole body as `Raw`.

Fix in `ksav/engine/src/geometry.rs`:

- `stream_command_names` reads the names stream commands write into: fixed
  aliases (`הערת_מקור`/`sourcenote_stream` → `מקורות`,
  `הערת_תוכן`/`contentnote` → `תוכן`) and the first positional or named
  `זרם:`/`stream:` argument of `הערה_זרם`, `_sf_stream_note` and `stream_note`.
- `foot_regions_cm` is the extracted channel-region arithmetic shared by
  `channel_region_cm` and the stream path. When a channel or region declaration
  names a stream's channel, the stream names enter that arithmetic instead of
  the flat stream default; a non-foot placement or a source tier then reserves
  0 exactly as the emitted channel spelling does. `#הגדרות_זרמים(גבהים: …)`
  keeps its existing stream-dictionary path when no channel declaration names
  the stream, so the pinned reserve tests keep their answers.
- Tests added (unrun): `unit_tests.rs`
  `a_stream_note_reads_the_channel_declaration_of_its_name` (height, all
  spellings, `סוף`/source-tier cases, region-under-name); `tests/model.rs`
  `a_stream_note_under_its_channel_declaration_is_not_kept_whole` (lowers to a
  typed note, no `Raw`, round-trips).

Pinned reserve tests (existing expectations in `unit_tests.rs` /
`height_spellings.rs`) were reasoned unchanged: default stream notes still
reserve 3.0 cm, declared `גבהים` dictionaries still use the old path, and the
channel/stream alias equivalence assertion still holds.

## Build pass — not done here, needs a cargo build

generated artefacts still carry the old capability sentence because
`facts.gen.json` is produced by `KSAV_BLESS=1 cargo test --test facts`, which is
a cargo build and was forbidden in this task:

1. in `ksav/engine`: `KSAV_BLESS=1 cargo test --test facts` — rewrites
   `ksav/engine/facts.gen.json` with the new ConTeXt parallel sentence;
2. in `ksav/app`: `node tools/emit-engine.mjs` — rewrites
   `ksav/app/src/engine.gen.ts` from that JSON;
3. run the unrun Rust tests listed above and the normal test suite.

## UI needed (no screens or buttons changed)

- After the build pass regenerates `ksav/engine/facts.gen.json` and
  `ksav/app/src/engine.gen.ts`, the compatibility report and engine switcher
  will show the new ConTeXt parallel sentence (two-column tabulate, pair breaks
  across pages, note waits for the chunk's last page; no chunk sync). Keep that
  sentence visible before an engine switch as `BACKENDS.md` §2 asks.
- No new buttons, palette commands or screens were added. Vocabulary is
  unchanged, so the completion palette stays as it was.
