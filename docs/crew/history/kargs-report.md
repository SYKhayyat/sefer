# kargs report — sweep for lost arguments / spelling / labels on rewrites

Baseline: `work/kargs` at `7553e0ff`. The #485 fix (`2a437ac4`, `notes.ts` inline
`retargetNote`) is NOT an ancestor of this worktree; it was not redone here (it
lives on `work/kfix2`). Everything below is new to this branch.

## Real losses found and fixed

### 1. Heading promote / demote / set-level dropped every argument on the heading

- Where: `ksav/engine/src/docmodel.rs`, `set_level` (old code rebuilt the whole
  head from `open_heading(h.lang, level)` and spliced it before the body).
- Loss: `#כותרת2(בתוכן: false)[שני]` promoted became `#כותרת1[שני]` — the
  `בתוכן: false` written by `toggle-in-contents` (and any other argument on the
  call) disappeared. English `#h2(outlined: false)[two]` lost `outlined` too.
  Crossing level 6 also dropped the argument list.
- Fix: `set_level` now rewrites only the command name (named headings) and the
  `רמה:` / `level:` value (generic headings), preserving every other argument and
  the writer's spelling. `level_arg_span` gives the value span; `level_arg` uses
  it. New test `heading_edit_keeps_a_headings_arguments_when_it_re_levels`
  covers Hebrew, English, a generic heading with an extra argument, and crossing
  level 6 with and without arguments.
- Commit: `0a73c023`.

### 2. `writeChannel` dropped arguments it did not know about

- Where: `ksav/app/src/channels.ts`, `writeChannel` rebuilt the declaration via
  `channelLine` from four fields (source, placement, region, height).
- Loss: `#ערוץ("ביאור", מקור: "הערה", מספור: "א", גובה: 2cm)` rewritten for a
  placement change lost `מספור: "א"` (unlike `writeDestination` and
  `writeRegion`, which already preserve unknown arguments).
- Fix: the declaration is rebuilt from the existing argument map, keeping every
  argument outside the four managed keys and rewriting only the fields asked
  for, in the same pattern as `writeDestination`. New test in
  `ksav/app/test/channels.test.mjs` asserts an unknown argument survives a
  rewrite.
- Commit: `5d5c35a1`.

### 3. Export expansion of a nested deferred marker lost its layout kind

- Where: `ksav/engine/src/docformat.rs`, `expand` (inside `resolve_deferred`).
- Loss: a marker written `#הערה_בשם("ב", סוג: הערה_ב)` inside a deferred body
  was expanded as `#הערה[...]` (the default note) on dialect export, dropping
  the tier command; the top-level path already read `סוג:`. Same class as #485.
- Fix: new `ref_kind` parses the marker's own `סוג:` / `kind:` argument, used by
  both `resolve_deferred` and `expand`. New test
  `a_nested_deferred_marker_keeps_its_layout_kind` calls `resolve_deferred`
  directly and checks the tier command survives.
- Commit: `078bf097`.

### 4. Table operations rewrote the spelling of cells

- Where: `ksav/engine/src/edits.rs`, `cell_source`.
- Loss: every cell was rendered from `names.cell` / `names.header` derived from
  the table command's language, so a cell written with the other spelling
  (`cell[...]` inside a Hebrew `#טבלה`, or `כותרת_תא` inside `#mktable`) changed
  spelling on insert-row / insert-column / delete / merge / etc.
- Fix: `TableCell` remembers the cell command as written when it is an ordinary
  or header cell; `cell_source` uses it (blank cells still take the table's
  default spelling, merged cells still use the merge command). New test
  `table_edits_keep_the_cells_own_spelling` in `edits.rs` covers a header and a
  normal cell in a mixed-spelling table.
- Commit: `93dad3e2`.

## Checked and found clean (no lost arguments / command / language)

- `ksav/app/src/deferred.ts`: `retargetRef`, `referenceText`, `removePair`,
  `deferInlineNote`, `inlineDeferredNote`, `inlineAllDeferredNotes`,
  `resolveDeferred` (keeps `kind` and `rest`, and `hash`), `sortBodies`,
  `renumberNotes` (touches only the name literal, quotes restored).
- `ksav/app/src/notes.ts` (apart from the known #485 inline `retargetNote`
  change living on `work/kfix2`): `deleteNote` slices, `scaffold` /
  `destinationLines` / `prepend` insert whole lines, `applyPick` / `preparePick`
  only build new snippets, `destRest` preserves every argument other than the
  destination.
- `ksav/app/src/channels.ts`: `setDeclaredArgs` edits values in place and keeps
  other arguments, `writeDestination` and `writeRegion` already carry unknown
  arguments forward.
- `ksav/app/src/styles.ts`: `setStyleArgs` keeps all parsed named arguments
  (unknown ones included) and only re-renders the call; `setInstanceArgs` is
  in-place (argument spans, no rebuild); custom style rendering keeps
  `param` and all arguments.
- `ksav/app/src/alignment.ts`: delegates entirely to `insertedit plan`;
  `engine/src/edits.rs::align_plan` retargets the command name span and wraps
  only fresh spans, leaving arguments and body intact.
- `ksav/engine/src/edits.rs`: list `add`, `split`, `break`, `para`, `indent`,
  `outdent`, `delete`, `move` splice slices and preserve list/item arguments and
  body text; `set-kind` rewrites only the list command name. `insertedit`
  `plan`/`edge-at` and `noteflow` note deletion preserve body/other arguments.
  Table operations preserve the table's `options` strings and cell bodies.
- `ksav/engine/src/docmodel.rs`: `toggle_in_contents` keeps other named
  arguments; `set_contents_depth` keeps arguments outside `עומק`/`depth`
  (only reformats the list); `numbering resequence` rewrites only the numeral
  body; `unwrap`/`commandedit unwrap` deliberately drop the wrapper call.
- `ksav/app/src/customstyles.ts`: apply nests a style, unwrap removes the
  matching call; neither rebuilds an existing parameter list.
- `ksav/engine/src/edits.rs::apply_edits`, `move_section`, `delete_section`
  move or delete whole spans without rebuilding calls.
- find/replace is CodeMirror's `search` over plain text; no structural
  rewriting.
- Export round trips: Markdown/Org/plaintext export delegates to
  `docformat::render`; `resolve_deferred` and `ref_parts` preserve the marker's
  `rest` and `kind` (after the fix above). Org import builds new markup rather
  than rewriting existing calls.
- `ksav/app/src/girsa.ts` and `engine/src/post.rs` move whole source spans and
  do not rebuild Ksav command calls.

## Known limitation noted (not fixed)

- Table operations still re-render the table from cell bodies and normalized
  whitespace; comments interleaved in the table call's argument list are not
  carried through. That is formatting loss in the table renderer, not an
  argument/command loss, and fixing it needs a row-aware renderer. No test or
  change was made for it.

## Verification

- Ran `node --check ksav/app/test/channels.test.mjs` (OK).
- Ran `cargo fmt --manifest-path ksav/engine/Cargo.toml` (clean).
- Per the task, did NOT run `cargo build/check/clippy/test`, `npm test` or
  `tsc`. The new engine tests (`docmodel.rs`, `docformat.rs`, `edits.rs`) and
  the new app test are written but unrun.

## UI needed

None — no user interface changes were made.
