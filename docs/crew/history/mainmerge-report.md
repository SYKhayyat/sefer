# mainmerge report

Branch `work/ds12-mainmerge` @ 49064c00 merging `origin/main` (36 commits ahead).
Merge base ec790290. 28 conflicted files (`git diff --diff-filter=U`), 100
conflict hunks.

## How the two sides relate

Our branch carries earlier standalone copies of main's 36 commits (the heading /
picture / colour work, #468 #361 #478, and the #479 writer-typing work) *plus*
its own later architecture on top of them: every string a TeX writer emits is a
`Tex` (commit 13e51f1a, #329), the heading/paint tables moved into typed forms,
`Out`/marks/line-map in both writers (#271), parallel texts (#277), the prelude
#306 and #69 heading templates/counters, noteindex per-document locks (#320).
Main's 36 commits are the *finished* versions of those same WIP commits, with
extra CI-reds mends. So on the big files ours is main's behaviour in the newer
shape.

## Conflicts, one by one

| file | hunks | resolution |
|---|---|---|
| `ksav/engine/src/model/heading.rs` (add/add) | 10 | **ours**. `diff main→ours` is only the `Tex` refactor (String→Tex keys, `writer` field `[Tex; LEVELS]`) plus `Headings::unknown` (#370), which ours has and main does not. No main-only line. |
| `ksav/engine/src/model/paint.rs` (add/add) | 7 | **ours**. `Forms` in `Tex`; `Tex::key` for the setting's name (#329). Same behaviour as main. |
| `ksav/engine/src/model/capability.rs` | 1 | **ours**: `OwnBodies` is split into `latex`/`context` maps (ours); main's `Setting(On)`/`settings_but`/`image_setting` additions auto-merged and are present. The hunk keeps `!self.own.latex.contains_key && !self.own.context.contains_key`. |
| `ksav/engine/src/model/channels.rs` | 1 | **ours** for `family_name_ok` (calls `super::tex::key_ok`, the #329 refactor). Main's `one_line` helper is dropped because ours does the same thing in `Tex::comment` (identical: every control char → space); main's new call sites were written as `Tex::comment`. |
| `ksav/engine/src/model/lower.rs` | 1 | **union**: ours' `Parallel`, `ParallelAnchoring`, `ParallelLayout` names kept alongside main's list. |
| `ksav/engine/src/model/mod.rs` | 1 | **union**: `pub mod parallel; mod register; mod tex;` (ours) with `pub mod heading; mod paint;` (main, auto-merged above). |
| `ksav/engine/src/tex.rs` | 1 | **ours**: the built PDF goes through `pdftext::dedupe_mark_glyphs` (#425). Main's `std::fs::read` is the older form. |
| `ksav/engine/src/build.rs` | 1 | **ours**: the printed-box answer carries `pages_svg`/`pages_error` (#273); main's 146-line `build.rs` change (fits, `parts`, `line_map`) is a strict subset of ours (`diff main→ours` shows only additions). |
| `ksav/engine/src/noteindex.rs` | 7 | **ours**: `Open` holds `Held { used, doc: Arc<Mutex<Doc>> }` with the per-document lock (#320) and `get`/`doc`; main's bounded table (#296, `MAX_OPEN`) is the same table plus main's two new tests, which auto-merged and compile against ours' `get_mut`/`insert`. |
| `ksav/engine/src/model/context.rs` | 24 | **ours**: ConTeXt writer rewritten onto `Out`/`Tex` with marks + `emit_mapped` (#271), own bodies (#280), parallel (#277), heading unknown-knob refusal (#370). Every main-only line in the two-way diff is main's pre-`Tex` spelling of the same behaviour (checked: only 3 comments differ, all reworded into `tex.rs`). |
| `ksav/engine/src/model/latex.rs` | 21 | **ours**: same reason. Main's later additions are all present in ours (`silent()`, `image_file` trim, `FakeSlant`, heading numbers, caption notes). |
| `ksav/engine/src/model/heading.rs`, `paint.rs`, `capability.rs`, `channels.rs`, `lower.rs`, `mod.rs`, `tex.rs`, `build.rs`, `noteindex.rs` | — | (listed above) |
| `ksav/engine/src/model/ksav-env.tex` | 4 | **ours**: `\ksavempty` gains `מידה/גובה/עובי`, `\ksavmark`, physical-side `\ksavflushleft/right`, and the `\ksavdefine` bodies (ours); main's `קו_מפריד` is superseded by ours' option-taking one. Hand-merge, not generated. |
| `ksav/engine/typst/ksav.typ` | 2 | **ours**: #69 per-level template/counter, `עוגן`/`מקביל` (#277), `path` blank check (#306). Two-way diff has no main-only line. |
| `ksav/engine/tests/headings.rs` | 1 | **ours**: the unknown-knob test (#370, #5). |
| `ksav/engine/facts.gen.json` | 1 | **regenerated**: `KSAV_BLESS=1 cargo test --test facts` (see below). |
| `ksav/engine/assets/lexicon-he-product.txt` | 3 | **regenerated**: `cargo run --example emit-product-words`. |
| `ksav/app/src/engine.gen.ts` | 1 | **regenerated**: `node tools/emit-engine.mjs`. |
| `ksav/editors/emacs/ksav.el` | 1 | **ours**: header comment only, and ours is the truthful one after #313 (the elisp no longer parses the `.ksav` wrapper; the engine answers it). `ksav-services.el` is the generated emacs file and is rewritten by `node tools/emit-emacs.mjs`. |
| `ksav/README.md` | 1 | **ours**: same Emacs paragraph, same reason. |
| `ksav/app/src/ksav-lang.ts` | 7 | **ours**: #253 dropped `writerFacet` and asks `state.field(proseMode, false)` instead; main's `abc129ba`/`959d2564` additions (`lineBelowLastBlock`, `selectBlockAbove`, `selectedBlocks`, `keepLineBelow`, `forwardedEdit`, `typingHere`, `noteBeingTyped`, `FootnoteWidget.ignoreEvent`) are all present in ours. |
| `ksav/app/src/compartments.ts` | 2 | **ours**: 5 writer extensions, no `writerFacet.of(true)` (the facet no longer exists). |
| `ksav/app/test/compartments.test.mjs` | 1 | **ours**: the count is 5, not 6. |
| `ksav/app/test/writer.test.mjs` | 4 | **ours** (tests written against no `writerFacet`) **plus one assertion main added**: "a state with no prose mode there asks for nothing" (written as `EditorState.create({doc: table, …})` since `at()` always adds `proseMode`). Nothing deleted. |
| `ksav/app/src/styles.ts` | 1 | **ours**: the six #69 heading knobs in `HEADING_DEFAULTS` (main's `HEADING_DEFAULTS` is the same table, auto-merged). |
| `ksav/app/src/transports.ts` | 2 | **ours**: the `hasSources/background/hasMachine/isDesktop` capability flags (#310); main's `ServiceClient.cache` + `laidOut` auto-merged. |
| `ksav/app/test/mutants.mjs` | 1 | **ours**: the mutant's `from:` text matches ours' `ksav-lang.ts` line (no `touchedAt`). |
| `ksav/app/test/rules/engines.mjs` | 3 | **ours**: `noteY`, `entryMarks` and the unknown-knob / lines-height fences. |
| `ksav/app/test/rules/typfile.mjs` | 2 | **ours**: prelude budget 539,700 with its comment (#69/#277/#66); verified by running the file. |

## Generators run (not hand-merged)

- `KSAV_BLESS=1 cargo test --test facts` (ksav/engine) → 12 passed; rewrote
  `facts.gen.json`. Result is **byte-identical to our HEAD** version: main's copy
  listed a ConTeXt refusal for `מרכז` (and others) that our `ksav-env.tex` no
  longer refuses.
- `cargo run --example emit-product-words` → wrote `lexicon-he-product.txt`
  (2805 entries), **byte-identical to our HEAD** version (main's had 2776).
- `node tools/emit-engine.mjs` → rewrote `src/engine.gen.ts`, identical to HEAD.
- `node tools/emit-emacs.mjs` → rewrote `editors/emacs/ksav-services.el`,
  identical to HEAD; `--check` reports "emacs services up to date".
- `npm run fixtures` → all ten emitters ran clean; no fixture changed.

## Verification

Commit `b98acdc7` (parents 49064c00 + f31107df), tree clean.

**ksav/engine** (all under `flock .../build.lock`, `CARGO_TARGET_DIR=.../target`,
jobs 2, `nice`, `CARGO_PROFILE_RELEASE_LTO=false`):

- `cargo check --all-targets` — ok (mm-check1.log; run early to guide the
  resolution).
- `cargo fmt --check` — ok, no diff (mm-fmt.log).
- `cargo clippy --all-targets -- -D warnings` — ok, no warnings (mm-clippy.log).
- `cargo test --no-fail-fast` — **exit 0: 108 test binaries, 1518 passed, 0
  failed, 3 ignored** (mm-test.log). Includes facts, product_words, headings,
  heading_templates, capability, context, latex, noteindex, build, manifests,
  tex_escaping, parallel.
- `cargo build --release` — ok, 57.45s (mm-release.log).

**ksav/app**:

- `npm run fixtures` — exit 0, all ten emitters ran; no fixture changed
  (mm-fixtures.log).
- `node tools/emit-emacs.mjs` — wrote `ksav-services.el`, identical to HEAD;
  `--check` says "emacs services up to date" (mm-emit-emacs.log).
- `node tools/emit-engine.mjs` — wrote `src/engine.gen.ts`, identical to HEAD.
- `npx tsc --noEmit` — ok, no output (mm-tsc.log).
- `npx eslint src` — ok, no output (mm-eslint.log).
- `node test/run.mjs` — **220 files · 17,197 passed, 0 failed** (mm-nodesuite2.log,
  run with `KSAV_CHROMIUM=/nix/store/b3zm...-chromium-151.0.7922.137/bin/chromium`
  after `vite build` put `dist/` there, so the browser halves ran). A first run
  without `dist/` (mm-nodesuite.log) gave 17,080 passed and flagged 7 files as
  asserting nothing; the rebuild cleared all seven. The wasm engine is not in
  `dist/`, so the browser-engine halves stay for the CI browser job, as the
  runner itself says.
- `node test/rules/typfile.mjs` — **50 passed, 0 expected, 0 red**
  (mm-typfile.log), including "the prelude has not grown past 539700 bytes"
  with this branch's raised budget. It wants the release binary at
  `ksav/engine/target/release/ksav`, which our `CARGO_TARGET_DIR` does not fill,
  so the built binary was hard-linked there (inside ignored `target/`).
- `node test/rules/marksprint.mjs` — **75 passed, 0 expected, 0 red**
  (mm-marksprint.log).

Not run: CI itself (no push), the wasm/browser-engine rules, the Emacs ERT
suite (not in the gate).

## Notes

- Disk checked before the work: 111G free on `/` (well above the 20G floor). No
  `cargo clean`, no `pkill`. All temporary files are
  `~/.cache/ksav-crew/mm-*`.
- The cargo lock was contended: another session held it for ~25 minutes, so
  clippy/test/release ran in one queued chain after it.
- The new tree is **our branch's tree plus the 5 lines of the extra
  writer.test.mjs assertion**: every file main touched that ours had already
  changed ends up as ours, because our copy of each main commit is the same
  patch (35 by patch-id) or its newer shape (the heading/paint commit).
- Mistake to own: the first `cargo check` was redirected with `>` into
  `pi/mainmerge-log.bin`, which the harness appends this session's log to; the
  early part of this session's transcript in that file is lost. Nothing else
  touched it, and cargo's log went to `mm-*` from then on.
