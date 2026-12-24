# kalias — sweep for command names matched in one language only

Branch: this worktree (`w-kalias`), two commits off `7553e0ff`.
Nothing was compiled or run: no cargo, no tsc, no test runner. Tests were
written alongside; they are unrun. One new engine test file section in
`docformat.rs` and two app test edits are ready for the next batch's compile.

## What was fixed

### 1. `docnodes::canonical_name` was a second, drifted table (2 commits, first is engine)

`ksav/engine/src/docnodes.rs` kept a hand-written English → Hebrew table for the
document services. It had drifted from the prelude's own pairing:

- `code_`, `linebreak_`, `hline` — the prelude binds `mono`, `lbreak`, `hrule`.
- No entry at all for `blank`, `vspace`, `hspace`, `pbreak`, `cbreak`,
  `defitem`, `deflist`, `verse`, `left_`/`center_`/`right_`, and the note/tier
  English aliases.

Every export helper in `ksav/engine/src/docformat.rs` asks `canonical_name`
(`emphasis_of`, `pair_of`, `atom_of`, `title_level`, `is_dropped`,
`list_kind_of`), so English documents exported to Markdown / Org / plain text
lost `#mono`'s code span, wrote `#hrule`/`#blank`/`#pbreak`/`#lbreak`/`#cbreak`
as nothing, and flattened `#defitem`/`#verse` (two bodies) to a space-joined
paragraph instead of the definition/verse pair (docformat.rs:34-70, 78-79,
813-1016). `edits::edge_of` also failed to see `#left_`/`#center_`/`#right_`
(edits.rs:3220), so the ribbon's alignment readout was unlit in English docs.

**Fix:** `canonical_name` now resolves through the prelude's `command_en`
pairing, cached once in a `OnceLock` (`docnodes.rs:94-119`). Hebrew names and
non-alphabetic names (`_sf_stream_note`) pass through unchanged; English names
map to their Hebrew canonical name. The hand-written table is deleted. The
English-only arms that `docformat.rs` had added for `uline`/`sup`/`sub_`/`scaps`
and the `matches!(name, …)` English dropped list were deleted too — one shared
resolver, not a second list (docformat.rs:34-51, 103-127).

**Tests (unrun):** `docformat.rs` tests
`english_spellings_reach_the_same_export_roles_as_the_hebrew_ones` and
`english_names_of_dropped_commands_drop_too`. Both fail on the old table:
`#mono` exports bare, `#hrule` emits no `---`, `#defitem`/`#verse` flatten.

### 2. App command-name sets were Hebrew-only (second commit)

- `ksav/app/src/codeNotice.ts:14` matched only `#לטך|#קונטקסט`; an English
  `#latex[…]` or `#ConTeXt(…)` escape block opened with no warning. It now
  builds its regex and its LaTeX/ConTeXt label from `bothSpellings` of the two
  commands (`codeNotice.ts:11-24`). Test extended in
  `ksav/app/test/codenotice.test.mjs` (unrun).
