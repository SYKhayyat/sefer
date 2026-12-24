# kaudit — audit of the batch merges for lost or doubled behaviour

Worktree: `~/.cache/ksav-crew/w-kaudit`, branch `work/kaudit` (HEAD `a59a0573`).
Writer-only rules honoured: **no `cargo` / `npm test` / `tsc` / build was run**. One
read-only node rule (`test/rules/readers.mjs`) was run and passed. Nothing was pushed.

## Result

No lost behaviour, no doubled handler, no vanished test and no orphaned function
was found beyond what later branches deliberately replaced. **No code changes and no
new tests were made** — there was nothing left to fix that was not already fixed or
deliberately superseded. The two hand-fix commits were reviewed line by line and their
edits are correct (details below).

## Method — every one of the 42 merges in `git log --merges origin/main..HEAD`

For each merge `M` with parents `p1` (mainline), `p2` (branch) and `base = merge-base(p1, p2)`:

1. **Dropped hunks.** For every file the branch changed (`git diff base p2`), every
   non-comment line the branch added was searched in the same file at `M` and again at
   `HEAD`. Anything missing was listed and then traced to the commit that removed or
   rewrote it (`git log -S`, `git show`), to decide whether a merge dropped it or a
   later branch deliberately replaced it.
2. **Lost mainline hunks.** The symmetric check: files mainline changed where the branch
   did not, compared `M` against `p1`. Only two hits (`insertion.ts` in the `kquery2`
   merge — the branch's async `resequenceAt` rewrite; two rule-count constants in the
   `ds8-linked` merge) and both are deliberate.
3. **Missing files.** Every path added by a merged branch was checked for existence in
   HEAD. Only `ksav/decisions/2026-12-22-typing-path-measurement.md` is absent; not
   code, and its content is described in the branch report.
4. **Symbols.** Every function/type a branch added to `ksav/app/src` or
   `ksav/engine/src` was checked for its name in HEAD: every one exists except the
   docx-writer service's functions, which the `ds14-docxout` merge intentionally moved
   from `docx.rs` to `docxout.rs` (kept beside the Word reader), the `ParaExtra::default`
   impl replaced by `#[derive(Default)]`, `write_text_like` removed by the very next
   commit of its own branch, and tests that were renamed in place.
5. **Duplicates.** No duplicate top-level function/const names in any TS module; no
   duplicate `async`/`fn` in a Rust file; no duplicate `match` arm inside a match
   (string and identifier arms checked); no duplicate `STRUCTURE_ACTIONS` id; no
   duplicate service in `services.rs` or duplicate `ServiceName` member; no duplicate
   i18n key and no key present in one language file only; no duplicate action id
   across `ksav/app/src`. The only same-named exports across modules (`actionById` in
   `structure.ts`/`actionsurface.ts`, `scan` in `spans.ts`/`deferred.ts`, etc.) are
   pre-existing and unrelated to a merge.
