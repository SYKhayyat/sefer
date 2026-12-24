# shemos2 — #44 print/export cleaning report

Branch: `work/shemos2` in `~/.cache/ksav-crew/w-shemos2`.

## What was already on the branch

Checked `git log --grep '#44'`: the branch already carried the feature skeleton from four
commits:

- `d36b033a` — nikud/taamim stripping on export, engine `print::clean`, wire/config fields,
  `exports.ts` options, and the export tests.
- `ac0e5397` — mark classification delegated to `girsa-hebrew` (`is_mark`).
- `31c111c0` — first shemos replacement pass (the legacy `he`/`yod` style).
- `a4adfc26` — the owner's five named rules (`havayah`, `adnus`, `elokim`, `shakai`,
  `tzevakos`), the writer's literal replace table, config parsing/refusals, app data-layer
  `ShemosRules`, and tests (written but not compiled then).

The ready-made rule set is the five built-in rules with their default replacements; all are
off by default and can be switched on individually through `shemos` in the compile/config
request. Export routes pass the per-export choices through `exports.ts` `exportConfig`:
PDF/print, HTML (including page-image fallback), Word `.docx`, ODT, EPUB and non-Typst PDF
builds all receive them. Source exports (`.typ`, LaTeX source, Markdown/Org/plain text) go
through the source path without `exportConfig` and do not.

## What I fixed (one commit each, each with a test)

1. `9f0f753c` — **Pointing is read before marks are stripped.** Built-in name rules use
   pointing to tell a sacred name from an ordinary word (`אֲדֹנִי` "my lord" vs `אֲדֹנָי`).
   `clean` stripped nikud first, so when a writer asked for both cleaned print and shemos
   replacement, the pointing was gone before the rule decided and the secular reading printed
   as a name. Order is now: built-in rules on the pointed body → strip marks → writer's
   replace table. Test: `stripping_marks_does_not_turn_a_pointed_ordinary_word_into_a_name`.

2. `389a0eb2` — **Every pointed secular reading is left alone.** The exceptions checked only
   one vowel each (hiriq under the nun of `אדני`, hiriq under the dalet of `שדי`), so pointed
   `אֲדֹנֵי` ("my lords") and `שֵׁדֵי` ("demons of") were replaced as names. The rules now
   ask whether the pointing matches the name (qamatz on the nun; patah on both stem letters of
   `שדי`), and leave any other pointed form alone. Unpointed words still follow the switched
   rule. Test: `every_pointed_secular_reading_of_the_names_is_left_alone`.

3. `3e1a073a` — **A pointed secular reading does not start a divine-name phrase.** `צבאות`
   prints as `צב׳` only after a divine name; the phrase detector looked at the consonant
   skeleton only, so pointed `אֲדֹנִי צבאות` would enable it. It now uses the same pointed
   test when recording the previous word. Test:
   `a_pointed_secular_reading_does_not_make_the_next_word_a_divine_phrase`.

## Verification

- `node test/run.mjs exports` in `ksav/app`: **149 passed, 0 failed** (run after the Rust
  edits; the Rust changes do not touch the TS tests).
- Rust: **not compiled** — the task forbids cargo/build. The new/changed Rust is in
  `ksav/engine/src/print.rs` only; it needs `cargo test --lib print` and
  `cargo test --test print_export` (plus a full `cargo clippy` gate) to be run by the next
  stage.
- Skipped gates: cargo test/clippy/fmt (forbidden here), full app suite (only the single
  exports test was run, as permitted).

## Open points / questions (no new controls added)

- **UI control for the five rules / replace table:** `appheader.ts` still renders only the
  legacy `shemos` select (`ה׳` / `י״י`) and the two strip checkboxes. The granular
  `ShemosRules` data layer works and is tested, but no control sets it. If a ready-made
  five-rule preset should be one switch, should the dialog show that preset plus individual
  rule toggles, or individual rules only? How should the replacement field be labelled so a
  writer is not invited to type the Name? These are UI questions for the owner.
- **Clipboard plain-text side:** `copyForWord`'s HTML flavor is cleaned (it goes through the
  engine with `exportConfig`), but the `text/plain` clipboard flavor is built from
  `runtime.docText()` via `inDialect`, so it stays pointed/as-written. It is not a printed
  page, but if paste targets that prefer plain text should also be clean, that route needs a
  decision (and an engine clean-text service or equivalent).
- **Judgement call already reported in code/tests:** the `elokim` rule replaces the form in
  `אלהים אחרים` ("other gods") because it matches by letters; this is the existing deliberate
  judgement call, not changed here.
