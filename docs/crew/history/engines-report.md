# Engines: each backend's own strengths (work/ds9-engines)

Worktree: `~/.cache/ksav-crew/w-engines` (branch `work/ds9-engines`).
Writer-only task: no `cargo build/check/clippy/test`, no `npm test`/`tsc`, no
network, no subagents. Every compiler run below is `lualatex`, `context` or
`typst` on a small file under `spike/backends/survey/` (the TeX Live is
`~/.cache/ksav-crew/texlive`, as the task named).

## 1. Survey: what a `.ksav` says today, and what each backend does with it

The model (`ksav/engine/src/model/`) types: prose; the marks (`*`, `_`, bold,
italic/slant, underline, strike, highlight, super/subscript, small caps);
headings 1–6 with looks; three list kinds; tables with header cells and spans;
notes (`#הערה` with `ערוץ`, `אזור`, `שם`, `ציטוט`, style options and nesting);
channel and region declarations (`#ערוץ`, `#אזור`); showing a region
(`#הצג_אזור`); anchors and references; images; a document's own `#let`
definitions; escape blocks (`#לטך`, `#קונטקסט`); calls to the rest of the
vocabulary with literal arguments; chunk anchors (`#עוגן`) and parallel texts
(`#מקביל`, pages/columns, anchors/blocks). Everything else is `Raw` with a
reason, or an untyped `Call`.

Backend behavior in the tree before this task (all in `model/capability.rs`,
`model/latex.rs`, `model/context.rs`, `model/typst.rs`):

| `.ksav` construct | Typst | LaTeX (LuaLaTeX + ksav.sty) | ConTeXt (ksav-env.tex) |
|---|---|---|---|
| prose, marks, headings, lists, tables, anchors, references, images | native | native | native |
| `#הערה` channel as series | native channels; native balanced default series; other channels are regions/streams | reledmac series A…Z (`\ksavchannel`); default A, declared channels B… | `\definenote[ksavnoteA…]` classes, independent counters |
| note nesting (`#הערה[…]`) | native footnote inside footnote (Typst hoists; all levels print) | emitter hoists inner mark (`\footnoteXmark{}`) and text (`\footnoteXtext{}`) after the outer note; direct TeX nesting fails | emitter hoists `\note[…][ref]` + `\setnotetext[class][ref]`; native `\ksavnoteA` inside `\ksavnoteA` compiles but silently drops inner text |
| tier/stream spellings (`#הערה_א…ז`, `#הערה_על_הערה`, `#הערה_בדרגה`, `#הערה_זרם`, `#הערת_תוכן`, `#הערת_מקור`) | typed by the prelude | **before this task**: untyped `Call`, refused as "no LaTeX body"; now typed as `Note` and printed | **before**: untyped `Call`, refused; now typed and printed |
| `#ערוץ("x")` not declared, named by a note | a page-foot region of its own, own counter | **before**: folded into series A; now its own series | **before**: series A; now its own class |
| critical channel (`ראש` without `מספר`) | markerless entry headed by quotation/address | reledmac `\edtext{}{\lemma{…}\Xfootnote[…]{…}}` with line numbers | approximated: a marked note led by its quotation |
| line numbers | `par.line(numbering:)` (Ksav prelude uses it for `שורה` addresses) | reledmac `\firstlinenum`/`\linenumincrement`, numbered `\pstart…\pend` | `\startlinenumbering` |
| regions / collected notes / placements | fixed regions, end/section/file placements, show region | kept notes `\ksavendnote`, printed by `\ksavendnotes` | same kept-note mechanism |
| parallel texts (`#מקביל`) | grid beside each other, no chunk sync | reledpar `pages`/`pairs` + `\Pages`/`\Columns`, one `\pstart…\pend` per chunk each side | **before**: one global `\defineparagraphs` pair; now one pair of columns per paired chunk, still no cross-page sync |
| escape blocks | own only; other engine refused | own only | own only |
| many channel/note settings (`גלישה`, `טורים` >3, `ראש` addresses, region heights) | native | some approximated/refused and named in the report | several approximated/refused and named in the report |

Two model gaps found in that survey and fixed in step 2 (below):

1. The tier and stream note spellings were vocabulary commands but not `Note`
   nodes, so `#הערה_ב`, `#הערה_ג`, `#הערה_על_הערה`, `#הערה_בדרגה`,
   `#הערה_זרם` were `Feature::Command`/`TypstSource` and LaTeX/ConTeXt refused
   them ("no LaTeX/ConTeXt body for this command yet").
2. A note in a channel the document never declared was sent to series A on
   both TeX writers, so two independent streams collided in one counter. The
   Typst side gave it its own region; `channels.rs` now gives every
   undeclared/tier channel its own series letter after the declared ones.

## 2. Engine strengths not reached — compiled Hebrew probes