6. **Vanished tests.** Every `check("…")` name and every `#[test] fn` a branch added was
   looked up in HEAD. All hits were traced to deliberate rewrites (`#444` deleted the
   view-side rules and their tests; `lists.ts`/`bracket-lint.ts` tests were rewritten
   against the engine's answers; `lints.test.mjs` was re-authored in the `kedit` merge
   to stub the engine; `linked`'s "unlinked unit stays" test was replaced by the
   `klink` branch's new "unlinked sorts last" rule). No test file introduced by a
   branch is missing at HEAD.
7. **Match arms / handlers.** Every quoted match-arm string a branch added to the
   engine still exists as an arm in HEAD (including `headingedit`, `noteflow`,
   `bracketedit` operations). All engine services a branch added are still registered
   in `services.rs`; the client `ServiceName` unions still contain every service.
8. **Conflicted merges.** For each of the 17 merges with a non-empty `git show --cc`,
   the conflict resolution was read: `kedit`/`kquery2`/`knotes`/`keng2`/`ds15-uat2`/
   `ds14-docxout`/`ds9-plaintext`/`ds8-linked`/`ds7-docx`/`ds5-scan`/`ds5-view` all
   either unioned both sides (api.ts types, services list, README/README tables) or
   chose the newer side after the older side's tests were moved to the engine.
9. **Rules check.** `node test/rules/readers.mjs` passes (7 checks, 33 readers, 3 model)
   — the merge conflict over `MODEL_OF_VIEW`/`READERS` settled correctly.

## The two hand-fix commits

### `39913792` — app type/lint fixes

- `api.ts`: `HeadingEditOp` gains `"headings"` (the engine has the arm,
  `docmodel.rs:2547`); `NoteFlowAnswer.enabled` added (matches the engine's
  `para-in-note` answer, `edits.rs:2226`). Correct and complete — no member is missing
  from any union type or interface a branch added (checked every added union member and
  field across all merges).
- `deferred-editor.ts` `};` → `},`: fixes a syntax error in the hover tooltip, not a
  behaviour change.
- `editoracts.ts` `String(node.name)`, `exports.ts` `Uint8Array<ArrayBuffer>`,
  `notes.ts` `deferSnippet(...)?.marker ?? chosen`, `noteschooser.ts` `void`,
  `compartments.ts` unused import, `structure.ts` `HeadingEditOp` import/parameter
  type: all type-only or equivalent to the pre-merge code (the `notes.ts` fallback
  matches `applyPick`'s own `pair ? pair.marker : chosen`).
- No branch change was lost by these edits.

### `a59a0573` — engine compile/lint fixes

- `geometry.rs`: `channel_region_cm` was deleted — it was introduced dead in its own
  branch and `auto_notes_region_cm_scan` now calls `foot_regions_cm` directly with the
  same arguments, so no caller or behaviour was lost.
- `docmodel.rs`: `.filter(...).next_back()` → `.rfind(...)`, lifetime elisions,
  `&*frame.name` / `.to_string()` / `legal.iter().any(...)`: equivalent.
- `docformat.rs` `list_start(&node, …)`: matches the function's `&Node` signature.
- `model/channels.rs` `(l, tex![l, index])`: `letters()` yields `char`, so the old `*l`
  was the compile error; the returned `(char, Tex)` is unchanged.
- `model/context.rs` `None => tex![body.trimmed()]`: same value.
- `model/docx.rs` `#[derive(Default)]` on `ParaExtra`, `String::from` literal prefix,
  `features.contains`: equivalent.
- `edits.rs`: the `noteflow_breaks_a_paragraph_inside_a_note_body` test was only moved
  inside `mod tests`; its assertions are unchanged.
- `docx.rs` ceiling test wrapped in `const { assert!(…); }`: same assertions.
- `linked.rs`, `odt.rs`, `epub.rs`, `noteindex.rs`, `scandoc.rs`, `model/{epub,odt}.rs`,
  tests: clippy-only rewrites, no behaviour difference.

## Not checked

- Anything requiring a compiler: Rust type/borrow checking, `tsc`, `clippy -D
  warnings`, `cargo test`, `npm test`, the browser/UAT gate. I could not read the
  compiler's eye view of the merged tree.
- `test/rules/owners.mjs` and `ownership.mjs` (they need `esbuild`, not installed in
  this worktree); their constants were only inspected by hand. `readers.mjs` did run.
- Runtime behaviour: no service was exercised, so a semantic change that both branches
  agreed on (and which compiles) would not be visible to this audit.
- The `.comtai` list is not present in this worktree (no `.comtai/`).

## Candidates examined and dismissed

- `structure.test.mjs` 37 → 19 checks: the `kedit` branch itself rewrote the file
  against the engine answers before merging; no test was dropped by a merge.
- `lints.test.mjs`, `renumber.test.mjs` kquery2 checks that vanished: replaced in the
  same merge by stub-based versions covering the same dispatch.
- `ksav-lang.ts` `plainTextApart` argument dropped: `plaintext.ts` was deleted by
  `ds9-plaintext` and the tooltip now asks the engine's `words` service; the 2-arg
  `FootnoteWidget` is the surviving design.
- `model/odt.rs` / `model/epub.rs` ~85 lines each: the branch code is present in
  rewritten form (e.g. `<text:s>`, cross-chapter `anchor_chapter` href fix, `Props`
  flattened to a plain parameter).
- `geometry.rs` channel declarations / `used_channel_names`: present, method renamed.
- `docformat.rs` Markdown `wrap` table, heading `clamp(1,6)`: present.
- `ksav/engine/src/docx.rs` 71 lines "missing": the export service moved to
  `docxout.rs` in the same merge (kept the reader at `docx.rs`); both modules and both
  registrations exist.
- Orphaned exports (`moveSection`, `isStale`, `modeAt`, `sameCommand`, `matchGroup`,
  `stackAt`, `inComment`): each lost its caller in a deliberate `#444`/`#442` refactor
  commit, not in a merge.

## UI needed

None — this audit changed no code, no surface and no string.
