# In-editor wasm lexer prototype (ksav #443)

Worktree: `~/.cache/ksav-crew/w-scan`, branch `work/ds5-scan`.
Four commits, one per step:

| Commit | What |
| --- | --- |
| `728c7bc4` | `refactor(scan): the engine's lexer is one shared ksav-lex crate (#443)` |
| `135213a9` | `feat(lex): compile ksav-lex to a small synchronous wasm module (#443)` |
| `fdb57bfc` | `feat(editor): synchronous callers read the engine's wasm lexer (#443)` |
| `403d4eab` | `test(lex): measure the in-editor wasm lexer against the TypeScript scanner (#443)` |

## What was built

- **One lexer source.** The lexical core of `ksav/engine/src/scan.rs` moved
  verbatim to `ksav/lex/src/lib.rs` (`ksav-lex`, `edition 2021`, `0.1.1`):
  `scan_pass`, `utf16_offsets`, the #384 strict-opener/recovery-closer merge,
  `scan_parts`/`ScanParts`, and `scan_text` behind the default `json` feature.
  `ksav/engine/Cargo.toml` now depends on it; `engine/src/scan.rs` is only the
  `scan_request` service around it and re-exports the names `scandoc.rs` and
  `words.rs` use. `cargo test --manifest-path ksav/lex/Cargo.toml` passes with
  the `json` feature (1 test, `scan_parts_is_deterministic`); `rustfmt --check`
  is clean on `lex/src/lib.rs`, `lexwasm/src/lib.rs` and `engine/src/scan.rs`.
  The engine's own 9 scan unit tests stayed in `engine/src/scan.rs`.
- **`ksav/lexwasm` (`ksav-lex-wasm`, cdylib)** compiles `ksav-lex` with
  `default-features = false` (no `serde_json`). `release`: `opt-level=3`,
  `lto=true`, `codegen-units=1`, `panic=abort`, `strip=true`. C-ABI only, no
  imports and no wasm-bindgen:
  `ksav_alloc(len) -> ptr`, `ksav_free(ptr, len)`, `ksav_scan(ptr, len) -> len`
  (`-1` on invalid UTF-8), `ksav_result_ptr()`, `ksav_lex_abi() -> 1`.
  The answer is a compact little-endian binary layout (documented in
  `ksav/lexwasm/src/lib.rs`) of the same version-1 facts the JSON service
  emits: `text_length`, delims, comments, strictComments, raws, strings,
  contentGroups, closes, heads, frames. It uses the same `scan_parts` /
  `merged_delims` as the engine, including UTF-16 conversion and the #384
  opener/closer split. The prototype avoids the engine's JSON wire on purpose
  (the measurement comment records the JSON/`JSON.parse` cost).
- **Build recipe** `ksav/tools/lexwasmbuild.mjs` (`npm run build:lex`):
  `cargo build --release --target wasm32-unknown-unknown --manifest-path
  ksav/lexwasm/Cargo.toml`, honouring `KSAV_WASM_LINKER` through
  `CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_LINKER` or a `wasm-ld` on `PATH`. It
  copies the artifact to `ksav/lexwasm/pkg/` and
  `ksav/app/src/lexpkg/ksav_lex_wasm.wasm` (both git-ignored by `.gitignore`;
  committed `Cargo.lock`s for both crates, matching `ksav/wasm/Cargo.lock`).
  No new toolchain was downloaded: this machine has system `cargo`/`rustc`
  1.95.0 (not the repo-pinned 1.97.1) with the `wasm32-unknown-unknown` std
  installed, and the linker is the `wasm-ld` already in the nix store
  (`/nix/store/046k2nb63mdrjza2igyv9dzg5mlbmjv4-lld-21.1.8/bin/wasm-ld`).
  `wasm-pack` / `wasm-bindgen-cli` are absent here; this crate needs neither.
  Cold build ≈12.3 s, cached ≈0.3 s.
- **Loader** `ksav/app/src/lexwasm.ts`: `installLexWasm(BufferSource | Module |
  Instance)` (synchronous), `loadLexWasm(url = defaultLexWasmUrl())`
  (`fetch` + `WebAssembly.instantiate`), `lexWire(text)` (returns the wire
  facts or `null` when absent/failed), `lexWasmReady()`, call/failure
  counters, `lexWasmError()`, `defaultLexWasmUrl()` =
  `new URL("./lexpkg/ksav_lex_wasm.wasm", import.meta.url).href` (Vite's
  `new URL` asset pattern; Vite emits it as a hashed asset when present, and a
  build without it only warns and leaves the runtime URL to 404 → fallback).
  `boot.ts` starts `void loadLexWasm()` at boot, never awaited, so a build
  without the artifact still boots on the TypeScript scanner.
- **Switched synchronous callers (proof, 2):**
  - `plaintext.ts::plainText` → `spans.ts::scanLexed` (was `scan`).
  - `deferred.ts`'s default span scan (`scan as scanSpans`) → `scanLexed`.
  `spans.ts::scan(text)` is unchanged for every other caller; `scanLexed` and
  `scan` share `scanBy`, which tries the wasm wire facts + `hydrateScan` and
  falls back to the local `rescan`/`scanUncached`. The old TypeScript scanner
  is **not** deleted. Nothing in the UI changed.