The probe sources and a runner are in `spike/backends/survey/` (`./run.sh`
compiles all of them; a `*-fails` file is an expected failure, and
`context-nested-native-loses-text.tex` compiles but drops inner text, which
`pdftotext` shows). All probes were compiled here with the TeX Live at
`~/.cache/ksav-crew/texlive` and `typst 0.14.2`.

Legend: **works** = compiled and the output contains the expected text /
structure; **works with limits** = compiles and prints the text, but with a
named limitation; **no** = failed to compile or dropped the text in the probe.

| Feature | Typst | LaTeX (LuaLaTeX + reledmac/reledpar) | ConTeXt (LMTX) |
|---|---|---|---|
| several critical apparatus series (reledmac `\Afootnote`…, 7 series tested) | **no** native critical/lemma apparatus (Ksav prelude approximates the entry) | **works** — `latex-critical-series.tex`: `series={A..G}`, `\edtext`/`\lemma`/`\Xfootnote`, Hebrew; 7 entries print | **no** native critical apparatus; **works with limits** only as a marked note led by its quotation (Ksav's approximation) |
| familiar footnote series, independent counters (`\footnoteA`…, `\definenote`) | **works with limits** — one native footnote counter/series; independent streams need Ksav blocks/counters (`הערה_זרם`) | **works** — `latex-familiar-nested.tex`, `latex-reledpar-notes.tex`: A/B/C notes in Hebrew, separate numbers | **works** — `context-note-classes.tex`: A/B/C classes, Hebrew letters/symbols/numbers, columns/paragraph run-in |
| lemmata and line-number notes (`\edtext`/`\lemma`, line in entry) | **works with limits** — line numbers via `par.line`; no lemma/critical attachment (Ksav `ראש: "שורה"` is its address approximation) | **works** — `latex-critical-series.tex`: line numbers on every critical entry; `latex-sameword.tex`: RTL `\sameword` works under LuaTeX; `latex-parshape.tex`: RTL `\parshape` works | **works with limits** — line numbering exists; no `\lemma` equivalent (quotation-leading marked note is the approximation) |
| notes inside notes, more than one level (direct nesting) | **works** — `typst-nested-notes.typ`: 4 levels, all texts print | **no** direct — `latex-nested-direct-fails.tex` fails (`\content already defined`); **works with limits** through the emitter's hoisting below | **no** direct — `context-nested-native-loses-text.tex` compiles, prints the outer note and silently loses inner texts |
| notes inside notes, hoisted by the emitter (multi-level, separate series) | **works** natively without hoisting | **works** — `latex-nested-hoisted.tex`: outer A, inner B, deep C; all texts and marks in order; `latex-critical-nested-hoisted.tex`: critical nested note follows its outer; `latex-critical-nested-direct-fails.tex`: direct nested `\edtext` fails on the second pass | **works with limits** — `context-nested-hoisted.tex`: `\note[ksavnoteB][ref]` + `\setnotetext[ksavnoteB][ref]` prints all levels in separate classes; the cross-referenced inner mark resolves on the normal multiple passes |
| reledpar synchronised parallel texts / pages | **works with limits** — `typst-features.typ`: grid side by side; no chunk synchronisation and no facing-page sync (Ksav reports it Approximate) | **works** — `latex-reledpar-pages.tex`, `latex-reledpar-columns.tex`, `latex-reledpar-lone-chunk.tex`, `latex-reledpar-notes.tex`: facing pages and columns, chunk pairing, lone chunks, notes in both sides; Hebrew original lands on the right column under RTL | **works with limits** — `context-side-by-side.tex` and `context-parallel-chunks.tex`: `\defineparagraphs[n=2]` side-by-side, one pair per chunk, unequal/lone chunks preserved; no cross-page chunk sync (ConTeXt's page streams are marked experimental in `page-str.lua`) |
| streaming parallel text / page streams | **no** native page streams (grid/`place` only) | **no** — `flowfram` is absent from this TeX Live | **works with limits** — `context-streams.tex`: `\startoutputstream`/`\flushoutputstream` prints both Hebrew streams; source calls the subsystem experimental |
| side-by-side paragraphs / columns, independent of reledpar | **works** — `typst-features.typ`: `grid(columns: (1fr, 1fr))` | **works with limits** — `latex-reledpar-columns.tex` (`pairs`/`\Columns`) for two flows | **works** — `context-side-by-side.tex`: `\defineparagraphs[n=2]`; unequal paragraph counts stay in their own columns |
| column sets (fixed multi-column page, span, RTL) | **works with limits** — columns/grid flow, no page-column-set spans | **no** native column sets in this TeX Live (reledpar has only the two-side case; `multicol` absent) | **works** — `context-columnsets.tex`: `\definecolumnset[daf][n=3,direction=reverse]` + `\definecolumnsetspan[mid]`, Hebrew RTL columns and span compiled |
| layers / absolute page placement | **works** — `typst-features.typ`: `place(top + right, …)` compiles with Hebrew | **no** native layer package in this TeX Live (`tikz`/`eso-pic` not in `flake.nix`’s package list) | **works** — `context-layers.tex`: `\definelayer`/`\setlayer`/`\setupbackgrounds[page][background=…]` compiled with Hebrew |
| grid typesetting (lines on a baseline grid) | **works with limits** — Ksav measures a grid in the prelude; `par.line` works with Hebrew | **not probed** (grid is a Typst/ConTeXt strength; LaTeX `grid` package absent) | **works** — `context-columnsets.tex` with `\setuplayout[grid=yes]`; earlier spike `verify/grid.tex` also compiles |
| bigfoot / manyfoot | **no** (no such packages) | **no in this TeX Live** — `latex-bigfoot-fails.tex` fails: `bigfoot.sty` is present but requires `manyfoot.sty`, and `latex-manyfoot-fails.tex` confirms `manyfoot.sty` is not in the Ksav TeX Live; the full-TeX-Live spike had bigfoot nesting work but RTL footnotes were narrower/misaligned in the spike | **no** |
| wrapped commentary around a block (`\parshape`) | **works with limits** — Ksav's `ברך`/grid measures a knee; no native hole-in-paragraph primitive | **works** — `latex-parshape.tex`: native `\parshape` compiles with Hebrew; `cutwin`/`shapepar` are absent from this TeX Live (`latex-cutwin-fails.tex`) | **works with limits** — `\starthanging` is already used for Ksav's knee/`ksav-env.tex`; `\parshape` itself is not probed here |

### Failures and RTL notes, stated plainly

- **LaTeX direct nested notes** fail (`\content already defined` inside
  `\footnote`); the emitter hoists them and that path compiles and prints all
  levels. Direct nested `\edtext` (critical note inside a critical footnote)
  compiles on pass 1 and fails on pass 2 with `\edtext outside numbered
  paragraph`; the emitter hoists it and that path compiles.
- **ConTeXt direct nested notes** compile but silently print only the outer
  note: the inner text is gone (RTL Hebrew probe). Hoisting with the note class
  in the reference (`\note[ksavnoteB][ref]`) fixes it; the old emitted form
  `\note[ref]` resolved to the footnote class and printed `??`/the wrong mark.
- **bigfoot/manyfoot** cannot be loaded in the Ksav TeX Live: `manyfoot.sty`,
  `cutwin.sty`, `flowfram.sty`, `microtype.sty` are all absent (each probe
  fails on the package line).
- **RTL that works**: 7 LaTeX critical series, 3 ConTeXt note classes, ConTeXt
  column sets with `direction=reverse`, LaTeX reledpar (Hebrew original in the
  right column under RTL), Typst nested footnotes/line numbering/place.
- **RTL limits**: ConTeXt note streams work but are experimental; the full
  TeX Live spike reported bigfoot RTL footnotes narrower than the text block
  and RTL symbol overflow past 9; in this minimal TeX Live bigfoot does not
  load at all. `\parshape` is accepted by LuaTeX with Hebrew but the probe is
  only a compile, not a visual proof of the window text placement.

## 3. What changed in the engine side

Commits on `work/ds9-engines` (newest first):

| Commit | What |
|---|---|
| `test(engines): the survey's small Hebrew probes, compiled` (`79b41656`) | Adds `spike/backends/survey/` with all probe sources and `run.sh`; no build outputs. |
| `fix(engine): ConTeXt pairs parallel texts chunk by chunk, and keeps a lone chunk` (`7678a9a7`) | `model/context.rs` `parallel`/`parallel_chunk` emits one `\startksavpair`/`\ksavpair`/`\stopksavpair` per paired chunk, writes anchors on both sides, keeps a chunk only one side has; `capability.rs` sentence names the cross-page limit; `tests/parallel.rs` adds Context chunk/lone-chunk tests, a Context build test, and a reledpar lone-chunk check. |
| `fix(engine): notes on notes keep their series in all three writers` (`926a19fa`) | `model/mod.rs` adds `Note::tier` and `tier_channel_name`; `model/vocab.rs` types `#הערה_א…ז`, `#הערה_על_הערה`, `#הערה_בדרגה`, `#הערה_זרם`, `#הערת_תוכן`, `#הערת_מקור` as `Note` variants; `model/lower.rs` lowers them; `model/typst.rs` writes a bare tier back as `#הערה_בדרגה(n)` and a channel note as `#הערה(ערוץ: …)`; `model/channels.rs` collects undeclared/tier channels and gives each its own series letter (`implicit`) and `note_series`; `model/latex.rs` and `model/context.rs` use `note_series`; `model/context.rs` emits `\note[ksavnote<series>][ref]` (the class fix), so notes on notes of separate series print the right mark and text at every depth. Tests added in `tests/model.rs`, `tests/latex.rs`, `tests/context.rs`, `tests/capability.rs`; context golden fixture updated for the new inner-mark spelling. |

Emission is still through `Tex`/`Out` only (no new escaping code; the #329
writer's `model/tex.rs` is untouched). The LaTeX writer change is one line
(`note_series`); the new channel/series logic lives in `channels.rs`, and the
new ConTeXt parallel logic in two small functions in `context.rs`.

### New `.ksav` syntax and choices the owner may change

**No new `.ksav` syntax was added.** The implementation types existing
spellings (`#הערה_ב` etc.) and extends existing `#מקביל` emission. Choices
that could be changed:

1. **Separate series for undeclared channels**: `#הערה(ערוץ: "מקורות")` with
   no `#ערוץ("מקורות", …)` now gets its own LaTeX/ConTeXt series (letter after
   declared ones) instead of being folded into A. This matches Typst's
   "channel nobody declared is its own region" and prevents two streams sharing
   a counter; if a writer expected an undeclared channel to be the default
   series, this is a behaviour change.
2. **Built-in tiers as separate series**: `#הערה_ב`/`#הערה_ג` now get their
   own TeX series (and their own counter) rather than sharing A; Typst keeps
   its default one-footnote-counter behaviour unless the channel sets
   `מספור`. The owner may prefer one shared counter on TeX too, or asking Typst
   to separate by default.
3. **Tier spelling canonicalisation**: `#הערה_על_הערה[...]` lowers to a note
   with `tier: 2` and is written back by Typst as `#הערה_בדרגה(2)[...]`
   (`הערה_על_הערה` is defined as exactly that in the prelude);
   `#הערה_א`/`#הערה_ב` are written back as `#הערה(ערוץ: "הערה_ב")` etc. Pages
   are unchanged, but the written body is canonical rather than
   letter-for-letter.
4. **ConTeXt parallel approximation**: one `\defineparagraphs` pair per paired
   chunk (rather than one global pair) was chosen so reledpar's chunk
   boundaries at least start together; a chunk taller than a page is not
   carried in step. The owner may prefer the global pair (cheaper, no
   page-start guarantee) or a columns/page-stream implementation later.

## 4. What is unbuilt / unrun

- **No Cargo command was run at all** (writer-only rule): the Rust edits are
  written and `rustfmt`-formatted, but not compiled, type-checked, linted or
  tested. The new/updated Rust tests are therefore **unrun**:
  `the_tier_and_stream_spellings_are_notes`,
  `a_note_on_a_note_of_its_own_series_is_kept_in_order`,
  `an_undeclared_channel_is_a_series_of_its_own` (LaTeX build),
  `a_note_on_a_note_of_its_own_series_keeps_its_class` (Context build),
  `the_note_tier_spellings_are_printable_everywhere`, and the Context
  parallel/lone-chunk tests (including `a_parallel_document_builds_with_context`).
- **What was verified by hand**: the TeX probe files in
  `spike/backends/survey/` compiled (see §2); the emitted LaTeX fragment
  `\footnoteA{אב\footnoteBmark{}}\footnoteBtext{בן\footnoteCmark{}}\footnoteCtext{גד}`
  compiled three passes with `ksav.sty` and `ksav-sandbox.lua` and printed all
  texts; the emitted Context fragment
  `\ksavnoteA{אב\note[ksavnoteB][ksavinner1]}…` compiled with the note classes
  and printed all texts. The Rust binaries themselves were not rebuilt.
- `cargo fmt` was not run; `rustfmt --edition 2021` was run on every edited
  `.rs` file and exited 0. No clippy/check gate was run.

## 5. UI needed (no screen or button changes made here)

- The compatibility report already evaluates `capability::Report`; for a
  document using `#מקביל` it should show the existing one-line approximation
  for Typst and ConTeXt ("side by side … no chunk synchronisation") beside the
  engine choice, and label LaTeX native. The engine switcher should keep that
  sentence visible before a switch, as `BACKENDS.md` §2 asks.
- Completion/palette should treat `#הערה_א`…`#הערה_ז`, `#הערה_על_הערה`,
  `#הערה_בדרגה`, `#הערה_זרם` as supported on all three engines now (the
  capability table reports them native), not greyed as "no LaTeX/ConTeXt body".
- If the owner wants a warning for the default numbering difference in choice
  (2) above, it belongs in the same capability report as an `Approximate` row
  for a note in a tier/channel on Typst ("one footnote counter unless the
  channel sets מספור; LaTeX/ConTeXt give each series its own counter"); no UI
  change was made for it because the table currently calls notes native and
  the template fence requires Typst clean.
- No new palette/toolbar commands are needed: the tier and stream spellings
  were already registered in `commands.rs`.
