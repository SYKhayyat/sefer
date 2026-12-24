# CI 5 — commit 8fa6b05d (branch work/overnight)

## What failed, why, and the fix

1. **engine compile — `src/model/context.rs:461` and `src/model/latex.rs:467` (`error[E0599]`, also stopped clippy)**
   - Failed: `#370` added the unknown-heading-knob refusal with `write!(self.out, "\\ksavrefused{{{}}}{{{}}}", …)`. `model::tex::Out` (from `#329`) deliberately implements neither `fmt::Write` nor `write_fmt`, so the crate did not compile at all — which is also why clippy never reported anything in the log.
   - Fix: both sites now build the refusal with the escaped `tex!` writer and `self.put(&tex![…])`, exactly like `refused` in the same file. `text(&name)` and the message go through the escaper; the braces and macro name are `'static` literals. No fence touched. `3729b3f6`.

2. **`prohibitions.test.mjs` — "nothing writes the Hebrew mark block out by hand" (`ksav/engine/src/print.rs`, `ksav/engine/tests/print_export.rs`)**
   - Failed: the `#44` print export hand-wrote the mark block in both files (`'\u{0591}'..='\u{05AF}'` and the list of point ranges), a sixth copy of the table the rule exists against.
   - Fix: `print::is_taamim` and `print::is_nikud` are now derived from `girsa_hebrew::is_mark` (the crate remains the authority for what is a mark and for the four word separators inside the block) split at the one Unicode boundary `U+05B0` (HEBREW POINT SHEVA, the block's first point). The predicates are `pub` and `tests/print_export.rs` uses them instead of its own copy. A new test in `tests/one_want.rs` (an allowed owner of the range, the sweep's oracle) asserts across `U+0591..=U+05C7` that `is_taamim + is_nikud == girsa_hebrew::is_mark`, so the split is a partition of the crate's answer and can never drift. The allow-list was not extended. `ac0e5397`.

3. **`modulesurface.test.mjs` — `printed.ts:printedPages` dead, `PRINTED_DEBOUNCE_MS` / `buildPrinted` own-file-only**
   - Failed: `printedPages` was exported and read by nothing; `PRINTED_DEBOUNCE_MS` and `buildPrinted` were `export`ed but read only inside `src/printed.ts` (no test names them).
   - Fix: deleted the dead `printedPages`; dropped `export` from `PRINTED_DEBOUNCE_MS` and `buildPrinted`. `hasPrintedPane` and `pageHash` stay exported — the tests read them. `4ed66e23`.

4. **`asyncaction.test.mjs` — bare `void buildPrinted(` unaccounted for**
   - Failed: the debounce timer in `schedulePrintedBuild` started the build with a bare `void`.
   - Fix: it now starts through the approved wrapper, `voidAction("general", () => buildPrinted())` — the same form `main.ts` uses for the sibling `fillEmittedPanes` — so a failure after the awaited build is reported instead of an unhandled rejection. No INVENTORY entry needed. `4ed66e23`.

5. **clippy (previously hidden behind the compile error) — `src/print.rs:63`, `clippy::nonminimal_bool`**
   - Failed: `!(a && b) && !(c && d)` in `clean`'s filter, from `#44`, which clippy had never reached.
   - Fix: the De Morgan form clippy suggests, `!((cfg.strip_taamim && is_taamim(*c)) || (cfg.strip_nikud && is_nikud(*c)))` — identical meaning. Included in `ac0e5397`.

## Gates run
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `npx tsc --noEmit`, `npx eslint src`: clean.
- `cargo test --test print_export`, `--test one_want`, `--test headings`, `--test facts`, `--test build`, `--doc`: all pass (the doc block in `model/tex.rs` remains ignored as before).
- `KSAV_BLESS=1 cargo test --test facts` (12 passed), then `npm run fixtures` and `node tools/emit-emacs.mjs`: no generated diff.
- `node test/run.mjs prohibitions`, `modulesurface`, `asyncaction`, `printed`, `windowmenu`, `revealclick`, `exports`: all pass (106 / 5 / 41 / 21 / 9 / 2 / 108).
- Full suite was not run, per instructions.

## Left
Nothing known red from these logs.
