# docx report — Word import moves into the engine (#442)

Worktree: `~/.cache/ksav-crew/w-docx`, branch `work/ds7-docx`.
Commit: `1d7ea8b7 fix(core): Word import moves into the engine, and the two direction rules become one (#442)`

Nothing was built, typechecked or tested (batched later, per the task rules). What did run:
`rustfmt` on `engine/src/docx.rs` (parse + format clean), `node --check` on every changed `.mjs`,
`node test/rules/readers.mjs` (7/7 green, 42 readers, 16 model), `node tools/imports.mjs`
(acyclic, 188 modules — down one with `docx.ts` deleted). `esbuild` is not installed in this
worktree, so the fences that bundle with it (owners, boundary, the unit suite) were **not** run;
two of them were hand-checked with plain `node` (below).

## What moved

| #442 item | what happened |
| --- | --- |
| zip + XML reading in the engine | New `engine/src/docx.rs` (registered in `lib.rs`). The hand-rolled zip reader (central directory, local header's own extra-field length, stored + raw-deflate entries via the `flate2` crate the engine already depended on — **no new crate**, no `Cargo.toml` change), the tolerant XML parser (the five entities + numeric, CDATA, comments, stray close tags ignored), and the conversion: paragraphs, headings via style name/`basedOn`/`outlineLvl`/id fallback, Title/Subtitle, alignment, run toggles through `w:rStyle` chains, vertAlign, line/page breaks, escaping through `escape::content` (the engine's own ten-character markup escaper), numbering.xml ordered vs bullet, nested-list flattening, footnotes/endnotes, tables (ragged rows padded), dropped tokens (`images`, `fields`, `sdt`, `nested list levels`, `endnotes became footnotes`). |
| `format` answers `docx → ksav` | `docformat.rs::format_request`'s `("docx","ksav")` branch: `text` is the `.docx` bytes in base64 (decoded with `assets::decode_payload`, made `pub(crate)` — one base64 grammar on the wire), the answer is `{body, text, dir, dropped}` like the Org answer, and every failure is a `Reply::fail` with a sentence (`format: not a zip file`, `format: no word/document.xml — is this a .docx?`, the ceiling sentence, a size a writer can read). |
| the app's import asks it | `app/src/fileui.ts`: `importWord` now base64-encodes the file and calls `backend.format(base64, "docx", "ksav")` through one `importThroughFormat(text, from)` shared with Org. `FormatAnswer` / `Backend.format` docs in `api.ts` say `text` is base64 for `docx`. `app/src/docx.ts` deleted. |
| tests carried to the engine | `engine/src/docx.rs` `#[cfg(test)] mod tests`: 31 tests porting every case of `docx.test.mjs` (XML elements/attrs/entities/stray close, paragraphs, headings, runs, breaks + unescaped command, escaping, lists, nested list, footnotes/endnotes, tables, dropped honesty, blanks, the central-vs-local extra-field zip trap) plus the Word half of `decompress.test.mjs` (bomb outside `only` never inflated, bomb in the read entry refused with its name and a readable size, lying archive refused by byte count not declared size, ceiling constants sane) and hostile-input cases (absurd nesting refused, non-zip / no-document / truncated archive are sentences). Also deflated-entry and localized/inherited/character-style heading cases that `rules/spellings.mjs` used to exercise. `test/docx.test.mjs` deleted. |
| two mostly-Hebrew rules → one | `docformat.rs::mostly_hebrew_ink` deleted; `from_org`'s `dir` and the new Word answer both call `docmodel::mostly_hebrew` (made `pub(crate)`), the `direction` service's rule. A new engine test (`the_formats_direction_is_the_direction_services_answer`) asserts `format` and `direction` agree on an English document made of structure — the exact case decision 2 named. |
| wasm build | No native-only API in `docx.rs` (std collections/io + `flate2`'s pure-Rust backend, already unconditional in `engine/Cargo.toml`), and `docformat`/`docmodel`/`assets` are already in the wasm lib. `format` is `Reach::All`, so the browser build answers it through the same `ksav_call` registry. Not compiled (batched later). |

## Fences lowered (the way 0608c407 did)

- `test/rules/ownership.mjs`: `formats` question's `view` is `[]` (Word in is the engine's now).
- `test/rules/expected.mjs`: the owners row `… what the document is in another format …` removed.
- `test/rules/owners.mjs`: `UNOWNED` 23→22. `UNOWNED_MODULES` stays 16 — `docx.ts` was never classified as a `model` module in `ownership.mjs` (it wasn't a reader of the grammar either), so that count genuinely does not move. Hand-checked with `node` against `ownership.mjs`: 27 questions, 22 unowned, 16 model modules, 16 in questions, every named module exists in `app/src`.
- `test/boundary.test.mjs`: `CONVERTERS = []`, `CONVERTER_LINES = 0` (the list and check stay so a new view converter must declare itself with a cap); header notes the retired mutant. `READERS` (grammar importers) stays 83 — `docx.ts` never imported the grammar. Direction check unchanged.
- `test/rules/readers.mjs`: unchanged — `docx.ts` did not match the reader population (`READS` regex); `node test/rules/readers.mjs` green.
- `test/mutants.mjs`: `boundary-converter-grows` retired with `docx.ts` (no file left to grow; comment records why); `wordimport-footnote-loses-its-tail` and `spellings-word-one-is-off` re-aimed at exact strings in `engine/src/docx.rs` with `rebuild: "build:engine"`. Exact strings verified present in the source.
- `tools/gate.mjs`: `editor-wordimport` moved from the `editor` group to `latex`, after the other engine-`format` checks, with `needs: { bin: "pandoc", built: "engine/target/release/ksav" }` (same pattern as the Emacs check's `{bin, built}`). `CHECKS` length unchanged (73). `node --check` passes.
- `test/rules/formats.mjs`: new `fromDocx(bytes)` helper (base64 into `/format`).
- `test/rules/docdir.mjs`, `test/rules/spellings.mjs`, `test/rules/wordimport.mjs`: no longer bundle `src/docx.ts` with esbuild; they ask `formats.fromDocx` (local stored-zip helper in `docdir.mjs`; `spellings.mjs` already had `docxOf`; `wordimport.mjs` checks `engineServer()` first).
- `test/channels.test.mjs`: the `docx.ts`/`org.ts` exemption from the source sweep removed (both deleted).
- `test/i18nkeys.test.mjs`: it was reading `src/org.ts` and `src/docx.ts` (both gone — `org.ts` was already gone from the previous commit, so this fence was crashing on a missing file); it now reads the dropped tokens from `engine/src/docformat.rs` and `engine/src/docx.rs`. Hand-run the same regex with `node`: 15 tokens found, all 15 have a `fileui.ts` label.
- `test/decompress.test.mjs`: Word end-to-end section and `DOCX_CEILING` removed (they moved to `docx.rs`); `SHARE_CEILING` assertions added so the numbers block still says something; `decompress.ts` drops `DOCX_CEILING` and its header says one route is left (the share link).
- `test/zip.test.mjs`: the zip writer's read-back now uses a small independent stored-entry reader written in the test file, since the view's unzip is gone. Keeps crc32, Hebrew names, byte-for-byte round trip, determinism, empty archive.
- `test/importui.test.mjs`: the valid-Word block skips out loud when `engineInBundle()` is false (as the Org block already did — Word now needs the engine); broken/empty `.docx` refusals still run in both builds. Removed the now-unused `noEngine` constant and updated stale comments.
- `test/prohibitions.test.mjs`: comment only (docx route moved to the engine; scope is `.ts/.mjs`, no rule change).
- Comment-only touches: `zip.ts`, `decompress.ts`, `api.ts`, `docdir.mjs`, `wordimport.mjs`, `boundary.test.mjs`.

## Decisions taken (worth a look in review)

1. **Wire shape for binary**: kept the `format` request shape `{from, to, text, markup?}` and carried the `.docx` bytes as base64 in `text` rather than adding a `bytes` field. It needs no `api.ts` signature change in `backend.format` (only doc comments), reaches all three transports unchanged, and `docformat.rs` documents it.
2. **`dir` on the Word answer**: `docx → ksav` returns `dir` computed by the one shared rule (`docmodel::mostly_hebrew`), same as Org; `fileui.importAs` still asks `docs.inferredDir` of the converted body as before, so direction is still one ask for every route.
3. **Hostile input**: added caps the JS reader did not have — XML nesting > 1024 or elements > 2,000,000 is a sentence, every offset arithmetic is `checked_add`, and the archive never reads past its length. This is a deliberate addition (a wasm panic poisons the module); it cannot change a legitimate WordprocessingML file. The `unzip` iteration breaks on a central entry that cannot fit rather than panicking.
4. **Duplicate-dropped order** preserved (`note_dropped` keeps first-mention order, same as the JS `Set`).
5. **Endnote/footnote styles quirk preserved**: the JS reader read footnote and endnote bodies with an empty styles map (the default parameter), so `docx.rs` does the same rather than "fixing" it silently.

## Unsure to compile / not verified

- No `cargo build`, `cargo check`, `cargo clippy`, `cargo test`, `tsc` or `npm test` was run (rules). The Rust was read against real signatures and `rustfmt` parsed every changed file, but the compiler has not seen it. Spots most worth a first look:
  - `engine/src/docx.rs` — new file, never compiled; the tests use `flate2::write::DeflateEncoder` and `crate::docx::tests::stored_zip` (shared with `docformat.rs`'s test module) which are cfg(test)-only.
  - `docformat.rs::format_request`'s `docx` arm (`let body = word.body;` partial move then `word.dropped`).
  - `docmodel::mostly_hebrew` is now `pub(crate)`; `docformat` calls it.
  - `assets::decode_payload` is now `pub(crate)`; no behavior change.
  - `fileui.ts::base64Of` is a plain loop (not a spread), `btoa` is in the DOM lib.
- `test/rules/owners.mjs`, `boundary.test.mjs`, and the whole unit suite need `esbuild` (absent in this worktree) — unrun. Their edited arithmetic/comments were hand-checked.
- `rules/wordimport.mjs`, `rules/docdir.mjs`, `rules/spellings.mjs` now need the release engine binary at run time; the gate puts `wordimport` in the `latex` group with `RELEASE_ENGINE` like the other two. In the `editor` job they still run (tree `editor`) after `editor-mutants` has built the engine, same as the checks 0608c407 moved.
- The new mutants' exact source strings are in `docx.rs` today (`        for p in kids(note, "w:p") {`, `    !matches!(v, Some("0" | "false" | "off" | "none"))`); a later rustfmt/refactor of those lines makes them "out of date" (a survivor by design, as with the other engine mutants).
- **HTTP body ceiling**: the server's default body cap is 64 MiB while the docx entry ceiling is 48 MB / 128 MB total, and base64 adds a third — a very large `.docx` near the ceiling could be refused by a served build's body cap before the engine sees it. wasm and desktop (`ksav_call`) are unaffected. Not changed here (the cap is a knob documented in `knobs.rs`); noting it as a known edge.
- `cargo fmt -- --check` in `engine` already reports diffs in pre-existing files on this branch (`docformat.rs`, `docmodel.rs`, `docnodes.rs`, `edits.rs` were unformatted before this commit — verified by restoring them and re-running the check). I left that churn out; `docx.rs` is rustfmt-clean.

## UI needed (collected for the design pass — none was built)

- Nothing user-visible changed. Importing Word was already an async menu route with an "importing…" status and the same held import report (`imported` / `importedWithGaps`), and the engine's refusal sentence (`format: …`) is shown by the existing `importAs` failure path exactly as Org's refusals already are.
- One behaviour a wire-bundle build sees: in a build with the engine at the other end of a wire and no server running, Import from Word can no longer succeed locally (it is the engine's answer now, like Org); on the offline wasm bundle and the desktop shell it works without any server. No UI change needed, but worth saying in the release notes if the wire build is shipped that way.
