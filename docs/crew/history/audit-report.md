# Audit report — open issues against `w-audit`

Worktree: `~/.cache/ksav-crew/w-audit`, HEAD `b98acdc7` ("Merge origin/main into work/ds12-mainmerge"), detached; `issues/` untracked. Read-only: nothing built, no source changed. Verdict is taken from the code and tests present in this tree and from which commits are ancestors of HEAD; a fix commit that lives on another branch and is not in HEAD does not count.

Counts: 29 DONE · 7 PARTIAL · 7 OPEN (43 files).

---

## #44 — Print/export: nikud/taamim stripping + shemos kedoshim replacement options — **DONE**

Code: `ksav/engine/src/print.rs` (`clean`, `is_nikud`, `is_taamim`, `Shemos`), `ksav/engine/src/config.rs:105-113` (`strip_nikud`, `strip_taamim`, `shemos`), wired in `ksav/engine/src/wire.rs:160` and `ksav/app/src/exports.ts:72-93` (`CleanOptions`, `exportConfig`), UI in `ksav/app/src/appheader.ts`.
Tests: `ksav/engine/tests/print_export.rs:24` `the_preview_is_pointed_and_the_export_is_clean`, `:103` `the_page_prints_the_sacred_names_the_export_chose`, `:143` `the_request_carries_the_name_style_and_refuses_one_it_cannot_print`; `ksav/app/test/exports.test.mjs:906-958`.
Commits in HEAD: `184a97f1` (strip nikud/taamim), `31c111c0` (shemos replacement).

Closing comment: The three per-export options ship and apply at layout in `print::clean`, so the source keeps its marks: `184a97f1` adds strip nikud/taamim and `31c111c0` the shemos style. Held by `print_export.rs:24,:103` and `exports.test.mjs:906`. The later five-rule table (`a4adfc26`) is not in this tree and not needed for the issue as written.

---

## #66 — Smart navigation — type what you mean, get what you need — **DONE**

Code: `ksav/engine/src/nav.rs` (`parse`, `parse_query`, `shelf`, `written`), the service in `ksav/engine/src/services.rs:651-780`, app dialog `ksav/app/src/smartnav.ts`.
Tests: `ksav/engine/tests/smart_navigation.rs:6` `smart_navigation_parses_all_schemes` (exactly the proposed assertions), `:26` whole masechet/section, `:41` `a_list_is_either_blocks_or_one_combined_sheet`, `:177` `a_combined_source_sheet_is_one_block_and_it_compiles`; `ksav/app/test/smartnav.test.mjs:364-398` (fetch, insert, "which masechet?").
Commits in HEAD: `a0e2d4c1`, `dbda5f36`, `e4bd09bc`.

Closing comment: The parser covers every address scheme and list/combined forms, and the editor fetches and inserts the text or asks "Which masechet?". Held by `smart_navigation.rs:6,:41` and `smartnav.test.mjs:364-398`; landed in `a0e2d4c1`, `dbda5f36`, `e4bd09bc`.

---

## #69 — Templated headings and lists, per-level prefix and auto number — **DONE**

Code: `ksav/engine/typst/ksav.typ:7125` (`קידומת`, `סיומת`, `התחלה`, `כיוון`, `צעדים`, `בתוכן_תבנית`), `:7204-7228` `_hd_show`, `:7351-7353` and `:8761-8782` list defaults, `:8887` list drawing.
Tests: `ksav/engine/tests/heading_templates.rs:32` `a_level_has_its_own_counter_and_prefix`, `:55` `prefix_and_number_travel_apart`, `:75` `a_counter_can_count_down`, `:91` `the_generated_text_can_stay_out_of_the_contents`, `:110` `a_list_depth_has_its_own_template_and_counter`, `:119` `list_templates_are_per_depth_and_work_on_bullets_too`.
Commits in HEAD: `87285f39`, `055f8b10`.

Closing comment: Template and number travel separately per level for headings and lists, with `התחלה`/`כיוון`/`צעדים` and a TOC switch; a furniture heading takes neither. Held by `heading_templates.rs:32-119`; landed in `87285f39`, `055f8b10`.

---

## #118 — Prose-only view mode: footnotes in sidebar, no source visible — **DONE**

Code: the writer mode is a box mode that draws prose with atomic scaffolding (`ksav/app/src/views-builtin.ts` `mode: "writer"`, `ksav/app/src/compartments.ts:349-371` `proseOrRaw`), the notes scope is a box beside it (`ksav/app/src/notes.ts`/`noteflow.ts`, `scope: {part:"notes"}`), and a marker click moves focus to the note (`ksav/app/src/noteflow.ts`, `editorstate.ts`, `ksav-lang.ts`).
Tests: `ksav/app/test/writer.test.mjs:48-69` (markup hidden with the caret inside; body text stays text), `ksav/app/test/notesbox-writer.test.mjs:120-166` (click in notes box edits the same doc; click on a marker moves the keyboard to the notes box), `ksav/app/test/notesbox.test.mjs:60-121`.
Commits in HEAD: `a5538976` (writer mode), `9c28a9f5`, `dcdb8026`, `959d2564` (marker follows to its note; the equivalent `7309d2ca` "closes #118" is on another branch, same diff).

Closing comment: The prose-only view is the writer box: markup is never shown, notes live in a linked notes box, and a marker click lands in its note. Held by `writer.test.mjs:48-69` and `notesbox-writer.test.mjs:120-166`; built in `a5538976`, `9c28a9f5`, `dcdb8026`, `959d2564`.

---

## #164 — the e.code/e.key split between the window resolver and CodeMirror is decided by record only — **PARTIAL**

