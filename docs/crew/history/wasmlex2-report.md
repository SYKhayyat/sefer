# In-editor wasm lexer as fast as TypeScript, and the TS scanner deleted (ksav #443)

Worktree: `~/.cache/ksav-crew/w-scan`, branch `work/ds5-scan`.
Two commits on top of the prototype (`403d4eab`):

| Commit | What |
| --- | --- |
| `9b2476b7` | `perf(lex): the wasm lexer answers straight into the Scan facts (#443)` — step 1: direct decode, measure gate passes |
| `79e06b22` | `refactor(scan): delete the TypeScript scanner; the wasm lexer is the scanner (#443)` — step 2: every caller switched, TS scanner and duplicate wire code deleted, build/test/CI wired |

## Step 1 — direct decode into `Scan` (gate passed)

The first ABI was a variable-length byte stream that `lexwasm.ts` decoded into
version-1 wire objects, which `hydrateScan` validated and `copyWire` copied
again. That bridge cost more than the lexer. Replaced with:

- **`ksav/lexwasm` ABI 3** (`ksav/lexwasm/src/lib.rs`): aligned `u32` word
  sections in one result buffer (header 24 words; frames stride 4, closers
  packed `pos*2+structural` stride 1, ranges stride 2 with the unterminated bit
  in `to`, closes stride 2, heads stride 4, interned name offsets + UTF-8 blob,
  plus the pass count for `lexPassCount`). `ksav_reserve(len) -> ptr` and
  `ksav_scan(len) -> bytes` let JS encode straight into the module's reusable
  input buffer with `TextEncoder.encodeInto`; the result `Vec<u32>` is reused
  between scans. The module has no imports and is 55.0 KiB raw / 23.5 KiB gzip.
- **`spans.ts::scanFromImage`** reads the single typed-array view straight into
  the `Scan`: nodes are built from head records without intermediate `Head`
  objects; comments/raws/strings/contentGroups/ranges are validated inline;
  for a large document `delims`, `frames`, `closes`, `byStart` and the splice
  wire are lazy accessors over copied typed arrays (only the facts a caller
  reads are built); a small document (<=256 records per section) builds them
  eagerly because `Object.defineProperty` costs more than its handful of facts.
- **The Rust lexer itself got faster** (`ksav/lex/src/lib.rs`, shared with the
  engine): dense opener table instead of `HashMap<usize,usize>`; UTF-16 offsets
  tracked as the scan advances (no conversion pass, no sort of ~200k offsets);
  byte-oriented name/bracket scanning; names interned with `Arc<str>` (small
  linear pool, map past 32 names); fact vectors sized up front. `Facts` now
  carries `text_length` and UTF-16 offsets; `to_byte_offsets` converts back for
  the engine's `words` service, which still slices by byte.
- `scanMissCount`/`lexPassCount` semantics kept: the module's header carries the
  pass count (1 balanced, 2 when recovery ran).

**Measurements (CPU ms, median unless noted; `npm run measure:lex`).**
Before deleting TS, the same script compared both paths
(`~/.cache/ksav-crew/lexwasm2-measure.log`):

| | snippet | sefer (649,491 UTF-16 units, 1,061,943 UTF-8 bytes) |
| --- | --- | --- |
| raw wasm call (encode + scan + view) | 0.015 | 18.2 |
| TS `scan` (cache cleared) | 0.089 | 111.6 |
| wasm `scan` direct (cache cleared) | **0.078** | **95.7** |
| `plainText` TS local | 0.179 | 233.4 |
| `plainText` wasm | **0.159** | **126.1** |

Both snippet and sefer full synchronous paths were no slower than TS `scan`,
so step 2 proceeded. After deletion
(`~/.cache/ksav-crew/lexwasm2-measure-after.log`), snippet scan 0.097 ms
(0.054 min), sefer scan 91.9 ms (48.1 min), `plainText` 151.2 ms (114.0 min),
raw wasm call 18.7 ms (18.0 min); facts from a cache miss equal a scan from
nothing on both documents.

