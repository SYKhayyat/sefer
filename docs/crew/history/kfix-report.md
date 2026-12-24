# kfix report — work/kint

## Rust tests

- **tests/berech.rs::a_central_block_has_the_text_down_both_sides** — cause: the test was written without being run (`149c3d98`); Typst splits `מילה001` into two `TextRun`s (stem and digits), so `r.text.contains("מילה001")` never matched and the test reported 0 words on either side. The layout itself was correct (probe shows three words each side). Change: **test only** — match the `מילה` stem runs and check the tail reaches past the neighbour on both sides (the old last-line width check demanded a two-word last line span the whole page). Commit `47ffdbc8`.
- **tests/context.rs::the_written_context_is_the_golden_file** — cause: `bdf2fa28` kept source shorthand punctuation (`--`, `...`) in the model, so ConTeXt wrote `--` (which the ksav font feature prints literally) instead of the en dash/ellipsis Typst prints. Change: **code** — `model::lower` reads `Shorthand::get()` (the printed character) again; golden file unchanged. Commit `2b5fc84e`.
- **tests/latex.rs::the_written_latex_is_the_golden_file** — same cause as the context golden (LaTeX emitted `-{}-` / `...` instead of `–` / `…`). Change: **code** (same lower.rs fix); golden file unchanged.
- **tests/model.rs (5 tests: a_prelude_command_is_a_call, text_is_written_back_as_the_characters_it_was, deep_notes…, generated_documents…, the_fixture…)** — cause: same shorthand change; the model's `Text` is documented as the characters that print, and keeping `--`/`-5` made the Typst writer escape them into literal hyphens, changing the page. Change: **code** (lower.rs), plus the three TeX assertions that had encoded the transient literal spelling (`tests/latex.rs`, `tests/parallel.rs`, `tests/context.rs`) were updated to the printed `–`. Commit `2b5fc84e`.
- **tests/product_words.rs::no_hebrew_word_the_product_writes_is_flagged** — cause: the custom page-size rows added `מותאם` to `i18n-he.ts` without regenerating the product layer. Change: **data** — added `מותאם` (and the entry count) to `assets/lexicon-he-product.txt`. Commit `c89169e8`.

## Node / app checks

- **generated files stale (src/engine.gen.ts)** — cause: merged engine facts were newer than the generated file. Change: regenerated with `node tools/emit-engine.mjs`; no hand edit. Commit `33e9f6c2`.
- **drawcost (11 failures) + several "drawing before" chain checks** — cause: `0c2fb417` added table spans to `touch`, and `redrawn` rejected any incremental redraw when a touch span lay outside the edited stretch, so every keystroke in a document with a table redrew the whole sefer. Change: **code** — only invalidate for a touch span whose selection overlap actually flipped (`ksav-lang.ts`). Commit `9a87634c`.
- **redrawindex threw `ReferenceError: document is not defined`** — cause: `0181de12` calls `refreshTabStrip()` from the note-index landing path, which now runs in the non-DOM test environment. Change: **code** — `refreshTabStrip` returns when there is no `document` (same guard as other UI modules). Commit `fe795bc3`.
- **runner.test.mjs::main.ts is still a file that assembles (1,518 > 1,500)** — cause: the `uatedit` merge added the local structure-key fallback to `main.ts`. Change: **code** — moved it to `editoracts.runStructureKey`; `main.ts` is 1,499 lines. Commit `fe795bc3` (and `9e321ed7` for de-exporting the now-internal helper).
- **redrawindex (5 failures after the throw was cleared)** — cause: `9b694204` now names the document in every derived pane, while the expectations still omitted `doc`. Change: **test only** — expected scopes include their document id. Commit `2469f69d`.
- **asyncaction.test.mjs::every bare `void f(` accounted for** — cause: new `src/editoracts.ts:resolve` call is guarded by `.catch(console.warn)` but absent from INVENTORY. Change: **test only** — recorded in INVENTORY with its reason. Commit `2469f69d`.
- **boundary.test.mjs::no more than 75 modules import the grammar** — cause: `structure.ts` (local list split) and `docswitch.ts` (note-index landing wiring) newly import grammar modules after the merge. Change: **test only** — raised READERS to 76 with the explanation. Commit `2469f69d`.
- **chrome.test.mjs::click outside an anchored menu** — cause: the 300-character regex window was shorter than the comment added by `27c3e898`; `closeOnOutsideClick` is still in the click listener. Change: **test only** — widened the window. Commit `2469f69d`.
- **documentation.test.mjs (4 failures)** — cause: gate check count moved after the merge. Change: **docs** — ran `node tools/doc-counts.mjs --write` and updated HANDOFF.md's matching line. Commit `5b97e484`.
- **indexmirror.test.mjs::and the next change starts over** — cause: `e09452c2` now reopens the whole text immediately when an edit answer disagrees; the old test expected the whole text only on the next change. Change: **test only** — assert the immediate reopen and the edit that follows. Commit `2469f69d`.
- **narrowing.test.mjs::even in an empty document, where it is a widget at 0** — cause: `a382f9f4` makes a box pending until the index describes its text; an empty document without an installed index is pending, so there are no decorations yet. Change: **test only** — install the empty index before asserting the gone-note widget. Commit `2469f69d`.
- **ribbonanswer.test.mjs::note producer asks the engine…** — cause: `a382f9f4` deliberately builds the marker synchronously before `applyPick` (so typing immediately after the note key is not lost); `snippetAtNow` no longer exists. Change: **test only** — fence the synchronous `noteMarker` path. Commit `2469f69d`.
- **structure.test.mjs::an operation the engine declined returns nothing** — cause: `3194d25d` added a local `list.splitItem` fast path, so that action no longer asks the engine; the test used it to assert the decline path. Change: **test only** — assert with `list.indent` instead. Commit `2469f69d`.
- **fold.test.mjs::the chip prints the length when there is one** — cause: `0c2fb417` changed the fold chip text to a `parts.join(" ")` build; the source fence still matched the old string. Change: **test only** — match the new `if (length != null) parts.push(...)` form. Commit `9e321ed7`.
- **modulesurface.test.mjs::no export is read only by its own file** — cause: after moving the structure-key wrapper, `runStructureActionWhenReady` had no external caller. Change: **code** — dropped `export`. Commit `9e321ed7`.

## Verification

- Targeted Rust tests (`context`, `latex`, `berech`, `product_words`, `model`): all pass.
- `cargo clippy --all-targets -- -D warnings`: pass.
- `cargo test --no-fail-fast` (whole engine suite): pass, no failures.
- App: `npm run build:lex`, `npx tsc --noEmit`, `npx eslint src`: pass.
- `KSAV_CHROMIUM=… node test/run.mjs`: 214 files, 16,163 passed, 0 failed (browser halves skipped because there is no `app/dist`).
