# Girsa #22 and #52 — data and engine layers

Branch `merge-g22`, worktree `~/.cache/ksav-crew/w-g22`.
Writer-only: no compile, test, clippy, npm or tsc was run. `rustfmt` was run on
the new/modified Rust files only. Work is committed in three commits; working
tree is clean.

## Commits

- `80698f37` `Read the Aramaic and rashei-tevot dictionaries from versioned, sourced files (#22 items 1-2)`
- `fa1d096e` `Expose the Aramaic and rashei-tevot dictionaries over MCP (#22 items 1-2)`
- `ba504644` `Record that #52's engine layer is in the tree and what is left of it`

## Per item

### #22 item 1 — Aramaic–Hebrew dictionary: DONE (engine/loader + MCP)

`girsa_corpus::dictionary::aramaic` reads `aramaic.json` at the corpus root
(schema, provenance, normalize-keyed lookup, metadata-stamped cache) and MCP
tool `aramaic` asks it. Every entry carries `source` and the file's `version`;
a source-less entry or version-less file refuses the whole file; answers are
`told` / `silent` / `unread` / `no_file`, and every sense under a headword is
kept in file order. Held by six invented-fixture tests in
`crates/girsa-corpus/tests/a_dictionary_says_where_its_words_came_from.rs` and
one over the wire in `crates/girsa-mcp/tests/a_dictionary_says_where_its_words_came_from.rs`.
**No real rows ship.**

### #22 item 2 — ראשי תיבות dictionary: DONE (engine/loader + MCP)

`girsa_corpus::dictionary::acronyms` reads `acronyms.json` at the corpus root
with the same schema and four answers; MCP tool `rashei_tevot` asks it. Joined
by `girsa_hebrew::normalize`, so both gershayim spellings and final/medial
forms are one key; multiple expansions are kept in file order. Same tests cover
it alongside the Aramaic loader. **No real rows ship.**

### #22 item 3 — Daf Yomi Yerushalmi: SKIPPED

