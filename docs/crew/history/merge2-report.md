# Merge plan step 2 — fences and three builds

Commit: `9c2b2c4e` on branch `merge-fences` ("Fence the three builds and add the combined crate")

## Per item

- **girsa-only links no typst or fonts — DONE (fence + checked).**
  Already true in the tree: `cargo tree -p girsa-shell` has no `typst*`, no
  `krilla`/`usvg`/`resvg`/`fontdb`/fontconfig/syntect and no font asset in
  Girsa's Rust tree. Added the rule to `tools/builds.mjs`: the `girsa-only`
  build is `girsa/Cargo.toml -p girsa-shell`, read with `cargo tree --offline`
  and checked for Typst/font-stack crates and for `.ttf/.otf/.woff*` files or
  `include_bytes!`/`include_str!` font embeds. `--self-test` breaks it four ways
  and demands a red.

- **ksav-only links no girsa corpus, search, lane or link — DONE (fence + checked).**
  Already true: the ksav desktop/shell tree (which includes `ksav-engine`) had no
  `girsa-corpus`, `girsa-search`, `girsa-lane` or `girsa-link`. The rule denies
  every `girsa-*` application crate in that tree, not only the four named ones,
  and explicitly allows the seven `sefer-crates` shared contracts
  (`girsa-hebrew`, `girsa-ksav`, `girsa-post`, `girsa-ref`, `girsa-source`,
  `girsa-cite`, `girsa-alive`) because those are the seam between the two
  applications, not the library. `--self-test` breaks it with each of the four
  named crates, with `girsa-app`, and by selecting the wrong package.

- **wasm names no file system and no Girsa — DONE for our code and the built
  module's imports; one decision for the owner below.**
  What changed: `diagnostics::bundled_packages` is now native-only (wasm returns
  an empty list instead of a `read_dir` attempt); `packages_root`,
  `set_local_packages_root`, `local_packages_root` and `package_resolvers` are
  native-only with their re-exports and the `layout.rs` loop gate, because a
  browser tab has no package directory and no file-system resolver. The wasm
  rule checks the resolved wasm32 `cargo tree`: only `girsa-hebrew` is allowed
  among `girsa-*` (pure character tables from `sefer-crates`, not the Girsa
  application). A source walk over the modules actually compiled for
  `wasm32-unknown-unknown` (following `mod` declarations through
  `#[cfg(not(target_arch = "wasm32"))]` and `#[cfg(test)]`) refuses `std::fs`,
  `std::process`, `std::net`, `FileSystemResolver`, `current_exe`,
  `current_dir` and any `girsa_*` except `girsa_hebrew`. A built wasm module is
  checked in the wasm CI job: it must import no WASI/file-system function and
  import/export no name containing Girsa (`--wasm-binary`, with synthetic
  wasm self-tests for clean, WASI-fs, fs field, Girsa import and Girsa export).

- **The combined build runs with no corpus and says so — PARTIAL (headless
  combined crate); the window is step 4.**
  No combined crate existed. Added `both/` (its own workspace, `default` =
  `library` + `pen`, optional features so one-sided tools can build from the
  same manifest): it links the Girsa library crates
  (`girsa-app`, `girsa-corpus`, `girsa-search`, `girsa-lane`, `girsa-link`,
  `girsa-nearby`, `girsa-desk`, `girsa-mcp`, `girsa-export`) and `ksav-engine`
  in one binary. `both/tests/no_corpus.rs` runs both halves with an empty corpus
  directory: Girsa's `Shelf::open` returns `NoShelf`, `roots::look` produces the
  sentence naming `girsa-fetch`, `girsa-import`, `GIRSA_CORPUS` and the looked-in
  directory, the code is `no-shelf`, and Ksav compiles a document and produces
  SVG + PDF with no library present. Still missing: the combined Tauri shell,
  its frontend and the shared command surface (merge-plan steps 3 and 4).

