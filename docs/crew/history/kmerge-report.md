# Kmerge report — the seven finished writer branches merged into `work/kmerge`

Worktree: `~/.cache/ksav-crew/w-kmerge`, branch `work/kmerge`.
No UI changes, no push. **No `cargo build/check/clippy/test`, `npm test`, `tsc` or build was run** (writer-only rules; memory is short, the batch compiles this tree later).

## Merges, in the order asked

Each is a `git merge --no-ff` commit on `work/kmerge`:

| branch | merge commit | result |
| --- | --- | --- |
| `work/ds14-docxout` | `4409a9d0` | conflicts resolved (see below); new engine export writer + app wiring in |
| `work/ds14-settings` | `d78d8846` | clean auto-merge |
| `work/ds15-uat2` | `59a9ed40` | duplicate-work conflicts resolved (see below) |
| `work/kmisc` | `35432ce6` | clean auto-merge |
| `work/klink` | `a744558c` | clean auto-merge |
| `work/kgen` | `548ac2b3` | clean auto-merge (gate count 76 → 77 updated in the pages) |
| `work/kquery` | `40607592` | clean auto-merge |

Follow-up fix commit after the merges:

- `383bf287` — `fix(tools): bench-structure measures the note rows, not the outline that left the view (#442)`: `ksav/app/tools/bench-structure.mjs` still called the deleted `lang.outlineOf`; it now measures `notesOf` over the scan in hand and says the outline half moved to the engine's `outline` service in #442.

## What was resolved and checked per merge

### `work/ds14-docxout`