Nothing was built. What is needed is the real published calendar table
(masechtot in order, per-masechet daf counts, cycle start, and the skipped days
— Yom Kippur and Tisha B'Av per `docs/not-yet.md`), plus a decision whether it
ships as a versioned corpus data file or a compile-time table. The tree has no
Yerushalmi works in the checked-in shelf manifest (`docs/shelf/manifest.json`)
to derive dapim from, and `docs/otzar-habina-review.md` H1 explicitly says
“Only with a published, licensed calendar; do not derive”. The luach
(`girsa_app::luach`) is currently a pure compile-time function; wiring a data
file would also touch `app/src-tauri/src/commands/luach.rs` and the limud UI.

### #22 item 4 — Measurement converter: DONE (already in tree)

Verified present and untouched: `crates/girsa-app/src/measure.rs`
(`convert`/`convert_both`, `CAVEAT`, Naeh + Chazon Ish) and MCP `shiurim`,
with `crates/girsa-app/tests/shiurim_are_told_with_their_source.rs` and
`crates/girsa-mcp/tests/shiurim_are_told_with_whose_opinion.rs`.

### #22 item 5 — Windows-1255 / CP862 decoding and visual order: DONE (already in tree)

Verified present and untouched: `crates/girsa-corpus/src/import/mine.rs`
`decode` (cp862 / windows-1255 / iso-8859-8) and `turn_visual`; per `PLAN.md`
this is item 5 plus the visual-order proof. Not re-run.

### #22 item 6 — Richer deep-link params: SKIPPED

No code was changed. `?index=`, `?m=<text>`, `?mode=` and the Windows Jump List
need a defined contract before implementation: the only `girsa://` parser is
`sefer-crates/crates/girsa-post/src/link.rs` (currently owned by the other task
on branch `merge-bugs`; I did not touch `sefer-crates`), Otzaria's
`deep_links.md` is not in this tree and no web fetch was allowed, and the
window landing (`app/src-tauri/src/post.rs`, `app/src/main.ts`) would need new
UI to consume a highlight/mode. `docs/PLAN-2026-12-17.md` item 20 also records
this as waiting on “item 4 for the deep-link contract”.

### #22 item 7 — External catalogs (HebrewBooks, etc.): SKIPPED

A network feature: spec.md §14 makes offline the product and requires an
explicit button; it also needs an API/terms decision and owner permission
before any network call. No code or network request was made.

### #52 biographies — engine layer: DONE (already in tree); data layer: SKIPPED

Verified present and untouched: `crates/girsa-corpus/src/biography.rs`
(`Biographies::read`/`open`, `answer`, provenance `source` + file `version`,
four `Answer` states, refusal of duplicate lives and sourceless/versionless
files, metadata-stamped cache), MCP `biography` and `commentator`’s
`biography` field, `crates/girsa-corpus/tests/a_biography_says_where_it_came_from.rs`
and `crates/girsa-mcp/tests/a_biography_is_told_with_its_source.rs`. The
standalone `biography` MCP tool already answers an author of a base text with
no register entry. I updated the stale sentence in
`docs/PLAN-2026-12-17.md` item 15 (`ba504644`) to record that this is in the
tree.

The prose data is **not** built: `biographies.json` does not ship and no
dataset/licence has been chosen, so on every real shelf the answer is
`no_file`. Nothing was invented.

## What I am unsure compiles

- Nothing in the new code was compiled or tested (rule of this task). The
  dictionary module and its two tests are new Rust; risks are the
  internally-tagged `serde` `Answer`, `thiserror` named-field variants, and the
  `json!` calls that name `word`/`acronym` and then borrow `&word` in the same
  macro. That last shape mirrors the existing `biography` MCP function
  (`tools.rs`), which is already in the tree, but it is unverified here.
- `docs/coverage.md` counts were updated by hand to match the tree
  (`integration-girsa-corpus` 10→11, `integration-girsa-mcp` 8→9); the two
  gates that read them were not run.
- I did not add coverage-manifest/mutation rows for the dictionaries; the
  existing `check-coverage` gate does not require them, but the record normally
  has them for high-risk guards.

## UI / shell changes needed (not made)

- **Dictionaries:** add thin Tauri commands wrapping
  `girsa_corpus::dictionary::aramaic::answer` and
  `dictionary::acronyms::answer`, then a selection-menu/toolbar lookup (e.g.
  “look up in Aramaic dictionary”, “decode acronym”) that shows entries with
  their source/version and shows `no_file`/`silent`/`unread` as themselves.
  There is currently no shell command or window surface for either dictionary.
- **Biographies:** a window surface that shows the biography text with its
  `source` and `version` beside it (for a person in the commentator/timeline
  view or a name lookup), keeping the three absence states distinct
  (`no_file`, `unread`, `silent`). The MCP tool exists; the window does not.
- **Daf Yomi Yerushalmi** (if added later): a limud row in the existing luach
  surface, only once real calendar data exists.

## Decisions the owner must make

1. **Dictionary datasets and terms** for the Aramaic–Hebrew and rashei-tevot
   dictionaries: which collection(s), under what licence, and whether to ship
   them in this tree as `aramaic.json` / `acronyms.json` at the corpus root
   (schema in `crates/girsa-corpus/src/dictionary/mod.rs`). Otzaria's own tools
   are Personal Use License; nothing was lifted.
2. **Biographies dataset and terms** (#52): which dataset (the issue comment
   suggests Otzar HaBina, with #66/#67 outreach) and whether the already-built
   JSON shape (`biographies.json`, version/source envelope) stands or the
   issue comment's TSV proposal is wanted. A loader with no rows is already
   honest, but real data and its importer need the source choice.
3. **Daf Yomi Yerushalmi**: whether to carry a published, licensed calendar
   (and which one), as a corpus data file or a compiled table; do not derive
   it. Confirm the skipped-day rule and cycle data from that source.
4. **Deep-link parameter contract**: the exact `girsa://` grammar/semantics
   for `?index=`, `?m=<text>` highlight and `?mode=`, whether `girsa-post`
   (shared, other repository/branch) is extended or Girsa parses the extra
   params itself, and whether the Windows Jump List is wanted. UI highlight
   behaviour also needs a decision.
5. **External catalogs**: whether to add any (HebrewBooks etc.), which API and
   terms, and an explicit-button/offline ruling under spec §14 before any
   network code is written.
