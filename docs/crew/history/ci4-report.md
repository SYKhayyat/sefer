# CI 4 — commit 8c021dfe (branch work/overnight)

## What failed, why, and the fix

1. **engine tests — doctest `src/model/tex.rs:341`**
   - Failed: the `tex!` doc block was compiled as a doctest from outside the crate, so `tex!` (a private macro) and `decl`/`latex` were not in scope.
   - Fix: marked the illustrative block `ignore` with a note that it is a sketch of a private writer macro, and pointed at the module's existing unit test that actually exercises `tex!`. `cargo test --doc` now passes (1 ignored).

2. **engine tests / browser suite — `prohibitions.test.mjs` (2 failures)**
   - `nothing builds a Typst string literal by hand` flagged `ksav/engine/tests/tex_escaping.rs`, which built a string payload with `.replace('\\', "\\\\").replace('"', '\\"')`.
   - `a value out of a document never reaches a Typst content block unescaped (issue 50)` flagged `ksav/engine/src/noteindex.rs`, where a `#[cfg(test)]` fixture used `format!("פסקה {i} עם #הערה[הערה מספר {i}] …")`.
   - Fix: the test now calls the engine's single escaper, `ksav_engine::escape::in_a_string(payload)`, instead of hand-building a literal; the noteindex fixture appends the number as plain text rather than interpolating it into a Typst content block. The prohibition allow-lists were not touched. `tex_escaping` (3 tests) and the noteindex walk test pass; `prohibitions.test` is 106/106.

3. **Emacs package tests + `emacs.test.mjs` — service `words` had no Emacs door and was not named in the Emacs README**
   - Failed: `ksav-every-service-has-a-door`, `every service the engine answers has a door in Emacs`, `every service is named in the README` after `words` (#373) joined the registry.
   - Fix: added `ksav-words` and the interactive `M-x ksav-count-words` in `ksav-engine.el` (asks `/words` and reports the printed words/characters without carrying a second parser); documented `words` in `editors/emacs/README.md` and corrected the service count there from 22 to 24. `emacs.test.mjs` is 146/146; the Emacs gate (byte-compile, offline 71 tests, and live 71 tests against the rebuilt release engine) is green.

4. **latex job — `minigui` words row red**
   - Failed: `tools/minigui/index.html` tested `typeof words.plain === "string"`, but the new `/words` service answers `{words: string}`, so the row showed the raw source and failed.
   - Fix: the page now checks `words.words`. `node test/rules/minigui.mjs` is green: 9 passed, 3 expected (#442 missing `/direction` and `/format`), 0 red.

5. **browser suite / mutants — three stale fences**
   - `boundary-debt-without-service` was OUT OF DATE: it targeted `file: "plaintext", service: null`, but `plaintext` now has `service: "words"`. Aimed it at changing that real service to `null`, so the no-service ratchet is what goes red. Verified `node test/mutants.mjs boundary-debt-without-service` kills it.
   - `drawn-note-drawn-raw` was OUT OF DATE: the guard line changed when `touchedAt` was removed from `drawStretch`. Aimed the mutation at the current guard `if (!opened(...) && !around.typing(...))`. Verified `node test/mutants.mjs drawn-note-drawn-raw` kills it with the browser.
   - `owners-service-the-engine-lacks` was red from the right file but matched the wrong row id in its `red` regex. Updated the regex to the mutated row (`whether a word is one the lexicon knows · the core answers it`). Verified the mutant is killed.

## Gates run
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `npx tsc --noEmit`, `npx eslint src`: all clean.
- `cargo test --doc`, `cargo test --test tex_escaping`, `cargo test --lib noteindex::tests::an_edit_walks_the_block_it_touched_not_the_document`: pass.
- `KSAV_BLESS=1 cargo test --test facts`, `npm run fixtures`, `node tools/emit-emacs.mjs`: run; no generated diff.
- `node test/run.mjs emacs.test`, `node test/run.mjs prohibitions.test`, `node test/run.mjs boundary.test`, `node test/rules/owners.mjs`, `node test/rules/minigui.mjs`, Emacs gate: pass.
- Full suite was not run, per instructions.

## Left
Nothing known red from these logs.