- **Add a `cargo tree` check per build to CI, each shown to fail when broken —
  DONE.**
  `tools/builds.mjs` checks `girsa-only`, `ksav-only`, `wasm`, and `both`;
  `tools/builds.mjs --self-test` breaks every rule (plus the tree parser, the
  cfg-aware source reader and the wasm binary import reader) and demands red.
  CI has one new `builds` job (root `ci.yml`) running `--self-test`, the four
  checks, and `cargo test --manifest-path both/Cargo.toml --test no_corpus`.
  The existing wasm job now runs `node tools/builds.mjs --wasm-binary
  ksav/wasm/pkg/ksav_wasm_bg.wasm` after building the wasm engine. The CI job
  count in `ksav/README.md` moved from nineteen to twenty, which
  `ksav/app/test/docfacts.mjs` measures.

- **Plan items left for the one-window work (step 4):** the combined build's
  Tauri window, one frontend and one command registry; the combined crate here
  is the headless engine half only.

## What I ran / did not run

- Ran: `node tools/builds.mjs --self-test` (green), `node tools/builds.mjs
  --offline` (green: girsa-only 462 crates, ksav-only 488, wasm 296, both 465),
  `cargo tree --offline` for the builds through that script, `cargo metadata`
  indirectly only as cargo tree resolution, `cargo fmt --check` for
  `ksav/engine` and `both` (green; `cargo fmt` applied to `both`).
- Did **not** run any `cargo build/check/clippy/test`, `npm test`, `tsc`, or
  build the wasm module (per task rules; builds are batched later). So:
  - The Rust edits in `ksav/engine/src/{diagnostics,lang/prelude,layout,lib}.rs`
    and the new `both` crate are unverified by a compiler. They are small cfg
    gates and two path-dependency crates; `both/Cargo.toml` resolves in
    `cargo tree` (lockfile committed) but `both/tests/no_corpus.rs` is unrun.
  - The wasm binary import check has only been exercised on synthetic wasm bytes
    in `--self-test`, not on a real `ksav_wasm_bg.wasm`.

## Decisions for the owner

1. **`girsa-hebrew` in the wasm tree.** The browser speller needs the shared
   Hebrew character tables, and that crate lives in `sefer-crates` with a
   `girsa-` name. The wasm fence allows only that one `girsa-*` crate and denies
   the other six shared contracts and every Girsa application crate. If “names
   no Girsa” must be literal down to the crate name, `girsa-hebrew` needs a
   rename or move in `sefer-crates` (not touched here; another task is editing
   `sefer-crates` and Girsa #64).
2. **Upstream Typst transitives still pull file-system-capable crates into the
   wasm graph.** `typst-as-lib` brings `dirs`/`dirs-sys`; `typst-library`'s
   `syntect`/`two-face` bring `walkdir`/`same-file`; `fontdb` feature unification
   through `krilla-svg`/`usvg`/`typst-pdf` brings `memmap2`. They are compiled
   for wasm today. The fence therefore enforces “our wasm-compiled modules name
   no file-system API” and “the built module imports no WASI/file-system
   function”, not “no third-party crate with fs code exists in the graph”.
   Removing those would need replacing or vendoring `typst-as-lib`/changing
   Typst dependency features.
3. **The word “Girsa” in browser refusal strings.** The wasm engine's
   native-only service refusals deliberately say Girsa in their bilingual prose
   (`services.rs`); the binary fence checks import/export names, not string
   data. If the rule also bans that UI copy, it is a wording change to make in a
   design pass, not a code fence.
4. **`ttf-parser` in girsa-only.** Girsa gets `ttf-parser` through `lopdf`,
   which parses embedded fonts in a PDF to read its page count. It is a reader
   of the reader's own PDF, not a bundled font or Typst; the rule excludes it
   and checks font files/embeds separately. Say if “no fonts” should mean this
   crate too (then lopdf would need a different PDF path).

## UI needed (collected for the one design pass, no UI changed here)

- Combined window with no corpus: the source buffer should show Girsa's named
  `no-shelf` state — the sentence that says there is no shelf yet and names
  `girsa-fetch`/`girsa-import` and `GIRSA_CORPUS` (the same text
  `roots::Looked::said()` produces), with a way to point at a shelf and no dead
  controls; the text buffer must open, edit and compile regardless.
- The desktop Tauri combined shell and one command/registry surface for both
  buffers remain for step 4 (and step 3's command surface).

## Skipped / untouched

- No changes to `sefer-crates/` or Girsa's Source Packet code (#64).
- Did not touch `~/sefer-merge` or other worktrees; no push, gh, web
  or subagents.
- UI (none added; described above).
