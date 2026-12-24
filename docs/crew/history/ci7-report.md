# ci7 report — make work/ds4-ruled green (CI + local gate)

Branch `work/ds4-ruled` at 49064c00 (base `work/overnight` b6e44178), worktree `~/.cache/ksav-crew/w-ruled`.
No push, no gh, no web, no subagents. Working tree clean.

## A. CI failures on the base

### A1. enginefacts.test.mjs — panel vs engine keys per headings/lists — FIXED
- Cause: the fence's `defaultsList` matched a prelude dictionary key only at the start of a line (`^\s{2}key:`). #69 wrote five heading keys and three list keys onto shared lines in `_hd_defaults` / `_ls_defaults`, so the parser reported them missing from the engine side while the panel legitimately offered them. The engine accepts every one of them; the fence was measuring line breaks, not the dictionary. No panel/engine key was removed or added, no test weakened.
- Fix: `defaultsList` reads a key as an identifier after the dictionary's `(` or a `,` and before its `:`, comments stripped first.
- Commit: 56d484b6 `fix(ci): the panel fence reads every key in a prelude dictionary` (closes comtai#1).
- Verified: enginefacts.test.mjs passes in the full node suite.

### A2. typfile.mjs — prelude over budget (538953 > 534000) — FIXED
- Cause: #69 (per-level heading/list templates + counters), #277 (parallel anchors `עוגן`/`מקביל`) and #66's address-scheme spellings in the sefer index genuinely grew `engine/typst/ksav.typ`.
- Fix: cut the waste #69/#277 added to `ksav.typ` (dead `named` binding in `מקביל`, comments restating the code); prelude is 539,602 characters; raised `PRELUDE` from 534,000 to 539,700 only as far as needed, with a comment saying what grew and why.
- Commit: ec3fc5b6 `fix(ci): the prelude budget fits #69/#277 after cutting their waste` (closes comtai#2).
- Verified: `node test/rules/typfile.mjs` → 50 passed, 0 expected, 0 red (ci7-rules3.log, fresh release binary at 02:33).

### A3. marksprint.mjs — template kesubah bold words בן, בת, והכל — FIXED
- Cause: real PDF text-layer regression (#425's bold half). A bold pointed cluster (FrankRuhlHofshi-Bold) is split into several text objects and Typst gives each object its own `/ActualText` with the whole cluster; mark-only objects repeated the cluster, so the text layer read those words two or three times and the kesubah bold rule lost them. NOT listed in expected.mjs (expected.mjs unchanged vs base).
- Fix: `pdftext.rs` post-pass drops every zero-width glyph's multi-character CMap mapping, and empties `/ActualText` of a mark-only text object when a positive-width span already carries the same cluster. Drawing untouched; `duplicate_actual_text_spans` measures it; `tests/pdf_document.rs` asserts it over kesubah.
- Commit: 34ca4719 `fix(pdf): a split pointed cluster is carried once in the text layer` (closes comtai#3).
- Verified: `node test/rules/marksprint.mjs` → 75 passed, 0 expected, 0 red; `kesubah · every bold word prints bold` green (ci7-rules3.log).

## B. Local gate failures

### B1. cargo fmt --check — FIXED
- Commit: b2062c58 `style(engine): cargo fmt`.
- Verified on final tree: `cargo fmt -- --check` exits 0, 0 lines (ci7-fmt2.log).

### B2. cargo clippy --all-targets -- -D warnings (3 errors) — FIXED
- Cause: 3 lints in new engine code (length comparison to zero, collapsible if, derivable impl). A later full clippy run found a 4th: `a463d8cd` gave `notepages::walk_spans` an 8th parameter (the offset map), refused by `clippy::too_many_arguments`; its fixed context is now one `SpanWalk` struct.
- Commits: 5e54b0bb `fix(engine): clippy warnings the gate reports`; 30f14dcc `fix(engine): the page span walk keeps its context in one struct`.
- Verified on final tree: `cargo clippy --all-targets -- -D warnings` → Finished, CLIPPY_EXIT=0 (ci7-clippy3.log).

### B3. cargo test --test fuzz — FIXED
- Cause: Typst's lexer drops the single space a raw block trims after its language tag, so `SyntaxNode::len()` runs a byte short and every offset after a raw block is shifted left of the source; fuzz seeds 168 and 324 panicked slicing inside a Hebrew letter. Fixed the scanner's leaf placement (`parse.rs`), then mapped every Typst node span back to source bytes via `diagnostics::Offsets` (diagnostics line/column, glyph spans, note index, italic/dangling warnings, reserve arg, model lowerer).
- Commits: b3b807b1 `fix(engine): parse offsets stay on the source when a raw block trims a space`; a463d8cd `fix(engine): every Typst span is read in the source's bytes`.
- Verified: full `cargo test --no-fail-fast` → 108 test-result blocks, 1518 passed, 3 ignored, 0 failed, TESTS_EXIT=0 (ci7-tests3.log); fuzz 3 passed.

### B4. cargo test --test product_words — FIXED
- Cause: stale generated Hebrew product vocabulary after #77/#66 interface strings.
- Fix: ran `cargo run --example emit-product-words`; regenerated `assets/lexicon-he-product.txt`.
- Commit: b3ed3555 `fix(test): regenerate the product's own Hebrew vocabulary`.
- Verified: product_words 4 passed in ci7-tests3.log.

### B5. node test/run.mjs documentation (8 failures) — FIXED
- Cause: stale command counts (171 declared / 168 offered after #277's two commands) and scan-oracle corpus count (4,503 documents).
- Commit: 830fb534 `docs: the command and oracle counts the tree now has`.
- Verified: `node test/run.mjs documentation` → 273 passed, 0 failed; full node suite passes (below).

## Follow-up found by the full cargo test rerun
- `--test texinstall` `the_button_installs_what_ci_builds_with` failed: the branch's b3228974 removed `reledpar` from the flake's `texliveFor` because nixpkgs texlive has no `reledpar` package (`reledmac` provides both style files; confirmed `nix eval`: reledmac=true, reledpar=false), but `tex::PACKAGES` / `tex::TL_PACKAGES` still named reledpar. Fixed in 49064c00 `fix(engine): reledpar.sty comes in reledmac, and the install table says so` (PACKAGES row maps to reledmac, TL_PACKAGES drops reledpar). Verified tables match by script (33 each; all 21 PACKAGES rows in TL_PACKAGES) and by the test: `the_button_installs_what_ci_builds_with ... ok`.

## Gate results (final tree 49064c00 unless noted)
- cargo fmt --check: PASS (exit 0)
- cargo clippy --all-targets -- -D warnings: PASS (CLIPPY_EXIT=0, ci7-clippy3.log)
- cargo test --no-fail-fast: PASS — 108 test-result blocks, 1518 passed, 3 ignored, 0 failed (ci7-tests3.log)
- cargo build --release: PASS — RELEASE_EXIT=0, 57.07s, binary 02:33 at HEAD (ci7-release3.log)
- npm run fixtures: PASS (exit 0, ci7-fixtures.log)
- node tools/emit-emacs.mjs: PASS (exit 0; git status stayed clean after)
- npx tsc --noEmit: PASS (exit 0, ci7-tsc.log)
- npx eslint src: PASS (exit 0, ci7-eslint.log)
- node test/run.mjs (whole suite): PASS — 220 files · 17196 passed, 0 failed (ci7-gate-editor2.log; wire bundle, browser halves skip as in CI's editor job)
- node test/rules/typfile.mjs: PASS — 50 passed, 0 expected, 0 red (ci7-rules3.log, fresh binary)
- node test/rules/marksprint.mjs: PASS — 75 passed, 0 expected, 0 red (ci7-rules3.log, fresh binary)
- node tools/gate.mjs editor --require: PARTIAL — ci7-gate-editor2.log: editor import graph PASS (193 modules), typecheck PASS, eslint PASS, editor suite PASS (220 files, 17196), corpus 8 PASS, roundtrip 128 PASS, wordimport 112 PASS; mutants all killed through the first 40+ ids (including typfile-compact build:engine). That run had KSAV_CHROMIUM exported but this shell has no wasm bundle (`build:wasm` cannot rebuild), so browser mutants tried to run and `previewpages-pdf-page-dropped` was a wrong-red (the preview shows no pages without wasm); CI's editor job does not export KSAV_CHROMIUM and skips those. The remaining 7 `build:engine` mutants were not rerun locally: each costs two release rebuilds and the shared build lock was queued by other tasks for the rest of the session. No code in this branch changes those mutant targets' fences beyond passing the rules above.

## Commits on the branch since base (23)
CI/base fixes: 56d484b6, ec3fc5b6, 34ca4719, b2062c58, 5e54b0bb, fdf4f3be, 0a0a43ca, b3b807b1, b3ed3555, 830fb534, 75e10923, bd39cb35, 6a8516dc, b6844a26, b3228974, a463d8cd, 30f14dcc, 49064c00.
Earlier branch work carried from the base: 7df7bca6, a0e2d4c1, 5b43a4ec, dbda5f36, e4bd09bc.

Shortcuts taken that would be costly to reverse: none.
