# Klink report — linked commentary ordering and source-heading transfer (engine side)

Worktree `~/.cache/ksav-crew/w-klink`, branch `work/klink`.

## What the tree already had

The issues' engine implementation was already in the base tree, from the merged
`work/ds8-linked` branch:

- `24fe9adc` — `engine/src/linked.rs` (2940 lines): `base_order`,
  `explicit_order`, `sort_commentary`, `note_plan`, `transfer_headings`, the
  `linked` service (`POST /linked`, five ops), tests, and the wiring through
  `services.rs`, `lib.rs`, `facts.gen.json`, generated `services.gen.ts` /
  `sw-services.gen.js` / Emacs tables, `api.ts`, `transports.ts` and README.
- `bca1ae62` — deleted the old TypeScript `app/src/linked.ts` and its test; the
  engine's `linked` service is now the only implementation.

That covered the core of #64 and #68, but one requirement from the #64
clarifying comment was not met: an unresolved commentary unit was left as a
**barrier**, while the comment says a unit with no title is an orphan that sorts
last keyed `Infinity`, as `deferred.ts::sortBodies` already does. The #68
resolving test's transferred-heading-under-each-interweave-flag case was also
missing.

## What this session changed

Commit `52172ee2` — **fix(linked): unresolved commentary units sort last and the
resolving cases are covered (#64, #68)** — one file:
`ksav/engine/src/linked.rs`.

### #64 ordering

- `sort_commentary` now sorts every in-scope unit stably by base rank, with
  unresolved units (a dangling linker whose key matches nothing, and a titleless
  orphan with no key at all) last keyed `Infinity`. Among unresolved units the
  written order is kept. Units outside `scope` stay where they are.
- `unlinked` still reports every unresolved unit (`source` is `"set"`/`"anchor"`/
  `"heading"`/`"none"` for callers that want to distinguish dangling from orphan).
- Documents/header comments updated to state the orphan-last rule.
- New tests:
  - `a_dangling_linker_sorts_last_and_is_reported_unlinked` — full order, `moved:
    5`, placed slot, unlinked list, second sort is a no-op.
  - `a_unit_with_no_title_is_an_orphan_and_sorts_last` — paragraph units with
    `linkers: [Some("א"), null, Some("ב")]`, orphan moves last, `moved: 2`,
    `source: "none"`, second sort no-op.
  - `the_resolving_corpus_sorts_five_units_and_files_the_unresolved_last` —
    out-of-order peirush on five mishnayos with a duplicate linker (both on
    `משנה ב`, stable order kept), a dangling linker (`לא קיים`), and a titleless
    orphan; asserts output order, `moved: 8`, placed slots, unlinked list,
    orphan last, and idempotence.

### #68 heading transfer, against the resolving test

New/added tests in the same file:

- `levels: [2]` only (in the existing `the_base_headings_are_copied_at_the_sort_boundaries`)
  — copies only `פרק א`/`פרק ב`, `skipped: 1`, no `#כותרת1[ספר א]`.
- `regenerating_after_editing_the_base_heading_replaces_the_copy` — transfer,
  edit A's heading text (`ספר א` → `ספר ב`), regenerate on the same B text
  strips the old marker block and writes the new heading.
- `a_heading_the_writer_already_wrote_is_not_duplicated` — identical heading on
  the unit boundary is left alone rather than copied a second time.
- `an_explicit_title_overrides_the_units_heading_when_transferring` — a linker
  title supplied in `linkers` overrides the unit's own misleading heading and
  transfers the heading of the explicitly targeted A reference.
- `a_duplicate_linker_shares_one_heading_and_unresolved_units_are_skipped` —
  two units on one base reference share one injected heading, dangling/orphan
  units are skipped (`skipped: 2`).
- `a_transferred_heading_lands_in_its_unit_under_each_interweave_flag` — for
  both `Interweave::Reserve` and `Interweave::Append`: sort (`moved: 2`),
  transfer (`inserted: 1`, heading in unit 0, level 1), then `note_plan` under
  the flag asserts the commentary note is in unit 0, under base note 0, number 1
  in channel `פירוש`, placement `foot` vs `end` and the matching `#ערוץ(…)`
  declaration, while the base text's own note stays number 1 under both flags
  (the reserved-sequence answer to the numbering question — base notes are never
  renumbered). Under both flags a second `sort_commentary` has `moved: 0`,
  regenerating the transfer is byte-identical, and `inserted` stays 1.

The existing tests for set titles, anchors inside base footnotes, explicit order,
scope, stability, reserve/append, deferred-footnote marker ranking and the service
edges remain unchanged and still apply.

## Decisions recorded against the issues' open questions

- **Ordering key:** a set title (`linkers` array from the editor) first, then an
  invisible `#עוגן("…")` anchor (already an existing command, prints nothing),
  then the unit's own heading. Explicit always wins. No new command/vocabulary
  was added.
- **Orphan / dangling:** both sort last, unresolved-key stable; `unlinked` reports
  them separately by `source`. Orphans do not get a holding heading in V1
  (transfer skips them and reports `skipped`).
- **Duplicates:** stable input order; both units sort adjacent under the same
  rank and share one transferred heading.
- **Footnote flag:** `Reserve` is the default; `Append` is the other value. Both
  are per-call options in `note-plan`; no renumbering of the base text's notes
  (reserved separate channel), asserted under both flags.
- **Transferred headings:** copies are marked `// ksav:from-source`; regenerate
  strips and rewrites them; a copied heading is never read back as a unit title.
  An unshifted copy keeps the base heading call verbatim; a shifted copy is
  rebuilt as `#כותרתN`/`#hN` (levels 1–6) or the generic heading call.
  Levels are set explicitly; an ordinary copied heading has no `outlined:false`
  override (left as a design choice for the UI pass).
- **Cross-document:** the engine takes A and B as separate text strings, so a
  base text in another open document/Girsa packet is already supported at the
  service level.

## What was checked (and what was not)

- **Not run:** per the writer-only rules I did not run `cargo build`, `cargo
  check`, `cargo test`, `cargo clippy`, `npm test` or `tsc`. All new Rust tests
  are **written but unrun**; builds are batched later. Type-level compilation of
  the whole engine is therefore unverified here.
- **Run:** `cargo fmt --manifest-path ksav/engine/Cargo.toml -- ksav/engine/src/linked.rs`
  (parses and formats cleanly) and `git diff --check` (clean). No generated
  files needed regeneration because no service name, option shape or wire field
  changed.
- No metered tools, web search, subagents, push or `gh` were used.

## UI needed (collected for the one design pass; no UI was changed)

1. **Linked commentary panel/command** opened on the commentary document:
   - choose Box A (base text): another open document, a shelf/library document,
     or the whole/part of the current document; when another document is chosen
     the client sends its text as `base`;
   - show Box B's units (opening heading/anchor, first words), each with an
     editable **ordering title** — including titles that are not displayed and
     fall back to anchor/heading; this is the `linkers` array;
   - show **preview** before applying: `moved` count, resulting text/diff, and
     the `unlinked` list (with key/source: dangling vs orphan) so users can fix a
     typo before sorting; orphan units visibly shown as going last;
   - **scope** control (whole document / current section / selection →
     `scope.from/to`), **level** selector for unit boundaries when headings are
     nested;
   - **footnote-interweave toggle**: `reserve` ("at the page foot, interleaved",
     default) vs `append` ("collected at the end"), plus channel-name field;
     show the `#ערוץ(…)` declaration line and state that base note numbers do not
     change. Store the choice as a document setting (so re-sorting does not have
     to re-ask) and record the flag value in the **undo entry** name/message, so
     a re-sort that flips interleaving is a visible, undoable step;
   - apply as an undoable edit with the count.
2. **Transfer headings** companion action on the sorted commentary:
   - base text shared with the panel; **levels** checkboxes/multi-select
     (`levels: [2]` etc.), base **scope** range, **level shift** control
     (clamped 1..9), preview of `inserted` headings (text/level) and `skipped`
     units;
   - **Regenerate** command to re-run from edited A; explain the
     `// ksav:from-source` marker (one-time copy, not live sync) and that later
     sorts will not read copied headings as titles;
   - optionally expose `outlined` as a UI choice if a design decision is made to
     keep transferred headings out of `#תוכן`.
3. **Localization/status text** in `i18n-he.ts`/`i18n-en.ts`, and a browser/UAT
   journey for sort → preview → apply, unlinked/orphan display, reserve vs
   append, transfer/regenerate, and undo showing the interweave flag.