- **Fence/cleanup changes that came with the prototype:**
  - Working tree fixed an unmatched `)` in `spans.ts::carryScan` that was in
    `HEAD` (`ca04dfc5`'s restored code); included in the loader commit.
  - Deleted the now-dead `resumable` export in `spans.ts`; un-exported
    `mirrorScanWhenReady` in `scanmirror.ts` (both failed
    `test/modulesurface.test.mjs` before this commit).
  - `asyncaction.test.mjs` inventory knows `src/boot.ts:loadLexWasm` (guarded;
    the loader catches and leaves the TS scanner in place).
  - `emacs.test.mjs` crate-version sweep includes `lex` and `lexwasm`.
  (`asyncaction` still reports a pre-existing `src/smartnav.ts:lookup` from
  parent `e4bd09bc`, untouched here.)

## Measurements

Machine: node `v22.23.4`, linux/x64. Log: `~/.cache/ksav-crew/lexwasm-measure.log`.
Command: `cd ksav/app && npm run measure:lex` (after `npm run build:lex`).
Scan timings are process CPU time (`process.cpuUsage`), median/min; the box
was carrying other cargo/test builds, which is why CPU time was used. Snippet
= 117 UTF-16 units (198 UTF-8 bytes), 200 runs after 10 warmup. Sefer =
`SEFER_810`: 649,491 UTF-16 units (1,061,943 UTF-8 bytes), 5 runs after 2
warmup.

**Size and load**

- raw module: **53,663 bytes (52.4 KiB)**; **gzip -9: 22,780 bytes (22.2 KiB)**
- imports: **0**
- exports: `memory, ksav_alloc, ksav_free, ksav_lex_abi, ksav_result_ptr,
  ksav_scan, __data_end, __heap_base`
- compile (wall): median 0.056 ms, min 0.050 ms
- instantiate a compiled module (wall): median 0.147 ms, min 0.124 ms
- compile + instantiate synchronous: median **0.203 ms**
- `WebAssembly.instantiate(bytes)` async, no fetch (wall): median 4.1 ms,
  min 1.6 ms. The network/localhost fetch of 53 KB was not timed here.

**Snippet (117 UTF-16 units) — CPU ms**

| Path | median | min |
| --- | --- | --- |
| lexical facts: TS `scanWire` | 0.099 | 0.083 |
| lexical facts: wasm `lexWire` (encode+scan+decode) | **0.076** | 0.056 |
| full scan: TS `scan` | **0.110** | 0.097 |
| full scan: hydrate only (one held wire answer) | 0.084 | 0.072 |
| full scan: wasm + hydrate | 0.189 | 0.142 |
| switched caller `plainText`: TS local | **0.140** | 0.096 |
| switched caller `plainText`: wasm switched | 0.296 | 0.226 |

**Sefer (649,491 UTF-16 units) — CPU ms**

| Path | median | min |
| --- | --- | --- |
| lexical facts: TS `scanWire` | 87.6 | 65.8 |
| lexical facts: wasm `lexWire` (encode+scan+decode) | 146.8 | 144.7 |
| full scan: TS `scan` | **117.9** | 114.2 |
| full scan: hydrate only (one held wire answer) | 172.9 | 120.7 |
| full scan: wasm + hydrate | 288.1 | 268.6 |
| switched caller `plainText`: TS local | **216.9** | 203.6 |
| switched caller `plainText`: wasm switched | 391.3 | 380.9 |

Extra breakdown (one-off script, CPU ms on the same sefer): wasm `ksav_scan`
alone **68.6** median (66.1 min); `TextEncoder.encode` **8.7** ms;
alloc+copy+free 0.2 ms; so `decodeAnswer` accounts for ~69 ms of `lexWire`'s
146.8 ms, and `hydrateScan` (validation + copy + assembly) for ~173 ms of
`wasm+hydrate`'s 288.1 ms. The raw wasm lexer is therefore slightly faster
than the TypeScript lexical facts (68.6 ms vs 87.6 ms); the prototype's
wiring, not the wasm lexer, makes the full synchronous path slower.

**Parity (answers, not timings)**

- `lexwasm.test.mjs`: exact deep equality of wasm `lexWire` against TS
  `scanWire` for 5 snippets and the sefer, and against **all 4,503 documents**
  of `ksav/engine/tests/fixtures/scan-oracle.json` (every `service` answer),
  0 mismatches. 19 assertions pass.
- `plainText` and `deferred.scan` answers are identical before and after
  installing the module; the test asserts calls went through the wasm lexer
  and `lexWasmFailures() === 0`.

## Desktop (Tauri) CSP and how tests load it

- **Tauri CSP allows it already.** `ksav/app/src-tauri/tauri.conf.json:25` has
  `script-src 'self' 'wasm-unsafe-eval'` (WebAssembly compile/instantiate) and
  `connect-src 'self' ipc: http://ipc.localhost https://api.github.com`
  (same-origin `fetch` of the bundled `.wasm` asset). `ksav/policy/csp.txt:1`
  is the identical policy for the built browser/`ksav serve` HTML, and
  `src-tauri/build.rs` fails the build if the two differ. No CSP edit was
  needed; the policy already carried `wasm-unsafe-eval` for the wasm engine.
- **How tests load it.** The artifact is git-ignored build output at
  `ksav/app/src/lexpkg/ksav_lex_wasm.wasm`, produced by
  `node ksav/tools/lexwasmbuild.mjs` (`npm run build:lex` from `ksav/app`).
  `test/lexwasm.test.mjs` reads that file with `readFileSync` and calls
  `installLexWasm(bytes)` synchronously; the async `loadLexWasm` path is
  exercised with a `data:application/wasm;base64,...` URL so no server is
  needed; when the artifact is absent the test still passes on the fallback
  assertions (no wasm calls) and says so. The suite's esbuild build discovers
  `src/lexwasm.ts` automatically (no runner change). For CI to exercise the
  4,503-document parity block, run `npm run build:lex` before `npm test`;
  that wiring is not added in this prototype.

## Verification actually run (and what was not)

- Built the wasm module with `CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0
  CARGO_TARGET_DIR=~/.cache/ksav-crew/target nice` and
  `KSAV_WASM_LINKER=…/wasm-ld`: `✓ ksav_lex_wasm.wasm: 52.4 KiB`.
- `cargo test --manifest-path ksav/lex/Cargo.toml` (offline, own
  `target-lex`, `json` feature on): 1 passed, 0 failed.
- `rustfmt --check --edition 2021` on the three Rust files: clean.
- `npm run measure:lex`: parity equal on snippet + sefer, timings above.
- Focused test run after all edits:
  `node test/run.mjs lexwasm modulesurface plaintextcost deferred emacs boundary boot`
  → **818 passed, 0 failed** (plus `previewboot` skipped for missing `dist/`).
  `node test/rules/readers.mjs` → 7 passed, 0 red.
- `npx tsc --noEmit` in `ksav/app` completed with no diagnostics.
- Not run/completed: the full 220-file suite was attempted but another
  concurrent `node test/run.mjs` in this session rewrote `.tmp-test` while it
  was running, then it hit a `dist/`-dependent test and stopped early; its
  log (`~/.cache/ksav-crew/lexwasm-testsuite.log`) is contaminated
  and is not used as a gate. Earlier known-red counts in it (`documentation`
  command/oracle counts and missing `noteindexcost.test.mjs` paths,
  `compartments`, `asyncaction`'s `smartnav.ts:lookup`) predate this task or
  come from the concurrent rewrite; only the `loadLexWasm` asyncaction entry
  and the two modulesurface failures were caused by this work and are fixed.
- The engine crate itself (`ksav-engine` with typst) was **not** compiled or
  tested here: the task asked to build only what the measurement needs, and
  several other cargo builds were occupying the machine. The engine change is
  a verbatim extraction plus re-exports; `ksav-lex` compiles and tests with
  the `json` feature the engine uses.

## Recommendation: go, conditionally

**Architecture/correctness: GO.**
- One Rust lexer now serves both the engine and the editor (no second copy),
  and the prototype proves it can run synchronously on the main thread with
  no imports, no wasm-bindgen, no new toolchain, and a 22.2 KiB gzip module
  that compiles+instantiates in ~0.2 ms. Tauri's CSP already permits it.
- Parity is exact on snippets, a 650 K-unit sefer, and all 4,503 engine
  oracle documents. The `plainText` / `deferred.scan` switch is a clean seam
  with the TypeScript scanner still as fallback.

**Performance as wired today: NO-GO for claiming a speedup.**
- The raw wasm scan is fine (68.6 ms median vs TS 87.6 ms for lexical facts),
  and snippets are 0.076 ms vs 0.099 ms.
- But the full synchronous path is slower: `wasm+hydrate` 288.1 ms vs TS
  `scan` 117.9 ms on the sefer (2.4×), and the switched `plainText` 391.3 ms
  vs 216.9 ms (1.8×). The cost is the bridge: `decodeAnswer` (~69 ms,
  JSON-free but still object-allocating) plus `hydrateScan` (~173 ms,
  validating and copying every fact, plus `copyWire`). The TS path's
  `scanUncached` assembles directly without that validation/copy pass.
- Next step if the owner wants go: decode the binary ABI directly into the
  `Scan` facts (skip intermediate wire objects and the full validation/copy
  pass), then re-run `measure:lex`; or keep the wasm lexer for incremental
  window answers once the decoder is direct. Until then the TypeScript
  scanner should stay the fallback and the TS deletion should wait.
- Also worth deciding before deleting TS: engine `cargo check/test` for the
  re-export extraction, and CI `build:lex` before tests so the 4,503-doc
  parity block is a gate rather than a local check.
