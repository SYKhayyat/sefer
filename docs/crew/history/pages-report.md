# Pages task — Ksav #65 and #43 (engine side, per-engine truth)

Worktree `~/.cache/ksav-crew/w-pages`, branch `work/ds8-pages`.
Restart note: the tree was clean at the start (no uncommitted work, no earlier
commit from this task), so both commits below are new.

| commit | issue |
|---|---|
| `149c3d98` | #65 — a knee whose neighbour is a central block |
| `d4fd2802` | #43 — top/bottom body streams as half-page documents, merged page-aligned |

Nothing was built, tested, linted or typechecked: the task is writer-only
(`cargo build/check/clippy/test`, `npm test`, `tsc` were not run). `cargo fmt`
was run on `ksav/engine`. **The tests are written and unrun**; the TeX written
in #65 (one key and one refusal in `ksav.sty`) is likewise uncompiled.

---

## What existed before this task

`git log --grep '#65'` and `BACKENDS.md` step 6d:

- `007fb053` (2026-08-21) built **`ברך`** — a *knee*, one neighbour at the
  reading side's far edge with the text beside it and on at full width under
  it — measured on Typst with `_ct_fit`. Same wave built the region grid whose
  `טורים` row plans with `ריק: "דלג"` drop an empty column (the multi-row
  "Vilna" page).
- `3486ab32` (2026-11-30, BACKENDS step 6d) gave `ברך` a **LaTeX** body in
  `ksav.sty` with wrapfig; `wrapfig` joined `tex::PACKAGES` and the flake.
