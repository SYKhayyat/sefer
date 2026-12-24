# kmisc — remaining items (#373, #126, #164)

Branch `work/kmisc` (this worktree). Writer-only: no cargo/npm/tsc/test run; two
`.mjs` files were syntax-checked with `node --check`. Commits:

- `b79e0726` `fix(tools): the lexer measurement loads no deleted module, and the reader counts match the tree (#373)`
- `3e6b19f7` `chore(editor): the leftover motion wiring a deleted setting left behind (#126)`
- `1030915c` `test(bindings): #164's character-key fence covers aliases and is named at the derivation site`

## #373 — retire `plaintext.ts` to the engine

**Already in the tree** (not redone): `f8ffab35` deleted `plaintext.ts` and
moved every reader to `words.ts` / the engine's `words` service (`words` is in
`engine/src/services.rs`, `api.ts`, `transports.ts`, `services.gen.ts`);
`engine/src/words.rs` holds `tests::long_way` (moved from the deleted
`plaintextcost.test.mjs`) and the corpus fence; the nested-argument sentence is
held at one and two levels in `the_nested_argument_sentence_comes_back_whole`;
`boundary.test.mjs` has the lowered `READERS = 83` and four-entry `MODEL`.

**What was still broken / stale (fixed in `b79e0726`):**

- `ksav/app/tools/measure-lexwasm.mjs` still called
  `loadMany(["spans", "lexwasm", "plaintext"])`, so `npm run measure:lex` failed
  on the missing module before doing anything. It now loads `spans` and
  `lexwasm` only, checks the two scans agree, and measures the wasm call and
  the full scan. The header records that the third row (`plainText`) moved to
  the engine with #373.
- `ksav/app/src/lexwasm.ts` named `plainText` as a synchronous reader; removed
  from the example list.
- `TEST-STAGES.md` still gave the reader population as "42 modules today" /
  "17 of the 42 are `model`" and named `plainText(`. Measured from the tree
  (`readers.mjs` rule, `ownership.mjs` `CLASSIFIED`): **41 modules, 15 of them
  model**, and the example list is now the three tokens `readers.mjs` actually
  matches (`docTextOf`, `sliceDoc(`, `scan(`).

## #126 — [UAT 14] source navigation skipping Typst markup

**Already decided in the tree:** the issue's comments describe `motion.ts` and
`sourcemotion.ts` (commits `42839900`, `7952db97`), but the later frontend
decision (`decisions/2026-11-23-frontends-are-views-in-boxes.md`: "narrows #126
to raw source") deleted both in step 9a (`63155dfd`) and deleted prose mode in
step 9b (`c694dbd7`). Source mode is raw by definition; writer mode draws prose
with atomic scaffolding (`writerAtomic` in `ksav-lang.ts`, installed in
`compartments.ts::proseOrRaw`) and is what answers the "skip Typst markup"
behaviour. So the remaining keymap/setting work described in the old comments
was superseded, not left undone.

**Stale leftovers of that deletion (fixed in `3e6b19f7`):**

- `ksav/app/test/editorstate.test.mjs` passed a `motionKeymap: () => []` in the
  `buildExtensions` deps after `StateDeps` stopped declaring it (its comment
  still spoke of #126's setting), and the file header still said the stack is a
  function of `prose` and "two callbacks" (now one, `structureKeymap`).
- `ksav/app/src/main.ts` carried an orphan comment above the shortcut section
  describing "the source's movement keys (#126) ... asked for at keypress
  time"; no such module or keymap exists. Removed.
- `PLAN.md`'s #126 line said the deleted files were the shipped code. Rewritten
  to record the supersession and that writer mode's stops are the remaining
  owner judgement.

**Not done here, deliberately:** item 3 of the last #126 comment — Vim/Emacs
`w`/`b`/`Alt+f` inheriting the "stops" — referred to the deleted semantic motion
keymap, so there are no stops for them to inherit. Writer mode's atomic ranges
are respected by CodeMirror's own commands; the Vim/Emacs packages implement
their own motions (`@replit/codemirror-vim` / `-emacs` do not call
`moveByChar`), so whether hidden scaffolding should be atomic under their
motions is a fresh decision, not a cleanup.

## #164 — the `e.code`/`e.key` split

**Already in the tree:** the fence the issue's comment asked for is in
`ksav/app/test/keylayout.test.mjs` (added 2026-12-22): no shipped `DEFAULT_KEYS`
entry is a bare or Shift-only character key, and the ledger entry
`decisions/2026-10-22-accepted-debts.md` (item 7) records it as fenced. The
pay condition (a binding entry actually needing a bare character key outside
the editor) has not arrived, and `runShortcutOutsideEditor` in `main.ts` also
declines any press without Ctrl/Meta/Alt, so no mechanism change was warranted.

**Changed in `1030915c`:**

- the fence read only `DEFAULT_KEYS`; it now also reads `KEY_ALIASES` (a
  shipped alias is a shipped binding; both current aliases carry `Mod`/`Alt`,
  so nothing is newly refused).
- the comment at the derivation site (`bindings.ts::eventToKey`) now says the
  fence holds the bare/Shift-only class, not just that a test exists.

## UI needed (for the design pass)

- **#373:** none. Readers already show the engine's words; no surface changes.
- **#164:** none. This is keybinding resolution, no screen.
- **#126:** no new button or screen added. Note for the design pass: the
  original semantic `sourceMotions` setting row is deliberately gone (deleted
  in `63155dfd`); the existing writer/source mode line is the surface that
  replaces it. If the owner's hands-on check of writer mode says the stops are
  wrong, that is a behaviour decision first, not a new control to add blindly.
  `ksav/app/test/rules/uat.mjs:127` still carries the note "tracked by #126
  (open)" — accurate until the issue is closed.

## What was checked / not checked

- `node --check` on the edited `measure-lexwasm.mjs` and `keylayout.test.mjs`
  (both pass); the editor state test file was syntax-checked before its commit.
- Read the real signatures and exports (`StateDeps`, `wireCompartments`,
  `loadMany`, `spans.scanFromScratch`, `KEY_ALIASES`, `owner`/`readers` tables)
  before editing.
- **Not run:** cargo build/check/test, npm test, tsc, the suite, `measure:lex`
  itself (it needs esbuild/node_modules and is outside the writer-only rule),
  or anything in the real UI. Tests touched (`keylayout.test.mjs`,
  `editorstate.test.mjs`) are unrun; the `keylayout` change is additive and the
  `editorstate` change only removes a dep key the interface no longer reads.
