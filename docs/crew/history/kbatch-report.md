# kbatch report — work/ds8-batch (merge of work/ds5-view and work/ds6-shem)

## Status log

- Restart: worktree clean at 61037d3a (all earlier fixes committed). An orphan
  `/tmp/kb-cargo2.sh` run was still going in `target-kbatch`: fmt=0, clippy=0,
  test=101 (2 failures: docformat org escaping, print replace table — both fixed in
  61037d3a afterwards), then it moved on to `cargo build --release`.
- (details appended below as each gate is checked)

## Node/TS gates (run in ksav/app)

- `npm run fixtures` → 0; leaves the tree clean (`git status` empty).
- `node tools/emit-emacs.mjs` → 0; regenerates `editors/emacs/ksav-services.el` byte-identical, tree clean.
- `npx tsc --noEmit` → 0.
- `npx eslint src` → 0.
- `node test/run.mjs` (whole suite, first run) → 9 files threw:
  - 8 browser files (`backstage`, `browserlang`, `importui`, `notebox`,
    `notesbox-writer`, `notesbox`, `previewboot`, `splitterdrag`) refused a stale
    `app/dist` (fixtures rewrote `src/svg-vocabulary.gen.ts` mtime after the last
    vite build). Fixed by `npm run build` (17 s). Re-ran those with
    `KSAV_CHROMIUM=/nix/store/b3zmxxdfbv1q13fy1vkgxaszmnkwkf0z-chromium-151.0.7922.137/bin/chromium`:
    224 passed, 0 failed.
  - `i18nkeys.test.mjs` threw `facts().format_dropped is not iterable`:
    `engine/facts.gen.json` was never re-blessed after the Org reader moved into
    the engine (`docformat.rs::DROPPED_REASONS` is in `facts.rs`
    `format_dropped`, but the committed JSON has no such key). The eleven
    reason strings all already have labels in `fileui.ts::DROPPED_KEYS` and in
    both dictionaries. Needs `KSAV_BLESS=1 cargo test --test facts`, then
    `npm run fixtures` + `npm run build` + re-run.

## facts.gen.json

- Added the missing `format_dropped` array (the eleven strings from
  `docformat.rs::DROPPED_REASONS`, in order, as the last field of the JSON object —
  exactly what `facts.rs::facts()` serialises). Committed as 61831c95.
- Re-ran `npm run fixtures` (clean), `npm run build` (17 s), and the whole node suite
  with Chromium: **217 files, 17216 passed, 0 failed** (`NODESUITE=0`).
  (No engine wasm in `app/dist`, so the browser-engine halves skipped as designed;
  the seven browser files ran and passed their non-engine assertions.)

## Cargo gates (ksav/engine, target-kbatch, CARGO_BUILD_JOBS=2, INCREMENTAL=0)

- `cargo fmt -- --check` → 0.
- `cargo clippy --all-targets -- -D warnings` → 0 (on the tree through 61037d3a).
- `cargo build --release` → 0 (65m for the full cold build; the `ksav` binary was
  linked at 01:17 from `libksav_engine` compiled at 00:50, after the 00:13 source
  fixes; no source changed since except facts.gen.json, which the bin embeds).
- `cargo test` → pending/running under flock (queued behind other worktrees).

### cargo test — first run under flock (02:32)

- 396 unit tests: 395 passed, 1 failed —
  `docformat::tests::org_import_keeps_the_character_after_a_footnote_marker`.
  The named inline note branch of `OrgReader::resolve_footnotes` looked for
  `"]:"` (`after.find("]:")`) and `": "` instead of the view's
  `NAMED_INLINE` shape `[fn:label:\s* body]`, so `[fn:x: note]` fell through to
  the citation path / prose and came out escaped. Rewritten to split at the
  label's first colon (label non-empty, no `]`, no leading whitespace, optional
  whitespace after the colon) and advance by `4 + body_start + end + 1`.
- Added an assertion for `[fn:y:tight]ב` (no space) beside the existing one.
- Re-running `cargo test` and `cargo build --release` under flock after this fix.

### cargo test — second full run (03:07)

