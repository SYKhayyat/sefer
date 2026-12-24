# kdeeph — Issue #484, headings part

Done on `work/kdeeph`, commit `1665768d`.

## What changed

Nesting is now unlimited in the model, the editors and every writer. No path refuses, clamps or flattens a heading past nine (or past six).

- **Engine heading services** (`ksav/engine/src/docmodel.rs`): removed `MAX_LEVEL`. `headingedit` parses any level, `set-level`/`make` clamp only the lower bound to 1, `promote`/`demote` and `can demote` have no ceiling, `level-under` returns `level + 1` at any depth, and `headingedit headings` reports the real level. `outline` already reports parsed levels.
- **Linked / transferred headings** (`ksav/engine/src/linked.rs`): removed the level cap on `shift`, `clamp_level` and `heading_call`; level 12 shifted or level 30 copied stays at its true depth.
- **Typst prelude** (`ksav/engine/typst/ksav.typ`): `_hd_set` grows its per-level tuple to the level asked for instead of stopping at 9; `#כותרת(רמה: N)` is clamped only below at 1. The shipped `_hd_levels = 9` remains the width of the menus/shipped ramps, not a ceiling.
- **LaTeX** (`ksav/engine/src/model/latex.rs`, `heading.rs`, `ksav.sty`): levels 1–6 keep `\section`…`\subsubparagraph`; deeper levels emit `\ksavdeepheading{<level>}{…}` with their own computed look, and the macro styles the heading at that look without relying on a finite LaTeX command list.
- **ConTeXt** (`ksav/engine/src/model/context.rs`, `ksav-env.tex`): same split — six named heads, then `\ksavdeepheading{<level>}{…}` with its own look.
- **DOCX** (`model/docx.rs`, `docx.rs`): export defines `HeadingN` styles up to the deepest heading in the document (ramp continues at 0.95em with italic past six) and writes headings unclamped; Word import reads `heading N`, `outlineLvl` (except body-text 9) and `HeadingN` style ids at any depth.
- **ODT** (`model/odt.rs`): defines `Heading_20_N` styles up to the deepest heading and writes `text:outline-level` without clamping.
- **EPUB** (`model/epub.rs`): HTML stops at `h6`, so levels past six emit `<div class="hN" role="heading" aria-level="N">` with matching CSS instead of flattening to `h6`.
- **Markdown export** (`docformat.rs`): no longer clamps the `#` run to six.
- **App** (`ribbon.ts`, `spans.ts`, `headings.ts`, i18n): the paragraph-style number box accepts any whole number ≥ 1 (no `max=9`, validation only refuses below 1 and says "1 or deeper"). Dropdowns, level buttons, fold actions and styles-panel level list still enumerate the first nine, as allowed.

## Tests written (unrun — writing-only task)

- `ksav/engine/tests/headings.rs`: depth 10, 12 and 30 in the layout/contents and in `headingedit` (`headings`, outline, promote, demote, level-under, can demote, set-level).
- `ksav/engine/src/linked.rs`: transferred heading at level 12 shifted to 13, and level 30 copied at 30.
- `ksav/engine/tests/latex.rs` and `ksav/engine/tests/context.rs`: deep heading emission at 10, 12, 30; updated the level-7 expectation to `\ksavdeepheading`.
- `ksav/engine/src/model/docx.rs`, `odt.rs`, `epub.rs`: package tests at depths 10/12/30; `ksav/engine/src/docx.rs`: import of `heading 10`/`Heading 30` and outline level 29 → 30.
- `ksav/app/test/spans.test.mjs`: scanner reads `#כותרת(רמה: 10/12/30)`.
- `ksav/app/test/rules/editrules.mjs`: depth-30 demote → 31, level-under → 31, depth-12 heading reported at 12.

No cargo, tsc, npm test or other build/gate was run, per the task. `rustfmt` was run on the changed Rust files.

## UI still needed (for the one design pass; not added here)

1. The paragraph-style **dropdown and heading-level buttons** list only the first nine levels; they should eventually offer a way to pick or show the current deeper level (the number box now reaches it, but a caret in a level-12 heading shows a dropdown value absent from its list).
2. The **styles panel** "one level" chooser lists only levels 1–9 and its "edit this one" action on a deeper heading has no row for it. Per-level styles for deeper levels can already be written as tuples, but there is no surface for picking level 10+.
3. **Fold-to-level** actions and menus only list depth 1–9.
4. The editor's syntactic class map (`ksav-lang.ts`) groups all levels ≥ 3 under `pm-h3`; that is a visual weight for the editor and could later use deeper classes if wanted.
5. The outline / fold controls should be checked against a level-10+ caret (engine now reports the true level) and the heading number box should show the existing deeper level when the caret lands on one.