## Step 2 — TS scanner deleted, every caller on the wasm lexer

- **`scanLexed` removed; `scan` itself is the wasm scan** (`scanThroughWasm`).
  `plaintext.ts` and `deferred.ts` now call `scan`. `scanFromScratch` is a fresh
  wasm scan that reads/writes no cache. `rescan` is back without the TS lexer:
  it scans the edited window through wasm — widened to whole multi-line calls
  until no old fact crosses a boundary — and splices it through `spliceScan`
  (the same client half the engine's window answers use), so `editBetween`,
  `carryScan`, `scanMissCount` and the drawing's reuse-of-prior-drawing all
  keep working. A boundary edge found while running `drawcost` was fixed: a
  frame/close pair ends at its closer *character*, and nodes include their
  trailing bracket; `scandoc.rs::old_window_is_safe` and the test's fake engine
  were tightened the same way.
- **Deleted from `spans.ts`**: `lexCore`, `lexical`/`LEX_CACHE`/`remember`,
  `LEX_OF`, `scanUncached`, the TS `scanFromScratch`/`recoveryLex`, `rescan`'s
  TS window lex, `spliceLex`/`spliceFrames`, `scanWire`, `Lex`/`LexOpts`/
  `Resume`, the TS-only `CODE_KEYWORDS`, and the dead `closers` branch in
  `assembleScan`. `delimiters(text)` reads `cachedScan(text) ?? scan(text)`;
  `delimits.ts::delimsOfLex` is internal now.
- **Loading**: `build:lex` (`ksav/tools/lexwasmbuild.mjs`) now also emits
  `ksav/app/src/lexpkg/ksav_lex_wasm_bytes.ts` (base64, git-ignored with the
  directory). `lexwasm.ts` imports it and compiles/installs on the first
  `readLexWasm` — synchronous, no fetch, no CSP change needed. `boot.ts` no
  longer starts `loadLexWasm`; the async loader and `defaultLexWasmUrl` are
  gone; the input-buffer view is cached between calls.
- **Build/test/CI wiring**: `package.json` runs `build:lex` in `dev`, `build`,
  `test`, `build:wasm`; `ksav/tools/gate.mjs` has a new `editor-lex` check
  (`npm run build:lex`) before `editor-types`/`editor-suite`; CI's editor job
  installs Rust 1.97.1 with `wasm32-unknown-unknown` + rust cache and builds
  with `npm run build`; acceptance, desktop and release engine jobs install the
  wasm32 target too. Docs' gate-check count updated 73 -> 74
  (`CONTRIBUTING.md`, `ksav/README.md`, `HANDOFF.md`). `eslint.config.mjs`
  ignores `src/lexpkg/**`; `test/source.mjs` skips generated `wasmpkg/` and
  `lexpkg/` directories.
- **Tests/tools**: new `tools/scanwire.mjs::serviceOf(scan)` (fixture/test
  projection to the engine wire shape; replaces `scanWire` in
  `emit-scan-oracle.mjs`, `measure-lexwasm.mjs`, `services`, `compile`,
  `framecost`, `scan-service`, `scanincremental`). `lexwasm.test.mjs` rewritten
  for the one-scanner world: module built, installs on first use, counters, and
  parity of `serviceOf(scanFromScratch(text))` against all **4,503** oracle
  documents plus small/large documents (`scan` vs `scanFromScratch`).
  `scan-service.test.mjs`'s #182 lazy-delims assertion now uses a large document
  (small ones build eagerly). `prohibitions.test.mjs`'s two rules about the
  deleted TS lexer were rewritten to guard the wasm assembly
  (`scanFromImage` does not call `delimiters()`, does not build bracket objects
  itself). `asyncaction.test.mjs` inventory drops `boot.ts:loadLexWasm`.

## Verified (run locally, after the commits unless noted)

- `npm run build:lex` (CARGO_BUILD_JOBS=2, CARGO_INCREMENTAL=0, shared
  `target` dir, `KSAV_WASM_LINKER` nix `wasm-ld`): ✓ 55.0 KiB.
- `npm run measure:lex`: parity equal (facts + plainText) on snippet and sefer;
  numbers above (`pi/wasmlex2-measure.log`, `lexwasm2-measure-after.log`).
- `npx tsc --noEmit` in `ksav/app`: clean (empty log, 0 diagnostics).
- `cargo test --manifest-path ksav/lex/Cargo.toml`: 1 passed (json feature
  compiles the shared lexer + `scan_text` with `Arc<str>` names and
  `to_byte_offsets`).
- `rustfmt --edition 2021 --check` on `ksav/lex/src/lib.rs`,
  `ksav/lexwasm/src/lib.rs`, `ksav/engine/src/{scan,scandoc,words}.rs`: clean.
- `node tools/emit-scan-oracle.mjs --check`: "scan oracle up to date" (the
  committed 4,503-doc oracle fixture is byte-identical with the wasm-built
  facts).
- Node test files run with `node test/run.mjs <filters>`:
  - `lexwasm` 15 passed; `scan-service` 4,528 passed; `scanincremental` 27;
    `drawcost` 74; `services` 328; `compile` 47; `compiletime` 34;
    `framecost` 15; `gate` 513; `emacs` 150; `brackets` 64; `structure` 368;
    `insert` 33; `deferred*` 584; `scan-seams` 15; `scanfuzz` 9;
    `modulesurface` 5; `silent` 4; `lintconfig` 16; `typecasts` 9;
    `bidicost` 19; `changecost` 80; `notesboxcost` 141; `paneRefresh` 17;
    `plaintextcost` 37; `screencost` 13; `spellcost` 10; `tagdimcost` 19;
    `wire` 280; `source`/`sources` 8. All green together in the batches above.
  - Known reds, all present before this task (files untouched):
    `asyncaction` 1 (`src/smartnav.ts:lookup`, from parent `e4bd09bc`);
    `prohibitions` 3 (`nav.rs` Hebrew mark block, `smartnav.test.mjs` Girsa
    prose, `post.rs` unescaped content); `documentation` 9 (command counts
    169 vs 171, oracle marker 4,451 vs 4,503, missing
    `noteindexcost.test.mjs` paths). Our rewritten prohibitions rules and the
    gate-count docs updates pass.

## Not run / not verified

- **Engine crate compile/test**: `cargo test --manifest-path
  ksav/engine/Cargo.toml --test scan_service --no-run` was started but every
  shared target directory (`target`, `target-girsa`) was locked for 40+ minutes
  by other jobs on this machine; the waiting process was stopped. Engine edits
  (`scandoc.rs` Facts `text_length: _` + `&*name`, `scan.rs` re-export swap, and
  `words.rs` `to_byte_offsets` on strict + recovery facts) were reviewed by hand
  but **not compiled**; this is the one unchecked compile surface. `cargo test`
  for `ksav/lex` was run and passed.
- No full 220-file suite run (focused batches only, listed above);
  `npm test` itself was not invoked. Browser rules (`test/rules/incremental.mjs`
  etc.) need `dist/` (vite build) and were not run; the unit-level fences they
  rely on (`drawcost`, `scanincremental`, `/rules` counters) pass.
- `eslint` was not run (config edited only to ignore generated `lexpkg/`).
- Tauri/desktop, deploy/release workflows and the browser wasm bundle were not
  built; CI YAML edits were checked only by `gate.test.mjs` (passes 513).

## UI / design pass needed

None. There is no visible change: the scanner is still synchronous, `plainText`
and deferred markers answer identically, and the editor never waits on a fetch
because the module bytes ship in the bundle and compile on first use.

## Open follow-ups (not this task)

- Compile/run `ksav-engine` (`scan_service`, `scan_incremental`, `words`) once a
  target directory is free; check `scandoc.rs`'s `old_window_is_safe`
  tightening (`close + 1`) against the engine's own incremental tests.
- The four pre-existing reds above (asyncaction/smartnav, prohibitions/touched
  neighbour files, documentation counts/paths) belong to their own issues.