- Unit tests: 396 passed, 0 failed (the footnote fix holds; the no-space form too).
- Integration `--test fuzz` then failed on seed 324:
  `a_generated_corpus_of_documents_all_come_back_with_a_verdict` panicked at
  `diagnostics.rs:214` (`line_column`): "end byte index 233 is not a char
  boundary; it is inside 'ע'". Minimal reproduction: a fenced raw block followed
  by a Hebrew command (` ``` \n```#ממ[`); Typst's parser reports its `expected
  comma` diagnostic with a sub-range one byte into the letter. Since
  `line_column`, `line_text_of` and `enclosing_command` slice the writer's text
  at that offset, a keystroke could crash the engine.
- Fixed in `diagnostics.rs` with `floor_boundary` (rounds the offset down to
  the char it falls inside) used by all three. `cargo test --test fuzz
  a_generated_corpus` then passed (400 documents + 400 fragments, 238 compiled,
  220 of them documents) before the commit; committed as 10ec5fd8.
- Full `cargo test` + `cargo build --release` running again under flock
  (kbatch-cargo5.log) to cover every integration target after `fuzz`.

### cargo test — third run (through every integration target)

- `--test fuzz` passed; the run went on and failed at `--test texinstall`:
  `the_button_installs_what_ci_builds_with`: `tex::TL_PACKAGES` still listed
  `reledpar` after b3228974 removed it from `flake.nix`'s `texliveFor` (reledpar
  ships inside reledmac). `PACKAGES` also mapped `reledpar.sty` → `reledpar`.
  Fixed: dropped `reledpar` from `TL_PACKAGES`, mapped `reledpar.sty` →
  `reledmac` (commit b10b0168). Full `cargo test` + `cargo build --release`
  running again (kbatch-cargo6.log).

### Final cargo gates (kbatch-cargo6.log, tree at b10b0168)

- `cargo test` → **TEST=0**: 1562 passed, 0 failed, 3 ignored across 105 test
  binaries + doc-tests (unit lib, all integration targets including fuzz,
  facts, print_export, texinstall, parallel, templates, vilna_wrap, whitespace).
- `cargo build --release` → RELEASE=0 (13m05s warm; `ksav` binary relinked from
  the final sources).
- `cargo fmt -- --check` → FMT=0.
- `cargo clippy --all-targets -- -D warnings` → re-run after the diagnostics.rs
  and tex.rs edits (kbatch-clippyfinal.log); result appended below.

## Summary of all commits on work/ds8-batch in this batch

Earlier (before restart):
- 3226d79a merge work/ds6-shem; 4db31273 merge work/ds5-view (base work/ds4-ruled).
- 619f19b9 emacs doors for 18 document services; 14203afa/785c24a4/prohibitions+fmt;
  ed32117b direction ask reason + docs mock; b052426a docs paths/reasons;
  6579cac8 shemos mutable borrow; 584cd9f3 Org dropped reasons as a value;
  61037d3a footnote marker off-by-ones + print replace-table test literal.

This run:
- a2719272 `docformat.rs`: named inline note `[fn:label:\s* body]` split at the
  label's first colon (was looking for `"]:"` / `": "`, so the shape never
  matched and notes came out escaped). No-space form asserted in the test.
- 61831c95 `facts.gen.json`: added the eleven `format_dropped` reason strings
  from `docformat.rs::DROPPED_REASONS` (matches `facts.rs::facts()`, verified by
  `cargo test --test facts` and `i18nkeys.test.mjs`). The merge had added the
  Rust field but not blessed the artefact.
- 10ec5fd8 `diagnostics.rs`: `floor_boundary` rounds a diagnostic byte offset
  that lands inside a character down to its start; `line_column`,
  `line_text_of`, `enclosing_command` use it. Fixes fuzz seed 324
  (`expected comma` span inside a Hebrew letter after a fenced raw block) and
  the keystroke panic it caused.
- b10b0168 `tex.rs`: dropped `reledpar` from `TL_PACKAGES` and mapped
  `reledpar.sty` → `reledmac` (reledpar ships inside reledmac; flake.nix had
  already been fixed in b3228974, `texinstall` test was red).

## Gates — final results

| Gate | Result |
| --- | --- |
| `cargo fmt -- --check` (ksav/engine) | FMT=0 |
| `cargo clippy --all-targets -- -D warnings` (final tree) | CLIPPY=0, FMT=0 (`kbatch-clippyfinal.log`) |
| `cargo test` (ksav/engine, unrun? no — run) | TEST=0: 1562 passed, 0 failed, 3 ignored |
| `cargo build --release` | RELEASE=0 (ksav binary linked 13m05s) |
| `npm run fixtures` (ksav/app) | 0, tree clean |
| `node tools/emit-emacs.mjs` (ksav/app) | 0, tree clean (`editors/emacs/ksav-services.el` unchanged) |
| `npx tsc --noEmit` | 0 |
| `npx eslint src` | 0 |
| `node test/run.mjs` (whole suite, KSAV_CHROMIUM set) | 217 files, 17216 passed, 0 failed, NODESUITE=0 |

Test files written/edited: only assertions added (`docformat.rs` named-inline
test's no-space case). No test was weakened or skipped. The 3 ignored cargo tests
are the pre-existing `#[ignore]` ones (e.g. the download-TeX Live button test).
Clippy on the final tree (after a2719272, 10ec5fd8, b10b0168) ran green:
`CLIPPY=0`, `FMT=0` (`kbatch-clippyfinal.log`).

Note on running: all cargo commands ran under
`flock ~/.cache/ksav-crew/build.lock` with
`CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=…/target-kbatch`.
The build queue was shared with five other worktrees, so most wall time was
waiting for the lock.

## UI needed (no visible UI change was made — engine/data side only)

1. **Print/export sacred-name rules (#44)** — the engine now accepts five
   named rules (`havayah`, `adnus`, `elokim`, `shakai`, `tzevakos`), each with
   an on/off flag and an editable replacement string, plus a writer replace
   table of literal pairs. All are off by default, print-only. `exports.ts`'s
   `CleanOptions`/`exportConfig` and `api.ts` types carry them, but the UI has
   no control for them: a settings/export surface with five switches with
   replacement text fields and an add/remove list of literal replace pairs
   (with the engine's refusal messages for bad rule names, empty replacements
   or malformed pairs shown beside the fields) is what a writer would need.
2. **Dropped-reason labels** — the Org reader's eleven dropped reasons now
   cross as `facts.gen.json`'s `format_dropped`, and every one already has a
   translated label in `fileui.ts::DROPPED_KEYS` and both dictionaries
   (`i18nkeys.test.mjs` holds them). The import UI already shows
   `droppedLabel`; no new surface is needed, only the existing dropped-list UI
   will now receive the Org reasons from the engine's `format` service.
3. **Direction ask** — `docs.inferredDir` silently falls back to Hebrew-first
   when the engine's direction ask fails (the silent catch is recorded in
   `silent.test.mjs`). If design wants that visible, a small notice in the
   document/settings area could explain the default; no UI was added here.
4. **Emacs** — `editors/emacs/ksav-services.el` gained the eighteen document
   services; no editor UI change.

Shortcuts taken that would be costly to reverse: none.