- `ksav/app/src/ribbon.ts:344` — `TOGGLES` was a Hebrew-only set, so `#bold`
  did not light the toggle until the command registry arrived; the
  `ITALIC_BY_CLASS` set listed Hebrew names plus only three hand-picked English
  ones and omitted `cite_` (`#מקור`'s English alias), so the italic-from-class
  tooltip was missing for it. Both sets are now built from `bothSpellings`
  (`ribbon.ts:371-387`); the toggle lookup maps either spelling to the Hebrew
  `data-command` name. Source-level assertions added to
  `ksav/app/test/ribbonanswer.test.mjs` (unrun).

## Checked and found clean (no change needed)

- **#486 itself** — the `containers.contains(&n.name)` check in
  `edits.rs:3148-3162` is still the pre-fix form on this branch. The fix is on
  `work/kfix2` (`ced3e2b8`, makes `docmodel::hebrew_name` `pub(crate)` and
  resolves the node through it). Not redone here per the task; it needs the
  kfix2 merge. `docmodel::hebrew_name` was deliberately left untouched so that
  merge is clean.
- **`model/lower.rs` / `model/vocab.rs`** — command names are normalized to the
  Hebrew `Entry` at lowering (`lower.rs:707-716`), so the docx, epub, odt,
  context, latex and typst writers' `Command::Vocab("…")` matches are already
  language-neutral.
- **`docnodes.rs` role tree** — `heading_role` and the `Role` match handle both
  spellings (`docnodes.rs:121-170`), and `level_arg`/`cols_of` read both `רמה`/
  `level` and `עמודות`/`columns`.
- **`docmodel.rs`** — `heading_kind`, `title_heading_name`, `contents_call`
  (`תוכן`/`toc`), `open_heading`, `contents` depth (`עומק`/`depth`),
  `in_contents` (`לא`/`false`), `MARK_CLASSES` (both names), `STYLE_ARGS`
  canonicalization, `restarts` (`התחל_מספור`/`restart_numbering`,
  `המשך_מספור`/`continue_numbering`), `restart_level`
  (`הגדרות_מספור`/`numbering_config`, `אפס_לפי`/`restart_by`) all name both
  spellings. `hebrew_name`/`spelling_set`/`orphan_children` resolve through
  `facts.command_en`.
- **`edits.rs`** — `legal_at` after #486 (except the noted container line),
  `edge_of`, `align_command`, `note_dest` (both `אזור`/`region`, `ערוץ`/
  `channel`, every placement value both ways), `translated` (bidirectional
  value map), `continue_series`/`continue_level` (`רמה`/`level`), `tier_command`
  language-aware, list/table names language-aware (`list_infos`,
  `table_info`). `entity-at` and `after_title_block` go through
  `canonical_name`.
- **`docformat.rs`** — `resolve_deferred` uses the app's note rules
  (`assets/note-rules.json`), which carry both spellings (`body` has `fnote`,
  `refs` has `note_named`, `defs` has `note_body`); `arg_name_of` reads
  `סוג`/`kind`; `list_start` reads `התחלה`/`start`. The note warning
  (`docformat.rs:926-927`) compares against `הערה`|`fnote`, the only two names
  tier 1 has (rules map `הערה_א`→no warn like `fnote`).
- **`lib.rs` reserve lists** — `CHANNEL_DECL`/`REGION_DECL`/`CHANNEL_ARG`/
  `PLACEMENT_ARG`/`FOOT_PLACEMENT`/`HEIGHT_ARG`/`SOURCE_ARG`/`REGION_ARG`,
  `BAND_COMMANDS`, `STREAM_COMMANDS`, `TIER_CHANNELS` all list both spellings;
  `named_arg` is word-bounded in both scripts.
- **`linked.rs`** — `is_anchor` uses the registry's `COMMANDS` pairing;
  `say_command`/`say_arg`/`say_value`/`heading_call` choose a language rather
  than match one.
- **`noteindex.rs`, `geometry.rs`, `document`** — `Rules` comes from the app's
  JSON, both spellings; `geometry.rs:653` lists `הערת_תוכן`|`contentnote`.
- **`diagnostics.rs:589`** — `חסר`/`blank` both handled.
- **word count (`words.rs`, `app/src/wordcount.ts`)** — no command-name
  matching; markup comes from the scan.
- **search (`app/src/find.ts`), hiding/folding (`app/src/hiding.ts`,
  `edits.rs` `FOLD_OPEN`/`FOLD_CLOSE`, `fold`/`fold-closer`/`hide-lines`/
  `hide-block`)** — no language-specific command literals. `hiding.ts` keys on
  `//`/`/*`/`//{`, not command names.
- **`app/src/marks.ts`, `ksav-lang.ts`, `noteindex.ts`, `spans.ts`,
  `style` arg canonicalization** — the Hebrew lists are class/arg registers,
  and the matching call sites use `bothSpellings`/`withAliases` or translate at
  the engine (`engine.gen.ts:731-751`).
- **`app/src/deferred.ts`**, `citation.ts`, `channels.ts` — arg names checked in
  both spellings or canonicalized through `HE_ARGS`.

## UI needed (for the design pass)

No new buttons, panels or screens. Only existing surfaces are corrected:

1. Status-bar notice (`warnForeignCode`): now fires for English `#latex`/
   `#ConTeXt` blocks as it already did for `#לטך`/`#קונטקסט` — same held
   warning, no new control.
2. Ribbon toggle pressed state and italic-from-class tooltip: `#bold`, `#italic`
   … and `#cite_` in an English document now light/annotate the existing buttons
   without waiting for the command registry. No layout change.

## Not verified

- All Rust and TypeScript changes are written only; no compile, tsc or test run
  (task constraint). The next batch needs `cargo test -p ksav` (docformat tests)
  and the app test runner (`codenotice.test.mjs`, `ribbonanswer.test.mjs`).
- The `work/kfix2` merge is still needed for #486's container check in
  `edits.rs`; this branch did not duplicate it.
