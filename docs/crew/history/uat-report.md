# UAT audit report — work/ds10-uat (22 December 2026)

Audited `UAT.org` and `UAT.ksav` against the tree in
`~/.cache/ksav-crew/w-uat` at `b3228974` + the commits below.

Method: read every line, map it to the checks and issues in
`~/.cache/ksav-crew/pi/all-issues.json`, and run the checks that can
run without a product build. The writer-only rules forbade `cargo build/test`,
`npm test` and `tsc`; no cargo process was started. Engine checks ran with the
existing binary `~/ksav/ksav/engine/target/release/ksav` (built from
`ec790290`, before this branch's 26 commits), so their engine-side results are a
best-effort check of the tree, not a fresh build. Browser rules ran against a
`dist/` built from this tree's `src/` with `VITE_WASM=1`; because no cargo was
allowed, the wasm module was taken from `w-measure`'s `src/wasmpkg`
(`c47244e4`, 15:04). That module is close but not identical, and the machine had
several cargo jobs and a full `node test/run.mjs` from another worktree running
during the browser runs.

Commits added on `work/ds10-uat`:

| commit | what |
| --- | --- |
| `1a24c7d8` | `test/rules/toggles.mjs`: UAT 3 — mode line names the mode; mode menu marks the current row; switching moves both |
| `c86b72b4` | `test/rules/toggles.mjs`: UAT 6 — typewriter on adds `data-typewriter`+padding, off removes both, off before/after identical |
| `9748cf93` | `test/exports.test.mjs`: UAT 18 — the PDF route asks the desktop save dialog, with PDF filter/extension/bytes |
| `a579d0aa` | `test/shellmenu.test.mjs`: UAT 27 — docs row glyphs are named (`glyphBtn` title/aria) and the legend names ⧉ ⌄ × in he and en |
| `aa6e00f8` | `test/rules/uat.mjs`: every row names its watcher check(s), all closed issues, and carrier; no open issue + no check is red; rows 9/10 → #480, 22/28 `unfiled` |
| `0f537613` | `test/rules/typfile.mjs`: its size complaint is UAT 21, not UAT 22 |
| `170af6b8` | `test/rules/scroll.mjs`: wait for the new text's compile before measuring (fixes false red under load) |
| `6beb9bbb` | `test/rules/direction.mjs`: open a visible preview pane and give the 276 KB English doc a 120 s compile budget (fixes hidden-button / 20 s timeout false red) |

## UAT.org — every complaint

| line | complaint (short) | check(s) | issue | happens today |
| --- | --- | --- | --- | --- |
| 1 | preview jumps to bottom when scrolling up / caret at end | `browser-scroll` (`scroll.mjs` UAT 1), `caretfollow.test.mjs`, `scrollmap.test.mjs` | #119, #402 closed | no — `scroll.mjs` 9/9 passed after `170af6b8` fixed its stale-pages wait (UAT 1, 32, 33 checks all pass); `caretfollow` 31/31, `scrollmap` 109/109 |
| 2 | clicking a heading pushes page down | `firstlook.mjs` (#345), `.github/scripts/acceptance.mjs` UAT 2 block (#211) | #134, #345, #211 closed | no known — check exists; not executed this session (acceptance needs an embedded build) |
| 3 | prose-mode A button always blue / cannot tell if on | `toggles.mjs` UAT 3 (new), `chrome.test.mjs` §9, acceptance UAT 3 block | #134 closed; prose mode deleted in #253 | no — `toggles` 25/25 passed, including the three new UAT 3 checks |
| 4 | Import from Org fatal crash | `fileactions.mjs` (`importOrg` from every state), `importui.test.mjs` | #134 closed | no — `fileactions` picker/fresh · open/importWord/importOrg passed; unit not run here |
| 5 | shortcuts do not work on an English/Hebrew-mixed layout | `keylayout.test.mjs`, `bindings.test.mjs`, acceptance UAT 5 block | #134 closed; **#164 open** (punctuation/Alt half) | no for letters/digits — `keylayout` 35/35, `bindings` 43/43; punctuation/Alt gap tracked by #164 |
| 6 | settings scroll too fast; typewriter looks on when unchecked | `toggles.mjs` UAT 6 (new), `scrollpolicy.test.mjs`, `prohibitions.test.mjs` (#170), acceptance step 18 | #120, #170 closed | no — `toggles` UAT 6 passed; `scrollpolicy` 31/31; `prohibitions` 108/108 |
| 7 | shortcut to leave a bracket / all brackets, optionally next line | `brackets.test.mjs` (`moveOutTarget`); `moveOutOfBracket*` actions/bindings exist | #121 closed; marked `wish` | not a bug — wish implemented; `brackets` 64/64 |
| 8 | Hebrew typing caret sits on wrong side (feels LTR) | `direction.mjs` (caret side), `bidi.test.mjs` | #122 closed | no — `direction.mjs` 12/12 passed after `6beb9bbb` opened a visible preview pane and let the 276 KB doc compile (source, preview and caret all ltr for photography2, rtl for the Hebrew docs) |
| 9 | no way to make a new paragraph inside a note | `typing.mjs` check 7 (Ctrl+Enter), `structure.test.mjs` | #123 closed; **#480 open** (also names line 9) | no in the tested source/paragraph path — `typing` 22/22; the writer-view footnote complaint is tracked by #480 |
| 10 | Enter in middle of footnote in a list writes `פריט` | `typing.mjs` check 3, `lists.test.mjs` | #134/#123 closed; **#480 open** (also names line 10) | no in the tested path — `typing` 22/22, `lists` 126/126; writer-view note issue #480 open |
| 11 | error message when clicking red is covered by preview | `diagnostics.mjs`, `covered.mjs`, acceptance step 19 | #124 closed | no known — checks exist, not executed this session (diagnostics/covered are heavy); source region is in layout, not overlay |
| 12 | cannot type `]` to close an auto-inserted `[` | `typing.mjs` check 6, `brackets.test.mjs`, acceptance UAT 12 block | #134 closed | no — `typing` 22/22, `brackets` 64/64 |
| 13 | File → Open crashes | `fileactions.mjs` (Open from fresh/typed/emptied/imported) | #125, #398 closed | no — `fileactions.mjs` completed 245 passed, 1 red: the `picker · fresh` window's first menu click hit a 30 s timeout (below); Open passed in the typed/imported/refusing windows and in replacing-window runs |
| 14 | enhancement: cursor movement skips Typst markup | none (enhancement) | **#126 open** | tracked enhancement — no check required |
| 15 | Save As crashes | `fileactions.mjs` (Save As in picker/download/refusing worlds + save again) | #125, #398 closed | no — Save As + save again passed in the typed, emptied, imported, download and refusing worlds; the shared `picker · fresh` window aborted on its first menu click before its actions (245 pass overall, 1 red window above) |
| 16 | Import from Word crashes | `fileactions.mjs` (`importWord`), `importui.test.mjs`, `wordimport.mjs`, `spellings.mjs` | #134 closed | no — fileactions `importWord` passed in all windows it reached (245 pass overall); `wordimport` 112/112, `spellings` 19/19 |
| 17 | copy-a-link error with no Girsa is cryptic | `girsaabsence.test.mjs`, `share.test.mjs`, `messagekeys.test.mjs` | #134 closed | no — `girsaabsence` 34/34, `share` 38/38, `messagekeys` 3/3; every no-Girsa route says `girsaNeedsApp` in a sentence, share says `shareNoHost` |
| 18 | PDF export gives no destination picker | `exports.test.mjs` §12 + new UAT 18 PDF test, `chrome.test.mjs` save-export command | #127 closed | no — `exports.test.mjs` 115/115 after the new PDF desktop-dialog check |
| 19 | many ways to make a new document; confusing | `header.test.mjs` (labels, one home per action), `opening.test.mjs` (Emacs `openIn`) | #128 closed | no — `header` 59/59, `opening` 33/33 |
| 20 | txt has extra breaks/slashes; same in md/org | `uatlive.mjs`, `markdown.test.mjs`, `exports.mjs` | #129, #388, #439 closed | no — `uatlive` 84/84, `markdown` 101/101, `exports` 128/128 |
| 21 | exported Typst file is outrageously large | `typfile.mjs` (whole vs compact, prelude budget), engine `assemble.rs` | #130 closed; **#306 open** (package migration) | for default self-contained export yes by design (fileactions wrote 563,275 B for a short typed doc and 563,184 B for an empty one, status states size and `typfile` tests it); compact export writes 562,164 B prelude + 1,133 B body; `typfile` 50/50 (old engine binary) |
| 22 | Word export saves `.doc`, not `.docx` | `exports.test.mjs` asserts the `.doc` contract | #131 closed as documented HTML-under-`.doc` contract; **unfiled issue written** | **yes** — menu/file/MIME/status still `.doc`; check enforces it rather than fixing it (see `uat-issues.md`) |
| 23 | exported HTML is LTR | `htmlexport.mjs` (`<html dir>` and `lang` over corpus) | #132, #410 closed | no — `htmlexport` 112/112 (old engine binary) |
| 24 | endnote too close to end of text in Article template | `linegaps.mjs` (template article / article-en and corpus) | #424 closed (row was missing `closed: 424`) | no — `linegaps article` 2/2 pass (1.16 gap; binary is 21 Dec, after the 20 Dec #424 fix) |
| 25 | document name vs file name confusing | `header.test.mjs` (`docTitle`, labeled file line/state) | #128 closed | no — `header` 59/59 |
| 26 | New/Save As duplicated between Document/File; both Save As crash | `header.test.mjs` one home per action; `fileactions.mjs` both save doors | #128, #125 closed | no — `header` 59/59; `fileactions` Save As passed in typed/emptied/imported/download/refusing (`picker · fresh` aborted before its actions, above) |
| 27 | document-dropdown icons cannot be told apart | `shellmenu.test.mjs` (new UAT 27 legend/glyph names), `dom.test.mjs` raw-glyph aria-label sweep | #128 closed | no — `shellmenu.test.mjs` passed in direct bundle run (31 assertions) |
| 28 | Ksav will not open even from the keyboard shortcut | none (no check launches installed shortcut; `scheme.rs` tests stale `ksav://` claim) | #195 closed with troubleshooting; **unfiled issue written** | **yes in the stale-shortcut environment** — `.lnk`/`.desktop` target pointing at a deleted build tree is not repaired/checked (see `uat-issues.md`) |
| 30 | English ksav doc opens RTL | `direction.mjs`, `docdir.mjs` | #135, #404 closed | no — `docdir` 45/45; `direction` 12/12 (source pane and visible preview both ltr for photography2, rtl for the Hebrew docs; caret side checked) |
| 31 | right-align button is on the left; LTR setting did not work | `direction.mjs` (alignment row, Settings ▸ Direction), `alignorder.test.mjs` | #136 closed | no — `direction` 12/12 (align row + Settings Direction); `alignorder` 12/12 |
| 32 | source scrolling jerks/never reaches preview top | `scroll.mjs` UAT 32 checks, `scrollmap.test.mjs`, acceptance step 20 | #137 closed | no — `scroll` UAT 32 top/bottom checks passed; `scrollmap` 109/109 |
| 33 | Select All scrolls preview to bottom | `scroll.mjs` UAT 33 check, `caretfollow.test.mjs` | #403 closed (row was missing `closed: 403`) | no — `scroll` UAT 33 passed; `caretfollow` 31/31 |
| 34 | opening another document in a tab is not Emacs-like | `opening.test.mjs` (Emacs `openIn`), `arrangement.mjs`, `panewalk.mjs` | #138, #352 closed | no — `opening` 33/33, `panewalk` 6/6 (arrangement not run) |
| 35 | moving a pane to a new/occupied tab duplicates or overwrites | `panewalk.mjs` seeds 1–3 | #139 closed | no — `panewalk` 6/6 passed |

### UAT.ksav — every line

`UAT.ksav` has 15 numbered sections (lines 1–131, all inside
`#document(...)[…]`), plus two stray lines after the closing `]`:

| lines | section / content | check | issue | happens today |
| --- | --- | --- | --- | --- |
| 1–6 | document header + §1 Text styling (bold, italic, uline, strike, scaps, big, tiny, sup, sub, mark, colour) | `ksav UAT.ksav` compiles to 4 pages, no diagnostics; `engine/tests/model.rs::the_acceptance_document_is_the_same_pages_written_from_the_model` reads it back / same pages (cargo test not run here) | none | no compile/render failure; 4 pages produced |
| 7–28 | §2 Headings/TOC + §3 Lists (bullets, numbered, nested, Hebrew) | same compile | none | no failure observed; source and PDF outline contain sections |
| 29–55 | §4 Tables + §5 Notes/endnotes/apparatus | same compile | none | no failure observed |
| 56–72 | §6 Page setup/columns + §7 Formulas (inline/display) | same compile | none | no failure observed |
| 73–89 | §8 Hebrew/mixed direction + §9 Image exercise (prose note, no image call) | same compile | none | no failure observed |
| 90–115 | §10 Review marks/comments + §11 side notes/twosided + §12 channels/`show_region` | same compile | none | no failure observed; commands recognised |
| 116–130 | §13 section endnotes + §14 review config + §15 Hebrew exercises + Conclusion | same compile | none | no failure observed; page 3 holds sections 13–15 |
| 131 | closing `]` of `#document` | same compile | none | no failure |
| **132–133** | **`EOF` and `~/ksav/ksav/engine/target/release/ksav ~/ksav/UAT.ksav /tmp/uatout 2>&1 \| head -40`** — a pasted shell heredoc footer, outside the document | no check; `model.rs` treats it as prose | **unfiled issue written** (`uat-issues.md`) | **yes** — page 4 of the compiled `UAT.pdf` prints `EOF ~/ksav/ksav/engine/target/release/ksav …` |

## Checks run and failures

### Non-browser rule / unit checks (all green unless noted)

- `node test/rules/corpus.mjs` — 8 passed.
- `node test/rules/docdir.mjs` — 45 passed.
- `node test/rules/exports.mjs` — 128 passed.
- `node test/rules/owners.mjs` — 93 checks, 51 pass, 0 red (the other rows are the open #442/#443/#444 debt, not failures).
- `node test/rules/readers.mjs` — 7 passed.
- `node test/rules/registries.mjs` — 8 passed.
- `node test/rules/roundtrip.mjs` — 128 passed.
- `node test/rules/spellings.mjs` — 19 passed.
- `node test/rules/uat.mjs` — 10 passed after the row rewrite; old version printed 24 “nobody watching”, which was false.
- `node test/rules/uatlive.mjs` — 84 passed.
- `node test/rules/wordimport.mjs` — 112 passed.
- `node test/rules/htmlexport.mjs` — 112 passed (old engine binary; `/compile`).
- `node test/rules/typfile.mjs` — 50 passed (old engine binary).
- `node test/rules/understood.mjs` — 33 passed (old engine binary).
- `node test/rules/keptspellings.mjs` — 320 passed (old engine binary).
- `node test/rules/pdfdir.mjs` — 17 passed (old engine binary).
- `node test/rules/linegaps.mjs article` — 2 passed (old engine binary; UAT 24).
- Direct esbuild+run of selected unit files: **1,261 passed, 0 failed** over
  `keylayout`, `bindings`, `scrollpolicy`, `girsaabsence`, `header`, `opening`,
  `alignorder`, `markdown`, `lists`, `structure`, `brackets`, `prohibitions`,
  `caretfollow`, `scrollmap`, `modeline`; then **408 passed, 0 failed** over
  `share`, `messagekeys`, `i18nkeys`, `docs`, `opening`, `exports`, `shellmenu`
  (includes the new UAT 18/27/3/6 checks where applicable).
- **Failure — `node test/rules/scanners.mjs`: 127 passed, 17 red.** 16 reds are
  `the words of a range agree` failing with `Unexpected token 'o', "not found"`
  because the injected binary was built before this branch's `/words` service
  (#373); the 17th is `biurim-tos · the frames agree` with the same old-binary
  scanner difference. This is a binary-version mismatch, not a failure of the
  tree; commit `2f09cba9` added `/words` after `ec790290`.
- `node test/rules/generated.mjs` — the first run exited with `the engine
  binary waited 2 minutes for the heavy lock, held by "101630 a browser run"`:
  our browser rules and the engine rule were started together. Rerun alone:
  **7 passed, 0 failed** (24 mutations of 16 documents; all offsets/ranges,
  TS scanner, exports, PDF/HTML answers green).

### Browser rule checks (fresh `dist/` + Chromium; not a standalone CI build)

- `test/rules/toggles.mjs` — **25 passed, 0 failed**, including the three new
  UAT 3 checks and three new UAT 6 checks.
- `test/rules/typing.mjs` — **22 passed, 0 failed** (UAT 9, 10, 12).
- `test/rules/panewalk.mjs` — **6 passed, 0 failed** (UAT 35; seeds 1–3, 40 steps
  each).
- **Failure then fixed test — `test/rules/direction.mjs`.** First run: 11
  passed, 1 red — `direction · photography2 · the preview reads ltr — previews:
  rtl`. The check clicked `.float-preview-btn`, which is `display:none` at
  1440 px, so no preview pane opened; the hidden `#preview-modal-body` kept the
  root direction until photography2's 276 KB layout landed, and under load that
  compile hit the default 20 s budget (`✗ שגיאת קומפילציה … compilation
  timed out`). *Not a product direction failure*: the source pane was `ltr`.
  After `6beb9bbb` (open a visible preview pane through the split + mode menu,
  wait for its pages and direction, seed a 120 s compile budget): **12 passed,
  0 red** — source, visible preview and caret are ltr for photography2, rtl for
  gittin-perek-1 and synth-mixed-rtl-ltr; alignment row and Settings ▸ Direction
  also pass.
- **Failure then fixed test — `test/rules/scroll.mjs`.** First run: 8 passed, 1
  red — `the caret walking down never moves the preview up — tops: 193, 3536,
  5928, 7966, 10447, 11948, 14187, 13828`. `put()` accepted any scrollable
  preview, which the previous short document already was; under load the walk
  began before the long text's compile landed, so a step read a position from the
  old pages. UAT 1, UAT 32 and UAT 33 checks themselves passed. After `170af6b8`
  (wait for the compile counter to advance, a finished status line and the
  expected page count): **9 passed, 0 red**.
- **One window flake — `test/rules/fileactions.mjs`.** Completed **245 passed,
  1 red**: `picker · fresh · the window — locator.click: Timeout 30000ms
  exceeded.` (the first fresh window's opening menu click under shared-machine
  load; the same File ▸ Save click was reproduced by a small headless probe
  immediately after, and every open/import/save/export action in the
  fresh-replacement, typed, emptied, imported, download and refusing windows
  passed, including PDF, Word, HTML, Markdown, Org, text, Typst, compact Typst,
  LaTeX, print and Save after Save As).

### Mutants run (non-browser fences; runner edits files in place and restores)

All killed, 0 survived, 0 skipped:
`uatlive` 1 (`uatlive-plain-break-marker`), `corpus` 2, `exports` 3, `roundtrip`
1, `spellings` 2 (the `spellings-numbered-labels-only` and
`spellings-word-one-is-off` mutants; the filter also matched the engine-rebuild
`printspellings`/`keptspellings` mutants, so that run was stopped by pid and the
temporarily mutated `ksav/engine/typst/ksav.typ` was restored — no engine build
ran to completion), `docdir` 2, `readers` 1, `owners` 3. Browser mutants and
rebuild mutants were not run (they rebuild `dist/`/the engine and would
invalidate the measurements above).

### Stale claims found in the existing checks/docs

- `test/rules/uat.mjs` said 24 of 34 complaints had “nobody watching”; 27 are now
  fixed with a named watcher, 4 are carried by open issues (#164, #480 twice,
  #126), 1 is a wish, 2 are unfiled. Rows 24/33 had no issue number despite
  #424/#403; row 20's carrier was a closed issue; row 28 was the one bare claim.
  Fixed in `aa6e00f8`.
- `TEST-STAGES.md` §5 E still says `scroll.mjs` has “9 checks, 7 pass” and that
  UAT 1/33 still fail (#402/#403); both issues are closed and the expected lines
  are gone from `expected.mjs`. §1 A still says fileactions has “281 pass, 9
  expected #398”; #398 is closed and its expected entries are gone. Left as a
  doc report item, not edited here.
- `test/rules/typfile.mjs` headed its size complaint as UAT 22 (which is the
  Word `.doc` complaint); corrected to UAT 21 in `0f537613`.

### Missing issues written to `~/.cache/ksav-crew/pi/uat-issues.md`

1. **UAT 28** — no check watches launching the installed app from its shortcut;
   a stale Start-menu `.lnk`/`.desktop` pointing at a deleted build tree is not
   repaired or detected (the `ksav://` stale registration itself has unit tests
   in `scheme.rs`; the launcher path does not).
2. **UAT 22** — still writes `.doc` (HTML under `application/msword`), and
   `exports.test.mjs` now enforces that contract; #131 closed by documenting it
   rather than producing a real `.docx`. Needs owner decision / tracking.
3. **UAT.ksav lines 132–133** — the pasted `EOF` and absolute command line
   compile into page 4 of the acceptance PDF; should be removed and fenced.

### Not measured here (and why)

- `cargo build/test/clippy`, `npm test`, `tsc`: forbidden by the writer-only
  rules, and no embedded-UI server binary was built; therefore
  `.github/scripts/acceptance.mjs` steps (UAT 2, 3, 5, 6, 11, 12, 32) were read
  but not executed.
- Heavy browser rules not run: `covered`, `diagnostics`, `firstlook`,
  `keeping`, `arrangement`, `reload`, `popups`, `dialogs`, `undoable`,
  `incremental`, `explore`, `survives`, `pagesetup`, `legible`, `showing`,
  `drawn`, `surfaces`, `toggles` was run, and the corpus browser rules.
- Browser and rebuild mutants were not run: `test/mutants.mjs` edits `src/`/
  `dist/` in place (and some entries rebuild the wasm or the release engine);
  only the non-browser, non-rebuild mutants listed above were run.
- `test/rules/scanners.mjs` was run against the older binary and reported the
  expected `/words` / biurim-tos old-binary differences described above; it was
  not rerun against a freshly built engine because cargo builds were forbidden.

### Shortcuts taken that would be costly to reverse

- None in product code. The tree's only edits are tests/docs comments listed in
  the commit table; the untracked `ksav/app/.tmp-test`, `dist`, `src/wasmpkg`
  and `engine/target/release/ksav` artifacts were created for verification and
  are ignored by `.gitignore`.
