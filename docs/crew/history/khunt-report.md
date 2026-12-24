# khunt report — bug hunt in ksav/engine and ksav/app

Worktree `~/.cache/ksav-crew/w-khunt`, branch `work/khunt`, base `97b992f7`.
Writer-only task: **no cargo build/check/clippy/test, no npm test, no tsc**
was run. `cargo fmt --manifest-path ksav/engine/Cargo.toml` and
`node --check ksav/app/test/docs.test.mjs` ran. Every Rust/TS test below is
written and **unrun**. No UI changes, no push.

## Fixed — one commit per step

### `d47b550d` — the Org reader keeps tags, longer labels and line-start notes straight
`ksav/engine/src/docformat.rs` — three port-introduced / left-behind bugs:

- **Heading tags never stripped.** `strip_tags` searched backwards for the last
  colon (`t.rfind(':')`), which is the tag group's own closing colon, then
  required the group to start and end with `:`. It could never match, so
  `* כותרת :tag:other:` imported `:tag:other:` as heading prose and never
  recorded `heading tags` in `dropped`. Now the trailing word after the last
  whitespace is the tag group, as the Org reader's original regex had it.
- **Org export duplicated a line-start note.** In `Walk::walk` the note branch
  collected every note into `collected`, then emitted `[fn::…]` inline when the
  note was at line start. The collected copy was also written as `[fn:N] …` in
  the foot definitions, so the note's prose printed twice (and later notes
  numbered off by the count). A line-start Org note is now not collected; the
  other dialects' numbering is unchanged.
- **A citation of a longer label ended another note.** `non_blank_cites` used
  `contains("[fn:1")`, so `[fn:10]` read as a citation of note 1 and stopped
  note 1's definition at the blank line before it. It now requires the label to
  end (`]` or `:`), matching the older `[fn:label[\]:]` rule.

Tests added (unrun): `org_import_strips_heading_tags_and_says_so`,
`an_org_note_at_the_start_of_a_line_is_not_also_a_definition`,
`a_citation_of_a_longer_label_does_not_end_another_note`.

### `314c842e` — the Org reader does not pair emphasis across an inner delimiter
`ksav/engine/src/docformat.rs` — `inline_emphasis` skipped a delimiter that
failed `border_after` and kept scanning for a later one. `path /foo/bar/` became
one italic run and `*a*b*` became bold, where Org's original pattern's content
class (`[^delim]*`) admits no delimiter inside the span. The first delimiter now
ends the candidate whether or not it is a legal close. Test added (unrun):
`org_import_does_not_pair_emphasis_across_an_inner_delimiter`.

### `b6008258` — the Word reader keeps text inside tracked insertions and inline wrappers
`ksav/engine/src/docx.rs` — `paragraph_text` only read `w:r` directly under
`w:p` and runs under `w:hyperlink`. Text inside a tracked insertion (`w:ins`),
`w:smartTag`, `w:sdt`/`w:sdtContent`, `w:moveTo`, `w:customXml` or `w:bdo` was
silently dropped, with nothing added to `dropped`. Added `inline_text` walking
those wrappers; `w:del` and `w:moveFrom` are deliberately not entered (the
deleted text Word stores in `w:delText`). Test added (unrun):
`text_wrapped_in_an_inline_container_still_comes_across`.

### `3a6e1329` — a page-setup or layout write cannot overwrite a save in flight
`ksav/app/src/store.ts`, `ksav/app/src/docs.ts` — `rememberConfig` and
`rememberLayout` read the stored document and wrote it back in two separate
IndexedDB transactions. A debounced save landing between the read and the write
was overwritten with the older body the field write had read — losing every
character typed since the previous save (and a layout write could do the same).
Added `store.update(store, key, change)`, one readwrite transaction with the
`get` and the `put` in it (a thrown `change` rejects and aborts rather than
hanging), and moved both `rememberConfig` and `rememberLayout` onto it so the
read and the write cannot be parted by `putDoc`'s transaction. Test added
(unrun) in `ksav/app/test/docs.test.mjs`: a page-setup write beside a save, and
a layout write beside a save, keep both the saved body and the written field.

## Found and not fixed

- **`docs.pushSnapshot` lost snapshot under concurrency.** It reads the whole
  history list, appends, then writes the record and its `#latest` pointer in two
  puts. Two overlapping calls (the auto-snapshot timer and a take-before-restore,
  or two tabs) can both read the same list and the later write drops the other
  snapshot; `clearHistory` can likewise be undone by an in-flight push. Same
  read-modify-write shape the commit above fixed for config/layout; not fixed
  here because fixing it safely also means deciding how one transaction covers
  both the `history` record and the `#latest` key.
- **`docs.collectAssets` sweeps blobs another save is about to reference.** It
  reads every document record and deletes any asset hash not in that snapshot.
  A concurrent `putDoc` (another tab, or an import while an autosave is in
  flight) writes its asset blob in `fileAssets` before its document record is
  committed; a sweep that runs in that window deletes the blob, and the record
  then points at an empty hash. (`putDoc`'s own sweep runs after its write, but
  another tab's or another save's sweep does not know about it.) Fixing it needs
  a cross-store transaction (`docs` + `assets`) or a grace policy — not attempted.
- **`snapshots.restoreSnapshot` / `fileui.reloadFromDisk` ignore whether the
  pre-restore snapshot succeeded.** Both `await takeSnapshot(true)` and then
  replace the editor body regardless. `takeSnapshot` returns `false` both for
  "unchanged since the newest snapshot" and for "the history write failed"
  (`takeSnapshot` catches and reports via banner), so a storage-full failure
  silently loses the current text on restore/reload. Distinguishing the two
  needs a change to `takeSnapshot`'s return contract.
- **`find.ts` case-insensitive source hits assume the fold preserves length.**
  `fold(query).length` is used for `to`, and a lowercasing that changes length
  (e.g. `İ` → `i̇`) would put the end past the match. Only affects non-Hebrew
  unusual characters.
- **`from_org` property-drawer test is a prefix test.** `trim_start().to_lowercase().starts_with(":properties:")`
  treats a prose line beginning `:properties: something` as a drawer and skips
  through to `:END:` (or EOF), dropping the lines after it. The original regex
  required the marker alone on its line.
- **`docformat::tidy` has a redundant/contradictory blank-line loop** (collapses
  once for `>=2` blanks then again for `>2`); output is mostly right but the
  first loop's `collapsed.len() >= 2` condition makes the intended ceiling
  unclear. Not a confirmed user-visible defect, left alone.

## Checks run / skipped

- Ran: `cargo fmt --manifest-path ksav/engine/Cargo.toml` (parsed and formatted
  the edited Rust files), `node --check ksav/app/test/docs.test.mjs`.
- Not run (writer-only rules): cargo build/check/clippy/test, npm test, tsc,
  eslint. All new tests are unrun; `store.update` and the edited TS modules have
  not been type-checked by a compiler.
- Skipped: the engine suite and app suite entirely; browser fences not touched.

## UI needed

None for the fixes above. No new buttons, screens or controls were added.