- **Name collision between two Word modules.** `97b992f7` already carries the Word **reader** at `engine/src/docx.rs` (from `work/ds7-docx`), while this branch added a Word **writer service** at the same path. Kept the reader as `docx.rs` and renamed the writer service module to **`docxout.rs`** (`lib.rs` has both `pub mod docx;` and `pub mod docxout;`; `services.rs` points `/docx` at `crate::docxout::docx_request`).
- **Generated service tables** were regenerated from the merged `facts.gen.json` (47 services = HEAD's 44 + `docx`, `odt`, `epub`) with `node tools/emit-services.mjs` and `node tools/emit-emacs.mjs`; `--check` reports both up to date.
- **`ksav/app/src/exports.ts`** conflict: unioned the two `api` type imports (`ShemosRules` from HEAD + `DocxAnswer`/`EpubAnswer`/`OdtAnswer` from the branch). The rest auto-merged (branch's package writers + HEAD's `format`-service dialect exports).
- **`ksav/app/test/exports.test.mjs`** conflict: kept HEAD's `formatBackend` helper and merged the branch's `ZIP64` + extended `backendThat` (with `format` answering text for the HEAD tests plus `docx`/`odt`/`epub` package mocks).
- **`ksav/editors/emacs/README.md`** conflict: service sentence updated to **forty-seven** (matches the 47-row table and 47 elisp registry rows); HEAD's wording kept over the branch's stale "twenty-six".
- `engine/src/docx.rs` add/add conflict: resolved to HEAD's reader; the writer lives in `docxout.rs`.
- `facts.gen.json` merged cleanly (has HEAD's `docx_dropped` plus the three new services); `node --check` on changed JS/MJS and `rustfmt --edition 2021 --check` on all added/changed Rust files parsed clean.
- **Stale reference found and fixed during the merge set**: none in app callers; `emit-services --check` / `emit-emacs --check` pass. (The stale `bench-structure` caller was from the later `kquery` merge, fixed in `383bf287`.)

### `work/ds14-settings`

Clean auto-merge. Checked for stale callers of the deleted `panes.nodeById`, `Leaf.zoom` and `panelviews.pickedDestination`: none left in `src/`, `test/` or `tools/` (only the new `panesreach` fence's own prose names them). `DestinationId` is still used in `panelviews.ts`, so no unused import. `node --check` on the two new/changed tests: clean.

### `work/ds15-uat2`

This branch re-did work that is already in `97b992f7` under different commits (the UAT footer fix, the earlier shortcut watcher), and adds the new `shortcut.rs` startup launcher check and the workbook-heading checks. Resolved:

- **`CONTRIBUTING.md`, `HANDOFF.md`, `ksav/README.md`**: kept HEAD's 76-check claims (with the `gateChecks` markers).
- **`ksav/tools/gate.mjs`**: kept HEAD's block and took the branch's updated `editor-shortcut` name/why/comment (the shell's launcher check is now watched); no duplicate check id; still 76 checks at this point.
- **`ksav/app/test/rules/uat.mjs`**: based on HEAD's newer file (watch arrays, `closedOf`, richer shell-leftover detector) and added the branch's workbook checks (`SECTIONS = 15`, top-level level-1 headings are `1.`…`15.` in order, last is `Conclusion`). Updated row 28 to HEAD's richer row shape with `carrier: "nothing"` and a note saying the shell now reports a stale `.desktop`/`.lnk` at startup (`src-tauri/src/shortcut.rs`), replacing HEAD's now-stale "a stale `.lnk`/`.desktop` repair is unfiled".
- **`ksav/app/test/rules/shortcut.mjs`**: took the branch's expanded version (11 checks, superset of HEAD's 10: adds `shortcut.rs` launcher checks and log-line checks); verified the strings it looks for exist in the merged `shortcut.rs`, `lib.rs`, `docs/troubleshooting.md`, and that `editor-shortcut` is still a gate check.
- `docs/troubleshooting.md` auto-merged with HEAD's page plus the branch's new stale-shortcut log line; `shortcut.rs` and `lib.rs` wiring auto-merged; `engine/tests/model.rs` gained the branch's acceptance-document test. `node --check` on the rule files and `rustfmt --check` on `shortcut.rs`, `lib.rs`, `model.rs`: clean.

### `work/kmisc`

Clean auto-merge. Checked the deleted `plaintext.ts` references and `motionKeymap` have no production/test callers left; `KEY_ALIASES` exists in `bindings.ts`; `node --check` on the touched `.mjs` files: clean.

### `work/klink`

Clean auto-merge of `engine/src/linked.rs` only. `rustfmt --edition 2021 --check` parses clean. (New Rust tests written but unrun.)

### `work/kgen`

Clean auto-merge. Gate is now **77 checks** in `gate.mjs` and the four `gateChecks` pages (`CONTRIBUTING.md`, `HANDOFF.md`, `ksav/README.md`, `docs/your-first-change.md`); `HANDOFF.md:12`'s "76 checks" is the dated historical pass note, not the live count. `node --check` on `grammarwalk.mjs`, `generated.mjs`, `corpus.mjs`, `gate.mjs` and `rustfmt --edition 2021 --check tests/parse_fuzz.rs`: clean.

### `work/kquery`

Clean auto-merge. Checked all symbols the branch deleted (`outlineOf`, `startsItsLine`, `lineStartOf`, `marksIn`, `marksOf`, `classesIn`, `ownWords`, `unquote`, `tagAtOpener`, `tagContaining`, `tagAroundCaret`, `tagOf`) for stale callers across the merged tree: the only one left was `ksav/app/tools/bench-structure.mjs` (fixed in `383bf287`). `ksav-lang.ts` and `marks.ts` imports all still have uses (`OutlineRow` type kept in `ksav-lang.ts` and structurally identical to `api.ts`'s; `panelrows.ts` still imports the former, `rowlists.ts` the latter); `rowlists.ts`'s `renderOutline`/`renderMarksPane` async callers in `main.ts` all updated. `node --check` on the changed `.mjs` files: clean.

## What was actually run

- `node --check` on every changed/new `.mjs`/`.js` file in the range (`97b992f7..HEAD`) — all clean.
- `rustfmt --edition 2021 --check` on every changed/new `.rs` file — parse clean (no type checking, by rule).
- `node tools/emit-services.mjs --check` and `node tools/emit-emacs.mjs --check` — both "up to date".
- A tiny inline node read of `UAT.ksav` confirming the 15 numbered level-1 headings plus `Conclusion` that the merged `uat.mjs` check asserts.
- `git diff --check` (no whitespace errors); no leftover conflict markers anywhere.

**Not run:** `cargo build/check/clippy/test`, `npm test`, `tsc`, esbuild, the gate, or any browser/UAT run. All Rust tests and app tests from these branches remain written-but-unrun; the batch build is the first compiler check.

## UI needed — collected from every merged branch's report

No UI was changed by the merge. Below is every item the branch reports recorded for the one design pass, collapsed so nothing is lost.

### docxout (initial `#482` report, `docxout-report.md`) — UI work it deliberately did not do

1. Switch `exportWord` in `app/src/exports.ts` from `reflowableHtml` + `wordEnvelope` to `runtime.backend.docx(runtime.docText(), docConfig(), requestAssets())`, decode `docx_base64` to a `Blob`, and hand over `<fileStem>.docx` with MIME `application/vnd.openxmlformats-officedocument.wordprocessingml.document`. *(Implemented by the branch's follow-up commit `8d4153e3` in `work/ds14-docxout`.)*
2. Change the menu label/description from the HTML-in-`.doc` wording to a real Word document (`.docx`); review/replace the `wordIsHtml`, `wordNoHtml`, `wordFlattenNote`, `wordKeepsEverything`, `wordLosesSide/Section/File` labels and status strings together, because "saved is HTML that Word converts" is no longer true. *(Label/dictionaries updated to `Word (.docx)` in `8d4153e3`; the broader wording review remains a design-pass item.)*
3. Map the service's `warnings[]` (`feature`, `detail`, optional `line`) to the status line / warning surface, replacing `wordDegradations`'s document-scan approach. Warning features emitted: `note channel`, `region note`, `nested note`, `region shown`, `parallel text`, `Typst source`, `<Engine> escape block`, `#<command>`, `image`. *(Status line + warning tooltip wired in `8d4153e3`.)*
4. Decide what `copyForWord` should do: the clipboard route still writes HTML for pasting into an open Word document; either keep that as a stated HTML paste or offer the generated `.docx` as a file. Keep `wordCost`'s "everything crosses over" wording in mind — with real footnotes the apparatus statement changes. *(Decided in `8d4153e3`: kept as a stated HTML paste; remaining wording review is a design-pass item.)*
5. `app/src/exports.ts`/i18n edits were deliberately deferred to the follow-up; included above.

### docxout2 (`docxout2-report.md`) — still for the design pass after the menu entries were added

1. Labels sit in the File → Export group as `OpenDocument text (.odt)` and `EPUB book (.epub)`, order PDF, Word, Copy for Word, ODT, EPUB, HTML, …; labels and the status sentences (`odtWrote`, `epubWrote`, shared `exportWarnings`/`exportFailed`) exist, but short descriptions/tooltips (if the menu has per-item hints elsewhere) are not written.
2. Icons: `file-text` (shared with plain text) and `book` (shared with `#תת_שער`) were chosen because both are already in the Tabler subset; the design pass may want distinct ODT/EPUB icons (add a name to `ICON_OF` and run `node tools/icons.mjs`).
3. Whether the status line for an EPUB/ODT with warnings should also mention that the file is still complete — today it reuses the generic `exportWarnings` sentence.
4. `copyForWord` stays an HTML paste and says so; no `.odt`/`.epub` clipboard route was added.

### uat2 (`uat2-report.md`)

- **#483:** none — acceptance document and its checks.
- **#481:** an in-app surface cannot catch the case the complaint names: when the shortcut points at a deleted target, the application never runs to show anything. What was added is the log line (same channel as the stale `ksav://` warning). If the design pass wants a visible surface, candidates are:
  - a note on the installer's finish page or in the release notes telling the writer to reinstall if the shortcut does nothing (the remedy is already in `docs/troubleshooting.md`);
  - on the next start by another route, a small one-time notice (status line or diagnostics entry) when a stale shortcut was found — the string is already produced by `shortcut::stale_warning`; it would only be visible after Ksav has been started some other way, since a stale shortcut cannot start it.

### kmisc (`kmisc-report.md`)

- **#373:** none — readers already show the engine's words; no surface changes.
- **#164:** none — keybinding resolution, no screen.
- **#126:** no new button or screen added. Note for the design pass: the original semantic `sourceMotions` setting row is deliberately gone (deleted in `63155dfd`); the existing writer/source mode line is the surface that replaces it. If the owner's hands-on check of writer mode says the stops are wrong, that is a behaviour decision first, not a new control to add blindly. `ksav/app/test/rules/uat.mjs:127` still carries the note "tracked by #126 (open)" — accurate until the issue is closed.

### settings (`settings-report.md`)

- None. No user interface or behaviour was changed by that branch.

### klink (`klink-report.md`)

1. **Linked commentary panel/command** opened on the commentary document:
   - choose Box A (base text): another open document, a shelf/library document, or the whole/part of the current document; when another document is chosen the client sends its text as `base`;
   - show Box B's units (opening heading/anchor, first words), each with an editable **ordering title** — including titles that are not displayed and fall back to anchor/heading; this is the `linkers` array;
   - show **preview** before applying: `moved` count, resulting text/diff, and the `unlinked` list (with key/source: dangling vs orphan) so users can fix a typo before sorting; orphan units visibly shown as going last;
   - **scope** control (whole document / current section / selection → `scope.from/to`), **level** selector for unit boundaries when headings are nested;
   - **footnote-interweave toggle**: `reserve` ("at the page foot, interleaved", default) vs `append` ("collected at the end"), plus channel-name field; show the `#ערוץ(…)` declaration line and state that base note numbers do not change. Store the choice as a document setting (so re-sorting does not have to re-ask) and record the flag value in the **undo entry** name/message, so a re-sort that flips interleaving is a visible, undoable step;
   - apply as an undoable edit with the count.
2. **Transfer headings** companion action on the sorted commentary:
   - base text shared with the panel; **levels** checkboxes/multi-select (`levels: [2]` etc.), base **scope** range, **level shift** control (clamped 1..9), preview of `inserted` headings (text/level) and `skipped` units;
   - **Regenerate** command to re-run from edited A; explain the `// ksav:from-source` marker (one-time copy, not live sync) and that later sorts will not read copied headings as titles;
   - optionally expose `outlined` as a UI choice if a design decision is made to keep transferred headings out of `#תוכן`.
3. **Localization/status text** in `i18n-he.ts`/`i18n-en.ts`, and a browser/UAT journey for sort → preview → apply, unlinked/orphan display, reserve vs append, transfer/regenerate, and undo showing the interweave flag.

### kgen (`kgen-report.md`)

- None. No buttons, screens or view changes — database/rules/gate/docs only.

### kquery (`kquery-report.md`)

- **Outline and marks panes**: both now ask the engine asynchronously and drop an answer for a text the writer has typed past. There is no loading/pending row, so a pane opened before the first answer draws empty for one round trip. A subtle pending state (or keeping the last list with a faded marker) is a design choice.
- **Tag selection by key**: `Mod-Shift-[` / `Mod-Shift-]` read a cached `containing` tag refreshed 120 ms after the caret settles. Right after a caret move the key declines until the answer lands; a pending indicator or an optimistic async selection is the UI follow-up. Clicks on an opener already ask directly and select when the answer arrives (after `preventDefault`).
- **Tag click on an opener**: the selection lands one engine round trip after the click; no visual feedback in between.
- **`notes` row when it is migrated**: the notes pane and every synchronous `notesIn` reader will need a pending/empty state for the same reason; no UI change was made in this pass.

## Notes / not done

- No UI surfaces, buttons, screens, menu entries or i18n strings were added by this merge task beyond what the merged branches already carried; the list above is for one design pass.
- One small non-compiler staleness left for a later content pass (not changed here): `ksav/app/test/rules/uat.mjs` row 22's note still describes the old `.doc` contract ("still writes .doc … asks whether the owner wants a real .docx"), which the merged `docxout` branch has now made real.
- No push, no `gh`, no web, no subagents, no `.comtai/` commit.