Done: the one class where the two readers disagreed by record (bare / Shift-only character bindings) is now fenced: `ksav/app/test/keylayout.test.mjs:220-233` ("no shipped binding is a bare or Shift-only character key (#164)"), commit `ef1444a8`; `eventToKey` reads a Latin letter/digit by character and everything else by code (`ksav/app/src/bindings.ts:611-620`), held layout by layout by `keylayout.test.mjs:180-214`; ledger updated at `decisions/2026-10-22-accepted-debts.md:106-113`.
Left:
- Punctuation chords on a layout that moves them (`hideBlock`/`hiddenBreak` on `/`, `narrow`/`widen` on `,`/`.`, zoom on `=`/`-`, bracket chords) still resolve differently in the two readers — recorded at `ksav/app/src/bindings.ts:571-584`, no mechanism and no fence.
- Alt chords off a US layout (Ctrl+Alt/AltGr, ⌥) — recorded at `ksav/app/src/bindings.ts:585-588`, no mechanism.
The issue's own pay condition (a binding-table entry needing a character key outside the editor) has not arrived, so this is the debt as recorded, now fenced only for the bare/Shift class.

---

## #238 — whole-document scan and note index run in TypeScript on the typing path — **PARTIAL**

Done: the engine note index exists and the editor mirrors its document (`23c19af0` noteindex in the engine, `37273448`/`7199cd64` editor mirror, `83bdd808` carry across, `ece0566e` merge), oracle tests `ksav/engine/tests/note_oracle.rs:79` `the_engine_finds_the_notes_the_editor_finds`, `:87` `an_edited_document_is_indexed_as_if_it_were_new`, `:107` `the_index_after_edits_is_the_index_of_a_new_document`; measurement tools and corpus added in `7be76e47`; the cost test is `note_oracle.rs:200` `what_a_keystroke_costs_at_the_size_of_a_sefer` (`#[ignore]`: a timing, not a gate ceiling).
Left:
- The TypeScript scanner and note walk are still what the typing path computes: `ksav/app/src/spans.ts` (scan, `scanMissCount`), `ksav/app/src/notes.ts` (`notesIn`, `notesOf`); `ksav/app/test/rules/expected.mjs:44-45` still lists the `owners` rows under #443.
- The two follow-up engine commits that would finish the move are not ancestors of HEAD: `5047c94e` (answer carries changed rows only) and `ca04dfc5` (engine keeps the open document's scan edit by edit).
- Part 1's gate ceiling on the 634 KB row is absent; the only measurement is the ignored timing test above (`ksav/engine/tests/note_oracle.rs:200-233`) and `ksav/app/tools/measure-typing-path.mjs`/`measure-browser.mjs`.

---

## #251 — Layers: make bindings.ts and the ribbon placements contributions to layers — **DONE**

Code: `DEFAULT_KEYS`/user rebinds are the global `ksav.keys` layer and placements the `ksav.ribbon` layer (`ksav/app/src/views-builtin.ts:147-148`, `ksav/app/src/bindings.ts` `shippedKeyKeys`, `ksav/app/src/placement.ts` `shippedPlacePatches`); the layer patch machinery is `ksav/app/src/boxlayers.ts` and `ksav/app/src/views.ts` (`registerLayer`, `resolveLayers`).
Tests: `ksav/app/test/boxlayers.test.mjs:82-99` (shipped keys/ribbon are global layers, rebinding resolves over them), `ksav/app/test/views.test.mjs:112-118`, `ksav/app/test/help.test.mjs:74-80`, `ksav/app/test/keyhint.test.mjs:57`.
Commits in HEAD: `169c29e2`, `59bda1cf`. `keysdrawer`/`help`/`card.mjs` read the resolution (`commandsdrawer.ts:37` → `keybindings()` which calls `views.keysByCommand(views.resolveLayers(...))` at `keyhint.ts:41`; `card.mjs:135` resolves layers).

Closing comment: Shipped keys and ribbon placements are registered as global layers (`ksav.keys`, `ksav.ribbon`) and key hints, help, the keys drawer and the generated card read the layer resolution. Held by `boxlayers.test.mjs:82-99`, `views.test.mjs:112-118`, `help.test.mjs:74-80`; landed in `169c29e2`, `59bda1cf`.

---

## #253 — ksav-lang: the reveal-on-touch machinery is dead now that prose is writer-only — **DONE**

Code: `writerFacet` is deleted and `touchedAt` and the non-writer reveal branches are removed from `drawStretch` (`ksav/app/src/ksav-lang.ts`, commit `b2513ce0`); `proseOrRaw` installs `[proseMode, proseReveal, writerAtomic, writerLastLine, writerKeys]` (`ksav/app/src/compartments.ts:371`); the only remaining `touch`/`stale`/`proseReveal` use is the note being typed (#479), documented at `ksav-lang.ts:1660-1703`, `:1755`.
Tests: `ksav/app/test/prose.test.mjs:163-212` "moving the caret reveals nothing (#253)"; `ksav/app/test/writer.test.mjs:50-60` (a caret walked over markup records no reveal span and owes no drawing); `ksav/app/test/drawcost.test.mjs:356`, `notesboxcost.test.mjs`.

Closing comment: Prose decorations are writer-only and the dead non-writer reveal path is gone; what remains of `touch`/`stale`/`proseReveal` is the live #479 typing path. Held by `prose.test.mjs:163-212` and `writer.test.mjs:50-60`; landed in `b2513ce0`.

---

## #264 — ConTeXt column sets run left to right under r2l — **DONE**

Code/record: the spike's grid uses `direction=reverse` (`spike/backends/verify/grid.tex`), the option is recorded in `BACKENDS.md` and `decisions/2026-11-30-backends-spike.md` (commit `5b43a4ec`). The ConTeXt emitter does not emit column sets yet, so this is a constraint and a verified repro, not a live emitter path.
Test: `ksav/engine/tests/context.rs:438` `a_column_set_under_r2l_runs_right_to_left` asserts the spike grid carries `\definecolumnset[daf][n=3,direction=reverse]` and the RTL document's column set carries the option.

Closing comment: The column-set direction is settled (`direction=reverse`) and the spike repro and a document's own ConTeXt column set are both checked for it. Held by `context.rs:438` (`a_column_set_under_r2l_runs_right_to_left`); landed in `5b43a4ec`.

---

## #269 — LaTeX: channel placements other than the foot are set at the foot — **DONE**

Code: `ksav/engine/src/model/ksav.sty` gained `\ksavside`/`\ksavendnote`/`\ksavendnotes` bodies, `ksav/engine/src/model/latex.rs` and `channels.rs` emit them, and `ksav/engine/src/model/capability.rs:306-330` reports side/outside/inside/right/left `Native` on LaTeX and `Approximate` elsewhere (only Top/Body stay approximate).
Tests: `ksav/engine/tests/latex.rs:354` `a_channel_at_the_end_is_kept_and_printed_there`, `:368` `every_channel_placement_is_printed_where_it_asks_or_reported_approximate` (each placement, side notes in the margin on the right edge), `:445` `side_notes_build_with_lualatex`, `:534` `kept_notes_build_with_lualatex`.
Commit in HEAD: `374787c9`.

Closing comment: End/document/section placements print where asked, side/outside/inside/left/right print in the margin via `\ksavside`, and the table and `ksav.sty` now agree. Held by `latex.rs:368` (`every_channel_placement_is_printed_where_it_asks_or_reported_approximate`) and `:445`; landed in `374787c9`.

---

## #271 — Emitted source has no map back to the document's lines — **DONE**

Code: `latex::emit_mapped` / `context` emit a line map (`ksav/engine/src/model/latex.rs:89-111`, `context.rs`, `model/mod.rs` `line_map`), `/build` with `format: "source"` returns `line_map` (`ksav/engine/src/build.rs`), `tex::map_document_lines` rewrites `document.tex:N` errors to `document.ksav:N` (`ksav/engine/src/tex.rs`), and the app places the report in a gutter and links the panes through `ksav/app/src/emittedmap.ts` / `emitted.ts` / `panescroll.ts`.
Tests: `ksav/engine/tests/build.rs:67` `the_source_carries_the_table_back_to_the_documents_lines` (both engines), `ksav/engine/tests/latex.rs:310` `a_tex_error_is_reported_against_the_documents_line`, `ksav/app/test/emitted.test.mjs:96-114` (gutter, `emittedLineForSourceLine`, `emittedLineForOffset`).
Commit in HEAD: `02c9f4f2`.

Closing comment: The emitted source carries a per-line document offset for both TeX writers, errors map back to the document's lines, and the pane's gutter and scroll link read that map. Held by `build.rs:67`, `latex.rs:310`, `emitted.test.mjs:96-114`; landed in `02c9f4f2`.

---

## #273 — A `printed` box mode: the engine's own PDF beside the Typst preview — **DONE**

Code: `/build` vectorises its PDF pages to `pages_svg` through hayro (`ksav/engine/src/pdfsvg.rs`, `ksav/engine/src/build.rs`), the `printed` mode is registered and draws through the preview page renderer with a debounced rebuild and an engine chip (`ksav/app/src/printed.ts`, `views-builtin.ts`, `modeline.ts`, `svgsafe.ts`).
Tests: `ksav/engine/tests/build.rs:181` `a_typst_build_answers_with_the_pdfs_pages_as_svg`, `ksav/app/test/printed.test.mjs:49-99` (mode registered, renderer, engine chip, page cache), `ksav/app/test/svgsafe.test.mjs`.
Commit in HEAD: `8a59bae3` (and `4ed66e23` CI follow-up for its reads).

Closing comment: A `printed` box draws the last `/build` PDF of the document's own engine from `pages_svg`, rebuilt on a debounce and carrying the engine chip. Held by `build.rs:181` and `printed.test.mjs:49-99`; landed in `8a59bae3`.

---

## #276 — A list or map argument has no TeX form — **DONE**

Code: `Feature::Argument(ArgShape::List | Map)` is `Native` in `ksav/engine/src/model/capability.rs:298`; the body spec letters `l` and `k` are read off `\ksavdefine{name}{spec}` (`latex.rs:1336-1410`), lists are emitted as `{a}{b}` groups and maps as nested `key={value}` lists (`latex.rs`, `context.rs`, `ksav.sty:339`, `ksav-env.tex`).
Tests: `ksav/engine/tests/latex.rs:1082` `a_list_and_a_map_argument_reach_a_body` (emits `\ksavcall{שלי}{{א}{ב}}{שם={ערך},שני={2}}`, refuses a plain `mm` body, builds with LuaLaTeX), `ksav/engine/tests/context.rs:297` `a_list_and_a_map_argument_reach_a_context_body`.
Commit in HEAD: `bef55338`.

Closing comment: A list argument reaches a TeX body as a group sequence and a map as a nested `key={value}` list, with the spec saying which is which and a plain argument refused. Held by `latex.rs:1082` and `context.rs:297`; landed in `bef55338`.

---

## #277 — Parallel texts in sync (reledpar) need chunk anchors — **DONE**

Code: `ksav/engine/src/model/parallel.rs` (`chunks`, `pairs`, `left_of`, `sides`, `apply_declaration`), `model/mod.rs` types `#מקביל`/`#עוגן`, `model/latex.rs` writes `\begin{pages}`/`\begin{pairs}` and `\pstart…\pend` per chunk, `capability.rs:175-185` reports LaTeX `Native` and Typst/ConTeXt `Approximate`, `ksav.typ` sets the pair side by side.
Tests: `ksav/engine/tests/parallel.rs:27` `a_parallel_block_and_a_chunk_anchor_are_typed`, `:65` `reledpar_prints_paired_chunks_on_pages_or_columns`, `:97` `named_chunks_pair_by_name_and_not_by_position`, `:118` `the_capability_table_holds_the_three_engines_to_their_answers`, `:170` `a_parallel_document_builds_with_reledpar`.
Commits in HEAD: `7df7bca6` (plus `75e10923`, `b6844a26` follow-ups).

Closing comment: Chunk anchors and `#מקביל` pair two documents, LaTeX prints them in sync with reledpar on pages or columns, and the other two engines state their approximation in the capability table. Held by `parallel.rs:65-118`; landed in `7df7bca6`.

---

## #280 — ConTeXt: command bodies (prelude and a document's own) — **DONE**

Code: `ksav/engine/src/model/ksav-env.tex` carries a ConTeXt body per prelude command, `context.rs` writes them and reads a document's ` ```context ` escape blocks into `OwnBodies` (`context.rs:169`, `:508`), and `capability.rs` reports `Native` for a command with a ConTeXt body, refused otherwise (`capability.rs:189-195`).
Tests: `ksav/engine/tests/context.rs:267` `every_latex_body_has_a_context_body`, `:283` `a_documents_own_command_prints_through_its_context_body`, `:297` `a_list_and_a_map_argument_reach_a_context_body`, `:311` `every_command_body_builds_with_context`; `ksav/engine/tests/capability.rs:266`, `:320`.
Commit in HEAD: `68a596f9`.

Closing comment: Every prelude body has a ConTeXt counterpart, a document's own command prints through its ConTeXt escape block, and the table reads `Native` for each. Held by `context.rs:267-311` and `capability.rs:266,:320`; landed in `68a596f9`.

---

## #304 — Lexing: two live lexers plus ~6 regex walkers re-decide what .ksav text is — **DONE**

Code: `ksav/app/src/spans.ts` exports the one name reader (`isNameStart`, `isNameCh`, `nameEnd`, `nameStartBefore`, `commandAt`); `headings.ts`, `lists.ts`, `notes.ts`, `mode.ts`, `deferred.ts` and the sibling modules read spans or the name reader, no private character class remains; `notesOf` reads the caller's scan (`ksav/app/src/notes.ts:511-535`); the rule is written in `ksav/README.md:490-497` ("`app/src/spans.ts` is the one lexer on the TypeScript side, and `engine/src/scan.rs` is its oracle-checked mirror … no third lexer").
Tests: `ksav/app/test/spans.test.mjs:70` `no module but spans.ts spells the command-name character class`, plus the delimiter sweep and the oracle `ksav/engine/tests/scan_oracle.rs`.
Commit in HEAD: `481164cf`.

Closing comment: One lexer on the TypeScript side, the name rule owned by `spans.ts`, the named regex walkers gone, and `scan.rs` kept only as the oracle-checked mirror stated in the README. Held by `spans.test.mjs:70` and `scan_oracle.rs`; landed in `481164cf`.

---

## #305 — Backends: Q4 asked LaTeX vs ConTeXt and answered both; pick one TeX engine — **OPEN**

Both engines are still maintained and no commit addresses this issue (no `#305` in `git log --all`). `ksav/engine/src/model/latex.rs` is 1,455 lines and `ksav/engine/src/model/context.rs` 1,215; `ksav/engine/src/model/capability.rs` still carries both engine columns (`Engine::Latex` and `Engine::Context` branches throughout); `ksav/engine/src/model/ksav.sty` and `ksav-env.tex` both exist; `ksav/engine/src/model/texinstall.rs` installs TeX Live for both. No decision record replacing the "after LaTeX" line exists in `decisions/`.

---

## #306 — The prelude should be a Typst package (@ksav/he), not 10.6k lines concatenated in front of every document — **DONE**

Code: `ksav/engine/src/lang/prelude.rs` defines `PreludePackage` and the spec `@ksav/he:1.0.0` (`:103-137`, `:255`), a compiled document opens with `#import "@ksav/he:1.0.0": *` (`:544`), the file is served as the package entrypoint and its `typst.toml` (`:144`, `:211-231`), the sibling-file import stays only for the compact export; relative paths in prelude commands resolve against the document (`ksav/engine/src/assets.rs`, commit `8af0fc66`).
Tests: `ksav/engine/src/lang/prelude.rs:1208` (published name), `:1311` `a_prelude_span_under_the_package_still_names_the_command`; `ksav/engine/tests/assemble.rs:109` `both_services_answer_with_the_same_exported_source`, `:209` `the_exported_file_compiles_on_its_own_to_the_same_document`; `ksav/engine/tests/assets.rs` (one per path family); `ksav/engine/tests/facts.rs`.
Commits in HEAD: `cad9929f`, `8af0fc66`.

Closing comment: The prelude is served as the Typst package `@ksav/he:1.0.0` and documents import it by name, with paths typed in prelude commands resolving against the writer's document. Held by `prelude.rs:1208,:1311`, `assemble.rs:109` and `assets.rs`; landed in `cad9929f`, `8af0fc66`.

---

## #308 — emit-engine.mjs still regex-reads the prelude for vocabularies/params/children — **DONE**

Code: `ksav/app/tools/emit-engine.mjs` `readVocabularies`, `readParams`, `readContainers`, `readChildren` and `preludeNames` now return values from `facts()` (`facts().vocabularies`, `param_en`, `containers`, `structural_children`, `prelude_bindings`); `readTuple`, `parenBlock`, `dictPairs` and `preludeAliasesFromText` are gone (grep finds none); `ksav/engine/src/diagnostics.rs::prelude_data` and `facts.rs` read them from Typst's parse, `containers.rs` holds the compiler probe.
Tests: `ksav/engine/tests/facts.rs:521` `the_prelude_vocabularies_and_children_are_present`, `:626` `the_vocabulary_walk_reads_tuples_from_the_tree`, `:42` `the_committed_facts_are_this_crates_facts`; `ksav/engine/tests/containers.rs`.
Commit in HEAD: `2ffa04b2`.

Closing comment: Vocabularies, params, containers, structural children and bound names cross as facts from Typst's parse of the prelude; the regex readers and the JS cross-check are deleted. Held by `facts.rs:521,:626`; landed in `2ffa04b2`.

---

## #309 — Desktop: an opened file lives in IndexedDB and on disk with two truths — **DONE**

Code: `kind: "tauri"` documents are `fileBacked` — `ksav/app/src/docs.ts` writes the bound file and keeps only metadata in IDB, reads the text from the file and throws on unreadable file; `save.ts` writes the file for a fileBacked doc and stands down on external change; `fileui.ts` opens desktop files as file-backed records and migrates a legacy copy; `files.ts` installs the desktop `BoundFiles` bridge.
Tests: `ksav/app/test/filestore.test.mjs:73-161` (browser doc keeps body; file-backed record holds no body/assets; `putDoc`/`saveNow` write the bound file; external change stands down; legacy copy migrates and drops the body).
Commit in HEAD: `e9b9f6fa`.

Closing comment: For a Tauri binding the bound file is the store and IDB keeps metadata only, with the browser build unchanged. Held by `filestore.test.mjs:73-161`; landed in `e9b9f6fa`.

---

## #310 — Engine-call policy written three times; Backend.kind string switches — **DONE**

Code: `ksav/engine/src/dispatch.rs` owns `dispatch`/`call`/`run_bounded` (deadline + in-flight cap for a Layout call), and `server.rs`, `src-tauri/src/lib.rs` and `wasm/src/lib.rs` call it; `Backend` carries capability flags `hasSources`, `background`, `hasMachine`, `isDesktop` (`ksav/app/src/api.ts:1066-1072`) replacing kind string switches; the Girsa methods moved off `ServiceClient` so `WasmBackend` no longer inherits them.
Tests: `ksav/engine/src/dispatch.rs:219-220` `dispatch_gives_a_layout_the_deadline_and_lets_quick_through`; `ksav/app/test/services.test.mjs`, `sources.test.mjs`, `git.test.mjs`, `girsaabsence.test.mjs` (updated to the capability flags).
Commit in HEAD: `f429164e`.

Closing comment: One dispatch policy in the engine serves every binding and the transport contract is capability flags, not `kind` strings. Held by `dispatch.rs:220` and the app transport/service tests; landed in `f429164e`.

---

## #312 — Delete send_or_legacy, replace the desktop Girsa poll with a Tauri event, move glyph flattening to Rust — **DONE**

Code: `send_or_legacy` no longer exists in `ksav/engine/src` (grep none); one arrival hook in `ksav/engine/src/post.rs` serves both routes and the shell emits the Tauri event (`ksav/app/src-tauri/src/lib.rs:288-300`), the page listens on desktop and keeps the poll only for HTTP/wasm (`ksav/app/src/girsa.ts:588-620` `installGirsaArrivals`); glyph flattening lives in Rust (`ksav/engine/src/pagesvg.rs:232-408`) and `flattenGlyphs` is gone from `ksav/app/src/preview.ts`.
Tests: `ksav/engine/tests/pagesvg.rs:128` `the_engine_emits_flat_glyphs_not_a_symbol_table` and the unit `:408` `glyph_symbols_become_paths_and_their_table_is_dropped`; `ksav/engine/tests/deep_link.rs:489`; `ksav/app/test/girsaabsence.test.mjs:127-131` (desktop listens for the event, boot installs it), `svgsafe.test.mjs`.
Commits in HEAD: `3b7996fb` (part), `64dde9dd`.

Closing comment: The legacy 404 shim is deleted, the desktop learns of an arrival by Tauri event, and the engine emits flat glyphs once. Held by `pagesvg.rs:128`, `deep_link.rs:489`, `girsaabsence.test.mjs:127-131`; landed in `64dde9dd` (on `3b7996fb`).

---

## #313 — Emacs: ksav.el parses the .ksav container itself and claims it parses nothing — **DONE**

Code: a `docfile` service exposes the engine's reader/writer (`ksav/engine/src/docfile.rs`, `ksav/engine/src/services.rs:182`); `ksav/editors/emacs/ksav.el:215-295` (`ksav--docfile-read`, `ksav--docfile-write`, `ksav--unwrap`, `ksav--wrap-on-save`) calls it and deletes the elisp JSON handling; the preamble advisory's names and count come from the same answer; the README claim is fixed (`ksav/editors/emacs/README.md:182` "Nothing here parses Ksav markup beyond a font-lock regex"; `ksav/editors/emacs/ksav.el:19`); the font-lock regex is checked against the command registry.
Tests: `ksav/editors/emacs/ksav-tests.el:224-330` (docfile stand-ins and unwrap/wrap tests), `:1180-1210` (preamble advisory from the service), `ksav/app/test/emacs.test.mjs:117-130` (font-lock regex over the corpus via `ksav-command-regexp`).
Commits in HEAD: `0d67610b`, `72faa22c`.

Closing comment: The elisp container handling is gone — read and write go through the engine's `docfile` service and the README now says what the package still reads for itself (font-lock only). Held by `ksav-tests.el:224-330` and `emacs.test.mjs:117-130`; landed in `0d67610b`, `72faa22c`.

---

## #314 — Settings wiring and ValueOf defined twice; 6.4k-line pane tree against three fixed layouts — **PARTIAL**

Done: `ValueOf` is defined once in `ksav/app/src/settings.ts:1030` and imported by `ksav/app/src/settingsdrawer.ts:22`; `SettingsWiring` (settings.ts:1354) and the drawer's `DrawerWiring` (settingsdrawer.ts:60) no longer share a name (commit `3be02015`). The pane split tree is kept by an explicit recorded decision: `FRONTENDS.md:97-103` ("Why the split tree is kept", commit `7ea136fd`).
Left:
- No test in this tree fences the single `ValueOf`/`SettingsWiring` shape: commit `a7cc5970` (`test(settings): fence one ValueOf and one SettingsWiring (#314)`) is not an ancestor of HEAD and `ksav/app/test/settings.test.mjs` has no such check.
- The unreachable pane code and its reachability fence (`da638ed8`, `test/panesreach.test.mjs`) are not in HEAD; `ksav/app/src/pane*.ts` is still 7,085 lines across 11 files.
- Item 3 remains as stated: `ksav/app/src/main.ts` is still the wiring hub (~65 `wire*`/wire calls); the issue recorded no verdict for it, only that it is live.

---

## #315 — Process mass: 48k lines of Markdown, an 11k-line session log, and prose-count fences that drift — **OPEN**

None of the change is in this tree (commits `9049cd59`, `c1ded23e` are not ancestors of HEAD). `SESSION_LOG.md` is 11,013 lines, `HANDOFF.md` 1,090, `PLAN.md` 1,036; `AUDIT-code-audit-2026-08-23.md`, `AUDIT-documents-2026-11-17.md`, `AUDIT-lamdan-2026-08-30.md`, `AUDIT-shell-2026-11-17.md`, `NOTES-PERF-FINDINGS.md`, `NOTES-PLAN.md`, `NOTES-PRIOR-ART.md`, `NOTES-SPILL-FINDINGS.md`, `issue-notes.md`, `triage.csv` and `UAT.org` are all still tracked at the root; the doc-counts/prose-count fence is still in place (`ksav/app/test/documentation.test.mjs`, `ksav/app/tools/docfacts.mjs`); source-text fences in `ksav/app/test/` still read source from disk.

---

## #316 — Tracked junk and dead tooling — **PARTIAL**

Done: `.preview-tmp/`, `.claude/settings.local.json` and `.freebuff/` are untracked and ignored (`.gitignore:69-71`, commit `0759ef76`); `ksav/tools/moved.mjs` is gone; `AI_ISSUE_ROUTING.md` is gone (and `PLAN.md` no longer points at it); `ksav/packaging/` is deleted (commit `9b22d540`, with the docs/fences updated); `wasmbuild.mjs` left the app tools for `ksav/tools/wasmbuild.mjs` as the one spelling of the browser-engine build.
Left:
- `ksav/app/tools/imports.mjs` (126 lines) still reimplements cycle detection instead of madge/dpdm and is still the `imports` gate check (`ksav/tools/gate.mjs:127`).
- `ksav/tools/gate.mjs` is now 1,564 lines against `ksav/app/test/gate.test.mjs`'s 1,659 (no longer the 791-vs-1,567 ratio the issue reported), so the size complaint is largely overtaken, but the fence is still a second implementation and no commit addressed it.
- `ksav/tools/wasmbuild.mjs` still exists as a separate script for a lint rule's sake.

---

## #318 — Wrong-but-keep: public model/ with no caller, serve's static UI, two i18n dicts, the Emacs door rule — **PARTIAL**

Done/moot: `pub mod model` is still public (`ksav/engine/src/lib.rs:53`) but now has production callers — `ksav/engine/src/build.rs:24-26`, `ksav/engine/src/main.rs:95-242` — so the "no production caller on main" premise is gone with the backends stack.
Left (all unchanged, none attempted in this tree):
- `ksav serve` still serves the static SPA beside the API (`ksav/engine/src/main.rs:39,75-77`, `ksav/engine/src/server.rs`) — the owner decision the issue asked for has not been recorded.
- i18n is still two hand-kept dictionaries, `ksav/app/src/i18n-he.ts` and `ksav/app/src/i18n-en.ts` (`ksav/app/src/i18n.ts:7-8`); no single key→(he,en) source generates them.
- The "every service has a door in Emacs" rule still has no opt-out with a reason (`ksav/app/test/emacs.test.mjs:83-97`).

---

## #320 — noteindex: the engine's answer rebuilds every note per keystroke — **DONE**

Code: `ksav/engine/src/noteindex.rs` keeps the walk's result in a cache beside the rows, and `Doc::refresh` (called by `Doc::answer`, `:182-215`) splices from the blocks the `reparsed` range touches (`apply_incremental`, `:528`) instead of a whole walk; `notes_request` (`:1036-1100`) takes the document out of the table under the lock and computes outside it, with the table lock held only to look up/insert. Commits `e074dbbb` (one accumulator), `ad306423` (per-document lock), `f9a3930c` (incremental walk + outside the lock).
Tests: `ksav/engine/tests/note_oracle.rs:107` `the_index_after_edits_is_the_index_of_a_new_document` (every corpus document edited at random and compared with a fresh document), `ksav/engine/src/noteindex.rs:1307` `an_edit_walks_the_block_it_touched_not_the_document` (the walk-count fence; commit notes its mutation).
Note: the later "answer carries only the changed rows" protocol change (#238/#443, `5047c94e`) is not in HEAD; the issue's stated bug (full rebuild per keystroke under the global lock) is fixed.

Closing comment: An edit now re-walks only the block it touched and the answer is computed outside the service's table lock, so the per-keystroke full rebuild is gone. Held by `note_oracle.rs:107` and `noteindex.rs:1307`; landed in `f9a3930c`, `ad306423`, `e074dbbb`.

---

## #323 — texinstall: curl may land on plain HTTP, and the checksum is fetched from the same channel — **DONE**

Code: `ksav/engine/src/texinstall.rs` adds `--proto '=https' --proto-redir '=https'` to both curls (`:316-330`), pins the frozen TeX Live release (`TL_RELEASE = "2025"`, `:46-53`), and holds the installer sha512s as source constants (`ARCHIVE_SHA512_UNX`, `pinned_sha512`, `:53-113`); the `.sha512` is never fetched (`:80-82`); `require_pin` refuses before any byte is fetched.
Tests: `ksav/engine/tests/texinstall.rs:182` `the_installer_downloads_only_over_https` (asserts `--proto-redir`), `:205` `the_release_is_pinned_to_a_frozen_tlnet_final`, `:230` `the_digest_is_the_one_pinned_in_the_source_not_the_mirrors_word`, `:259` `the_digest_comparison_is_sha512_of_the_whole_file`.
Commits in HEAD: `05ec8d35`, `7914bc0a`.

Closing comment: Both curls are held to HTTPS through redirects, the release is pinned to a frozen `tlnet-final`, and the installer digest is a source constant checked against the download — nothing is read from the mirror's sibling file. Held by `texinstall.rs:182,:205,:230,:259`; landed in `05ec8d35`, `7914bc0a`.

---

## #329 — both TeX writers build output by hand, so escaping is a convention not a property — **DONE**

Code: `ksav/engine/src/model/tex.rs` makes escaping a type — `Tex` (`:36`) constructible only by the escapers (`text`, `comment`, `label`, `key`, `file`, `length`, `fixed`, `hex`), and `Out` (`:196-209`) has no `fmt::Write` and accepts only `Tex` or a writer-owned `&'static str`; `own_tex` is the single door for a document's own TeX block; `latex.rs` and `context.rs` have no hand `write!`/`format!` emission sites left (grep count 0) and take `Tex` through `paint`/`heading`/`channels`. Commits `13e51f1a`, `96469a1f`.
Tests: `ksav/engine/tests/tex_escaping.rs:120` `every_field_of_a_hostile_document_is_escaped_in_both_writers` (payload `}\input{/etc/passwd}\ksavsetup{font={` in every string field, braces balanced, only the font map's `\input`), `:145` `a_line_break_in_a_field_cannot_start_a_line_of_tex`, `:186` own-TeX escape block.

Closing comment: Raw output goes through `Tex` only, and `Out` cannot be formatted into, so a new emission site must name its escaping; the hostile-document test runs every string field through both writers. Held by `tex_escaping.rs:120,:145`; landed in `13e51f1a`.

---

## #370 — engine comparison: hold the note apparatus across all three engines — **DONE**

Code/rules: `ksav/app/test/rules/engines.mjs` now carries the rules the issue asked for — `:214` "every note starts on its anchor's page or the next", `:241` "no note is printed twice", `:250` "every note's marker reaches the page at its entry", `:269` "notes break across pages where Typst's do", plus the `numbering` knob blocks and the unknown-knob / height-in-lines refusals; `pdf.mjs` reads per-page text, markers and ActualText; a `# mutants:` block records the mutants that turn it red (`engines.mjs:44-73`); known breaks stay in `expected.mjs` under their own issues (#386, #387, #354), not #370. Engine-side refusals are tested in `ksav/engine/tests/headings.rs`.
Commits in HEAD: `8fa6b05d`, `ae369807`, `a1796761`.

Closing comment: The note apparatus — placement, no double-print, markers, page breaks, knob meaning — is now a set of rules over the corpus in the three-engine comparison, with verified mutants and known breaks listed under their own issues. Held by `engines.mjs:214-286`; landed in `8fa6b05d`, `ae369807`.

---

## #371 — no fence here proves it can go red: one declared mutation per fence — **DONE**

Code: `ksav/app/test/mutants.mjs` copies/applies one declared mutation, runs that fence's own command, and fails unless the fence goes red with the named file in the output (restores bytes in `finally`, checks the restore); it is the `editor-mutants` gate check (`ksav/tools/gate.mjs:529`). Fences carry `# mutants:` headers (e.g. `engines.mjs:44-73`, `generated.mjs:47-51`). Deviates from the issue deliberately by running per push instead of nightly (documented in `mutants.mjs:36-44`).
Tests: the runner is the test (`node test/mutants.mjs`, `node test/mutants.mjs --self-test`); it also runs in `ksav/tools/gate.mjs`. Commits in HEAD: `729bb4b5`, `63c5e023`, `5d563713`.

Closing comment: Every declared mutant is executed against its own fence and a surviving mutant fails the run; it is in the gate as `editor-mutants` and the fence headers point at it. Landed in `729bb4b5`; run from `ksav/app/test/mutants.mjs`.

---

## #372 — no generated documents: mutations of the corpus and a grammar walk — **PARTIAL**

Done: Family A (near-miss mutations of real corpus documents) landed as `ksav/app/test/rules/generated.mjs` in the gate as `editor-generated` (`ksav/tools/gate.mjs:891`): seven mutations over the corpus, rules 1-7 (engine answers, offsets in bounds, ranges forward, `text_length`, TS scanner survives, exports survive, PDF/HTML build or diagnose), seeded and replayable; `npm run fuzz` runs 400; mutant `generated-wrong-length` in `ksav/app/test/mutants.mjs:401`; `ksav/engine/tests/fuzz.rs` is the Rust verdict generator. Commits `97f253a7`, `5d563713`.
Left:
- Family B — the grammar walk: well-formed documents generated from the same tables the prelude is generated from (so every command and argument shape occurs), 2,000 documents nightly, compiling in every engine and printing the text given. No such generator exists (`generated.mjs` has only the mutation family; grep for a grammar walk finds none).
- There is no nightly workflow in this tree (`.github/workflows/` holds only `ci.yml`, `deploy.yml`, `release.yml`), so the issue's "nightly" half is absent.
- The "no source syntax printed" assertion is not in `generated.mjs` (rules are survival + length, not printed-syntax).

---

## #373 — retire plaintext.ts to the engine, and the nested-argument answer it gets wrong — **PARTIAL**

Done: the engine answers the words of a range — `ksav/engine/src/words.rs` and the `words` service (`ksav/engine/src/services.rs:183`), commit `2f09cba9`; the nested-argument bug is fixed in `plainText` (`ksav/app/src/plaintext.ts`, commit `1ab850ef`: a call inside an argument's content no longer eats the words after it).
Left:
- `ksav/app/src/plaintext.ts` is still present and is imported by `compile.ts:29`, `ksav-lang.ts:25`, `narrowing.ts:53`, `notedelete.ts:18`, `noteschooser.ts:20`, `panelrows.ts:45`, `review.ts:21`, `wordcount.ts:7`; the deletion commit `f8ffab35` is not an ancestor of HEAD.
- `ksav/app/test/plaintextcost.test.mjs` still holds the long-way definition (`wordsTheLongWay`).
- The DEBT ratchet still lists `plaintext` (`ksav/app/test/rules/ownership.mjs:32`, `ksav/app/test/boundary.test.mjs:73,99`) and the `owners` fence still has its row (`ksav/app/test/rules/expected.mjs:46`).

---

## #386 — Typst: notes in a run of headings print on the page before their headings — **OPEN**

Only a warning landed: `0a3bd489` makes compile read each note's entry page and marker page and warn when the entry is earlier (`ksav/engine/src/notepages.rs`, `notemarks.rs`, `noteindex.rs`, `layout.rs`; test `ksav/engine/tests/pdf_document.rs` note-page warnings), with the upstream report drafted in `decisions/2026-12-22-typst-sticky-restore-leaves-notes.md`. The misplacement itself is unchanged: `ksav/engine/Cargo.toml:21` still takes stock `typst-layout = "0.15"` with no `[patch.crates-io]`, and `ksav/app/test/rules/expected.mjs:133-143` still lists three rules red under #386 (biurim-tos typst note placement; latex 32 and context 34 pages against Typst's 72). The issue's own resolving test is still expected-red. Needs the upstream fix or the `[patch.crates-io]` copy / heading mitigation, both owner decisions.

---

## #387 — Typst: a line with several notes moves to the next page and leaves its first note's entry behind — **OPEN**

Same shape as #386: `681eeaec` adds the warning diagnostic (`ksav/engine/src/notepages.rs`, `notemarks.rs`), no placement fix. `ksav/app/test/rules/expected.mjs:29-34` still lists `engines · avodah-zarah-mishnayos · typst · every note starts on its anchor's page or the next` under issue 387, so the resolving test is still red; upstream typst-layout is unpatched (`ksav/engine/Cargo.toml`).

---

## #425 — PDF text layer: pointed Hebrew copies with doubled letters — **DONE**

Code: `ksav/engine/src/pdftext.rs` rewrites the ToUnicode CMaps of the PDFs the engine writes, dropping a zero-width mark's mapping when its base already maps the same cluster; it covers the Typst export and both TeX engines; the drawn page is untouched (`85eb22f3`, `34ca4719`).
Tests: `ksav/engine/tests/pdf_document.rs:149` `a_pointed_cluster_maps_once_in_the_pdf_text_layer`, `:218` `a_split_pointed_cluster_is_carried_once_in_the_text_layer`, `:237` `a_mark_only_actual_text_span_is_emptied_and_the_drawing_is_kept`, `:166` `the_text_layer_pass_leaves_the_drawing_alone`; `ksav/app/test/rules/expected.mjs:89` records "#425 is fixed" and its rule row has been removed.

Closing comment: A PDF the engine writes maps a split pointed cluster once in its text layer, covering Typst and the TeX engines, so copying/searching pointed Hebrew no longer doubles letters. Held by `pdf_document.rs:149,:218`; landed in `85eb22f3`, `34ca4719`.

---

## #442 — The core answers 3 of 14 document questions — **OPEN**

None of the fix commits are ancestors of HEAD (`dca28b7f` seven answers, `70488d52` note scope/styles/formats, `0608c407` view copies deleted, `1d7ea8b7` Word import — all OUT). The fence's burn-down rows are still listed in `ksav/app/test/rules/expected.mjs:47-61,72-73,114-119`; the view still answers these itself: `ksav-lang.ts` `outline`, `marks.ts:266` `marksIn`, `narrowing.ts:146` `notesSpan`, `interchange.ts:227` `mostlyHebrew`, `numbering.ts:297` `sequence`, `deferred.ts:465` `jump`, and the format readers.

---

## #443 — Two questions have two owners: spans.ts and notes.ts — **OPEN**

Fix commits not in HEAD (`728c7bc4`, `135213a9`, `fdb57bfc`, `403d4eab`, `9b2476b7`, `79e06b22`, `5047c94e`, `ca04dfc5` all OUT). Both duplicates remain: `ksav/app/src/spans.ts` and `ksav/app/src/notes.ts` still exist and are still imported on the typing path; `ksav/app/test/rules/expected.mjs:44,45,59,74,119` still lists the `owners` rows under issue 443 (markup, note index, page-from-position, bracket-lint).

---

## #444 — The editing rules are pure functions in the view — **OPEN**

Fix commits not in HEAD (`abe9353a`, `61ef02a3` OUT). The editing rules are still TypeScript-only: `ksav/app/src/lists.ts` (`addItem`, `splitItem`, indent/outdent/move/setKind/deleteItem), `insert.ts` (`plan`, `tieredNoteHere`, `commandOf`), `brackets.ts`/`bracket-lint.ts`, `headings.ts` (`promote`, `demote`), `structure.ts` (`structureAt`); `ksav/app/test/rules/expected.mjs:62-71,114-116` still lists the fence rows under issue 444; no engine edit service exists in `ksav/engine/src/services.rs`.

---

## #445 — A keystroke re-scans the whole document — **DONE**

Code: `ksav/app/src/spans.ts:1585` `scanMissCount` now counts only a scan taken from nothing, not the windowed incremental rescan (`:1537-1560`, `:2084` `rescan`), and the typing path takes no from-scratch scan (`94a69e9f`).
Tests: the browser fence `ksav/app/test/rules/incremental.mjs:166-171` asserts the target row "typing takes no whole-document scan" (`a.scanMiss === 0`); `ksav/app/test/scanincremental.test.mjs` adds three assertions (commit message: mutation moved `SCAN_MISSES++` back and those three went red); `ksav/app/test/rules/expected.mjs:75` records "#445 is fixed" and its expected row is gone.

Closing comment: The miss counter counts only a scan from nothing, so the windowed rescan a keystroke takes is no longer a whole-document scan and the target row is green. Held by `incremental.mjs:166-171` and `scanincremental.test.mjs`; landed in `94a69e9f`.

---

## #459 — Needs verification: the retry counter fired for the first time — **DONE**

Code: `ksav/app/test/rules/window.mjs` `fileMenu` (`:72-109`) now logs the `#status` text and the menubar's `data-folded` value at the moment the first click fails, and keeps the retry counting (`retries()` at `window.mjs`); `a373e79e` is the commit.
Tests: `ksav/app/test/windowmenu.test.mjs` (a fake page whose File click lands only after N misses; asserts the log line names status and `data-folded`, counts the retry once, and nothing is logged for a first-press success). The underlying flake was explicitly not a product defect ("a second press makes it work, and nothing was lost"); what the issue asked for as the settling instrument is what landed.

Closing comment: The first failed File-menu press now logs the status line and `data-folded`, so the next `--deep` run says which of the two races fired; the flake itself is not changed by design. Held by `windowmenu.test.mjs`; landed in `a373e79e`.

---

## #460 — UAT: the glilah arrangement is confusing — point to one or none it follows, and click to the corresponding part — **DONE**

Code: a box now points at one other box or none and follows it one way (`ksav/app/src/panes.ts`, `panestate.ts`, `panescroll.ts`); forward search reveals the spot in every preview box on screen, linked or not, and a click in a preview goes to the source box that preview follows (`ksav/app/src/reveal.ts`, `panehost.ts`); the mode line says what the box follows (`ksav/app/src/modeline.ts`, `04220519`).
Tests: `ksav/app/test/revealclick.test.mjs` (80 lines: click reveals in any preview, preview click goes to its source), `ksav/app/test/modeline.test.mjs:1-30` (head names the followed box), `ksav/app/test/panes.test.mjs:1-30` (one leader/none), `caretfollow.test.mjs`, `pagecache.test.mjs`.
Commits in HEAD: `8c27fa3e`, `04220519`.

Closing comment: A box follows one box or none, the mode line names it, and a source/preview click reaches the corresponding place in any preview or in the box the preview follows. Held by `revealclick.test.mjs` and `modeline.test.mjs`; landed in `8c27fa3e` and `04220519`.