- `68a596f9` (2026-12-22, #280) gave `ברך` a **ConTeXt** body in
  `ksav-env.tex` with `\starthanging`.
- BACKENDS.md itself said what was unfinished: *"A central block with text on
  both sides (Vilna) is still `\parshape` work for later."*
- #43 had nothing in the engine. #79 had already built the sheet cut **one**
  way (`bodystream.rs`: a `מיקום: "גוף"` channel with a `רוחב` is a band beside
  the text, laid out as its own document and composited page by page).

The capability table had no feature for either: `#ברך` is a prelude `Call`
(`Feature::Command("ברך")` → native on all three engines, which was true only
of the edge knee), and a body stream was `Feature::Channel(Some(Body))` →
Typst native, LaTeX/ConTeXt `Approximate`.

---

## #65 — commentary wrapped around a central block (the Vilna wrap)

`ברך` gained one named argument: **`מיקום`** (already a `_en_params` word, so
`#knee(placement: …)` works in English; `center`/`centre` added to
`_en_values`). `"צד"` is the default and is byte-for-byte the old behaviour.

- `"מרכז"`: the neighbour sits in the **middle**, the text runs down both
  sides of it and on at full width below — the Vilna daf. `רוחב` names the
  side column in both placements (one of them at the edge, each of them in the
  middle) and the neighbour gets the measure left over. Typst makes **two
  measured cuts**: `_ct_fit` down the reading side's near column, `_ct_fit`
  again on what is left for the far column, the remainder at `width: 100%`.
  A `רוחב`/`מרווח` that leaves the neighbour no width panics with a bilingual
  sentence instead of laying out overfull.
- The capability table gained **`Feature::CentralKnee`**, reported for a
  `#ברך` call whose `מיקום` names the centre (`capability::setting_feature`,
  the one place a *named setting* changes what an engine can do). The report
  and `ksav report --engine` now answer it.

### Plainly, per engine — #65

| | edge knee (`מיקום: "צד"`, default) | central knee (`מיקום: "מרכז"`) | region grid rows (`טורים` row plan, `ריק: "דלג"`) |
|---|---|---|---|
| **Typst** | sets it (`_ct_fit`, glyph-exact) | **sets it** — two measured cuts, text both sides, tail at full width | sets it (built earlier) |
| **LaTeX** | sets it — `ksav.sty`, wrapfig | **cannot**: refused (`\ksavrefused` + report). wrapfig places the neighbour at one edge. The verified route is cutwin's `\opencutcenter` (spike §3); cutwin is not in `ksav.sty`, `tex::PACKAGES`, `TL_PACKAGES` or the flake | not set as a frame: a region is approximated (its notes are collected and printed where it is shown) |
| **ConTeXt** | sets it — `ksav-env.tex`, `\starthanging` | **cannot**: refused + report. `\starthanging` is one-sided; its verified middle-span route (three-column column set, `direction=reverse`, neighbour in the middle column) is a page of columns, not a knee — nothing carries on full width under the neighbour | same approximation as LaTeX |

`ksav.sty` now takes `מיקום` as a key (so `מיקום={צד}` is not an unknown key)
and refuses `מיקום={מרכז}` inside the package with `\ksavrefused`, so a
hand-written `\ksavcall{ברך}[מיקום={מרכז}]` in a `#לטך` block fails loudly
rather than printing the edge knee under the wrong name. `ksav-env.tex` was
left alone: the emitter refuses the call before ConTeXt sees it.

Not done (deliberately, and stated in BACKENDS.md): the LaTeX central knee via
cutwin. It would need a new TeX package in `ksav.sty` + `tex::PACKAGES` +
`TL_PACKAGES` + `flake.nix` and untestable TeX (no TeX on PATH here, cutwin not
installed); refusing is the honest half rather than shipping an unverified body.

---

## #43 — top/bottom independent streams, two half-page documents, page-aligned

Expressed with the vocabulary that already exists — no new command and no new
value name (the owner's naming rule): a channel placed `מיקום: "גוף"` with a
**`גובה`** (already a channel key) instead of a `רוחב` is a band **under** the
text. `bodystream.rs` now reads both keys and cuts the sheet one way:

- `Side::Beside` (`רוחב`) — unchanged: the #79 column beside the text.
- `Side::Below` (`גובה`, new `stack()`): `גובה` is a share of the writing
  height (or a length, same parser). The body is laid out on a page shorter by
  the bands; each band is laid out as its own document at its own height and
  the sheet's full width (top margin 0 — the edge toward the text — bottom
  margin the document's, the same reasoning as the side band's single margin);
  `composite()` places page *i* of the body above page *i* of each band in
  declaration order (first declared = directly under the text), direction is
  irrelevant vertically, and a band that outlasts the body keeps its pages.
  That is the issue's own sentence: two half-page documents merged
  page-aligned, `הערה` numbering unchanged because the band is the same source
  read a second time (`זרם_גוף`).
- Refusals: a band given **both** `רוחב` and `גובה`; one band beside the text
  with another under it; a band with no size (the message now names both keys,
  and still contains `רוחב` so the existing fence holds); bands taller than the
  text area; an unreadable height (quoted back).

### Plainly, per engine — #43

| | stream beside the text (`רוחב`, #79) | stream under/above the text (`גובה`, #43) |
|---|---|---|
| **Typst** | sets it — `bodystream` compositor, page *i* beside page *i* | **sets it** — `bodystream::stack`, page *i* of the body above page *i* of the band |
| **LaTeX** | cannot: reported approximate — the notes print at the page foot as a series of their own | cannot: same approximation (the `גובה` setting is also reported as not passed on). The recorded route is `flowfram` (BACKENDS §3), never tried |
| **ConTeXt** | cannot: same approximation | cannot: same approximation |

The capability row for `Placement::Body` was split out with a sentence naming
both shapes and both issues; the existing side-band tests and the LaTeX
placement test still hold (`Approximate`, unchanged verdict).

Honest limit: `ברך`'s central knee and a body band are set by **Typst only**.
The TeX engines say so in the report; they do not silently mis-print.

---

## What was written, and what was not run

Unrun tests (all compile-checked only by reading):

- `ksav/engine/tests/berech.rs` — `a_central_block_has_the_text_down_both_sides`
  (60 words once each; words on **both** sides of the neighbour on its first
  line; tail below it and wider than the neighbour),
  `the_edge_knee_has_no_text_on_the_far_side_of_its_neighbour`.
- `ksav/engine/tests/capability.rs` —
  `a_central_knee_is_typst_only` (Typst clean; LaTeX/ConTeXt report
  `CentralKnee` as refused; the English alias is the same request; the edge
  knee stays native on all three), `a_stream_in_the_page_body_is_typst_only`.
- `ksav/engine/tests/latex.rs` — `a_central_knee_is_refused_in_latex`,
  `ksav_sty_takes_the_knee_placement_and_refuses_the_centre`.
- `ksav/engine/tests/context.rs` — `a_central_knee_is_refused_in_context`.
- `ksav/engine/tests/stacked_streams.rs` (new) — band under the text on every
  page both appear; the band holds the top of its own half and continues;
  the composed sheet is the paper's height; a band that outlasts the body keeps
  its pages; LTR stacks the same way; the four refusals.

Also changed: `BACKENDS.md` (per-engine statement for #65 and a new bullet for
#43), `ksav/engine/src/model/{capability.rs,typst.rs,ksav.sty}`,
`ksav/engine/src/bodystream.rs`, `ksav/engine/typst/ksav.typ`.

Areas of the engine deliberately left out of the tests' reach:
`ksav/app/test/rules/typfile.mjs`'s `PRELUDE` guard was raised from 539,700 to
541,200 (comment: measured 541,069 after #43's comment rewrap, 541,084 in the
#65 commit). The numbers are counts of UTF-16 units of `ksav.typ` plus the
13,440-unit sefer index derived from the previous commit's own measurement,
because the index is generated in Rust and could not be run. A prelude comment
was rewrapped so that `enginefacts.test.mjs`'s regex scan of `#let _ch_own`
(a naive `[^)]*` capture of quoted strings) still reads the full key list: no
parentheses or double quotes were left inside that tuple's comment.

Files that assert the old state and were checked by reading, not by running:
`tests/latex.rs::every_channel_placement_is_printed_where_it_asks_or_reported_approximate`
(still Approximate for `Body`), `tests/body_streams.rs`'s "no width" refusal
(the new message still contains `רוחב`), `tests/facts.rs` (no command, no
vocabulary tuple and no public prelude binding changed, so `facts.gen.json`
and `engine.gen.ts` stay current).

---

## UI needed (no interface change was made here)

Collected for the one design pass:

1. **The knee's placement** in the Insert menu / palette: `#ברך` is not a
   registry command (it is prelude-only), so today it is typed by hand. If it
   gains a palette row, it needs a `מיקום` choice (`צד` / `מרכז`) beside
   `רוחב`, `גובה`, `מרווח` — and the choice should be greyed on a LaTeX or
   ConTeXt document with the refusal sentence the capability report already
   carries (`CHOICES` from `CommandSupport`), the same way other refused
   settings are greyed.
2. **A body stream's size knob** in the channel/region panel
   (`channels.ts` / `panelviews.ts`): `מיקום: "גוף"` currently offers `רוחב`;
   it should offer **`גובה`** as the other choice (a length or a share, like
   `רוחב`), with the label reading *above/below the text* rather than *beside
   it*. The English value table in `channels.ts` (`EN_VALUES`) needs the words
   for the two shapes if the panel writes them.
3. **The compatibility report** already lists both new refusals from the
   capability table (`ksav report --engine latex|context`); a document using
   `#ברך(…, מיקום: "מרכז")` should show the gap mark at that call, as other
   refused constructs do.
4. Nothing else: no new command name, no new panel, no keybinding.

---

## Left open

- LaTeX's central knee (cutwin) and any TeX top/bottom band (`flowfram`).
- `setting_feature` is one hard-coded `match` on `"ברך"`; a second command
  whose *setting value* changes what an engine can do should turn it into a
  table rather than adding an arm.

Shortcuts taken that would be costly to reverse: none.
