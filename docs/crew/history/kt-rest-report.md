# kt-rest report

Worktree: ~/.cache/ksav-crew/w-kt-rest (branch work/kt-rest)
Files fixed: structure smartnav deferred lints importui browserlang runner silent skips documentation asyncaction modulesurface
Verified: `node test/run.mjs structure smartnav deferred lints importui browserlang runner silent skips documentation asyncaction modulesurface` → 14 files, 1115 passed, 0 failed.

## Real bugs found (code)

1. **Section home for note bodies was broken after #444** (deferred.ts / notes.ts / noteschooser.ts).
   `cff9689d` replaced the local `headingsFromScan(spans)` with the shelf read `headings(text)`. `fileBody` calls it synchronously over the text *after* the marker was inserted, a text the shelf has never been asked about, so it always answered the conservative `[]` and a note with `noteBodyHome: "section"` silently fell back to filing at the foot of the file (same for `createBody`, `insertDeferred`, etc. when passed `"section"`). Fixed by splitting the pre-filing step of `applyPick` into `preparePick`, awaiting the engine's `headingedit headings` answer for that exact text in `applyNotePick` (`rememberedNow`), and threading the rows through `applyPick` → `fileNewBody` → `fileBody`.

2. **A bare `void applyNotePick(...)` in the notes chooser** (`noteschooser.ts`, from `39913792`'s type/lint fix) could leave an unhandled rejection. Now goes through `voidAction("general", …)`, keeping the asyncaction fence true without inventing an inventory entry.

3. **`tagselect.ts` swallowed its tag ask with no `// silent:` reason** (`0f53a2c7`, #442), breaking the silent-catch rule. Added the reason. The catch ledger in `test/silent.test.mjs` was stale at 54; it is now 56 with both increases recorded (the store staleness catch from `746e83e1` was also never counted).

4. **`hiding.ts` still exported `BLOCK_OPEN`/`BLOCK_CLOSE` that nothing reads**, and five values were exported though only their own file used them (`ALIGN_EDGES`, `NOTE_COMMAND`, `adoptPageSetupAsDefault`, `noteChosen`, `paragraphStyleAt`). Removed the dead constants and made the five file-private. (The old `hiding.test.mjs` was deleted with its rule tests in `dcafb7bf`; the surviving mark invariants now have `test/hiding.test.mjs`.)

5. **Rust skip fences**:
   - `engine/tests/parallel.rs` (3 tests) and `engine/tests/parse_fuzz.rs` (2 tests) honour `KSAV_REQUIRE_TEX` / `KSAV_FUZZ` / `KSAV_FUZZ_COMPILE` without refusing it in CI. Added `assert!(std::env::var_os("CI").is_none(), …)` guards.
   - `engine/tests/note_oracle.rs::every_indexed_row_slices_its_own_text_and_names_its_parent` could skip every case and pass. Added a checked-row floor (`checked >= 1`).

## Tests proved stale by deliberate changes

- `test/deferred.test.mjs`: section-home block now installs the engine's heading rows for the post-marker text (as `applyNotePick` does) instead of relying on the deleted local reader.
- `test/lints.test.mjs`: two hand-written `brackets analyze` stub answers named positions outside the fixture (`healAt 14/27` on a 25-char doc; `14` on a 14-char doc), and the combined-repairs expectation forgot the `#הערות_מדורגות()` line that `renderAllNotes` writes. Corrected the stub positions and the expected text; no assertion removed.
- `test/structure.test.mjs`: `structureAt`/`whereAmI`/`availableAt` are shelf reads (`edits.remembered`) and the stub handlers were called with the wrong argument position. Warmed the shelf (awaiting `settledEdits()` between asks) and fixed the stub handlers; also asserted a genuinely disabled operation (`list.bullets`) instead of relying on an un-warmed false.
- `test/smartnav.test.mjs`: insertion is the engine's `insertedit plan` (async, #444); added the `insertEdit` stub answer and awaited `settledEdits()` after clicking Insert.
- `test/documentation.test.mjs`: regenerated the marked counts with `node tools/doc-counts.mjs --write` (gate is 78 checks now), updated `HANDOFF.md` to 78, and pointed `ksav/README.md` at `app/src/bracket-lint.ts` (the deleted `app/src/brackets.ts`).
- `test/browserlang.test.mjs`, `test/importui.test.mjs`: their skip branches returned with zero assertions, which `runner.test.mjs` rightly counts as a failure. Each skip now asserts what was absent (no `dist/`, or a browser skip that names the missing browser).

## New coverage

- `test/hiding.test.mjs` — the three mark spellings `hiding.ts` still owns.
- `test/settingsdrawer.test.mjs` — the `wireSettings` guard, registration, and that `main.ts` registers every `DrawerWiring` member.

## Not run

Per the brief: no cargo, no builds, no full suite, no browser. The Rust edits were checked by reading only (not compiled). `browserlang` and `importui` skip here (no `dist/`, no Chromium) and assert their skip reason; their browser assertions were not run.

## UI needed

None — no new buttons or screens.
