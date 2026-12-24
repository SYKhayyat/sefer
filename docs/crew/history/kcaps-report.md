# kcaps — issue #484: nesting is unlimited everywhere

Branch work in `~/.cache/ksav-crew/w-kcaps`. Heading levels were not touched
(another writer's job). No builds, tests, cargo, npm test or tsc were run (writer-only
task); all Rust/TypeScript changes are hand-checked, tests are written and unrun, and
`node --check` passed on the edited `.mjs` files.

## Limits found and what they were replaced with

1. **`ksav/engine/src/include.rs` — `MAX_DEPTH = 8` (include chain depth).**
   Removed, along with the `depth` parameter of `expand_into`. A cycle is still refused
   exactly by the open-part stack (`walk.said` dedupes the message), and a runaway is
   still stopped with a visible problem by the existing size guards (`Limits` lines
   warn/refuse and `MAX_BYTES`). No silent cut remains.

2. **`ksav/app/src/parts.ts` — `MAX_DEPTH = 8` (client-side include collection).**
   Removed. The `seen` set is what terminates the walk (every name looked up once), so
   loops terminate and a chain/diamond of any depth is followed to the end.

3. **`ksav/engine/typst/ksav.typ` — `_ch_walk_max = 16` (channel source chain).**
   Replaced by `_ch_chain(t, name)`, which walks the chain with a `seen` array and
   `panic`s with a bilingual diagnostic naming the channel when it revisits one.
   `_ch_depth` is now the chain length and `_ch_is_native` walks the returned chain;
   both overflow silently wrong before, now a cycle is refused by name and a chain of
   any length works. (This is the note-on-note chain that was silently truncating.)

4. **`ksav/app/src/deferred.ts` — `MAX_DEPTH = 8` (deferred note expansion).**
   Removed. `resolveDeferred(text, problems?)` now refuses a cycle by path and names
   it in `problems` (Hebrew + English message, once per name), and expands nested
   deferred notes to any depth. A dangling marker still drops as before (no note to
   print).

5. **`ksav/engine/src/docformat.rs` — `expand(... depth >= 8)` (deferred note export).**
   Removed. The walk carries an explicit stack and refuses a cycle, adding a
   `DEFERRED_CYCLE` (`"deferred note cycle"`) warning with the note's name to the
   export's warnings; nested deferred notes expand to any depth. `resolve_deferred`
   now returns `(text, warnings)` and `render` seeds `Walk.warnings` with them.

6. **Note tiers past seven — three places.**
   - `ksav/app/src/note-commands.ts`: `tierCommand` no longer clamps at `TIERS.length`;
     tiers above 7 return the explicit-tier command (`הערה_בדרגה` / `tier`). Added
     `tieredNoteSnippet(tier, lang)` which writes `#cmd[|]` for 1..7 and
     `#cmd(n)[|]` above that.
   - `ksav/app/src/notes.ts`: `tieredNoteAt` uses `tieredNoteSnippet`, no
     `Math.min(..., TIERS.length)`.
   - `ksav/engine/src/edits.rs`: `tier_command` no longer clamps at 7 and
     `tiered_note_snippet` writes `#הערה_בדרגה(8)[|]` / `#tier(8)[|]` above the named
     family. `tiered-note` uses it.
   The Typst prelude already accepts any tier number (`הערה_בדרגה(דרגה, body)` and
   `_ch_tier_name(n)` fall back to `"הערה_" + str(n)`), so no prelude change was needed
   for tier 8+.

## Tests written (unrun)

- `ksav/engine/src/include.rs`: `a_chain_of_thirty_parts_is_all_included` (30 > old 8).
- `ksav/engine/tests/includes.rs`: `a_deep_diamond_expands_whole_and_says_nothing`
  (9-deep diamond, 512×10 lines, no problems), `a_chain_of_twenty_parts_expands_whole`,
  `a_cycle_named_once_is_reported_once_however_many_paths_reach_it` (cycle still
  refused, once).
- `ksav/app/test/parts.test.mjs`: chain of 30 is collected whole; diamond collected
  once per name.
- `ksav/engine/tests/channels.rs`: cycle now asserted as a refusal naming the cycle in
  both languages; `a_source_chain_deeper_than_the_old_cap_of_sixteen_still_works`
  (24-chain).
- `ksav/engine/tests/apparatus.rs`: `notes_nest_past_the_seven_named_tiers` (tier 8
  compiles and prints).
- `ksav/app/test/notecommands.test.mjs`: explicit-tier command and snippet past the
  named family.
- `ksav/engine/src/edits.rs`: tier 8 snippet in Hebrew and English from seven nested
  notes.
- `ksav/engine/src/docformat.rs`: `deferred_notes_export_twelve_deep`,
  `a_deferred_note_cycle_is_reported_by_name`.
- `ksav/app/test/deferred.test.mjs`: cycle reports one problem and keeps surrounding
  text; twelve-deep deferred expansion reaches the innermost word with no problems.

## Limits left in place, and why

- **Typst's own content-nesting limit.** `ksav/engine/tests/nesting.rs` already pins
  the measured boundary: 64 nested `#box[` blocks compile, 96 are refused, and the
  refusal is turned into a one-line bilingual diagnostic naming nesting rather than
  Typst's internal field. This is the renderer's parser safety limit; we cannot make
  Typst nest without limit. Its practical effect on Ksav nesting is the largest safe
  depth: true markup nesting (notes inside notes, boxes inside boxes) stops at Typst's
  ~64-level ceiling, so a chain of roughly 30+ nested notes (each note is a call plus a
  content block) approaches it; the engine reports the limit as a sentence, never
  silently. Named tiers and channel declarations are unlimited below that ceiling.
- **`ksav/engine/src/docx.rs` `MAX_XML_DEPTH = 1024`** (with `MAX_XML_NODES =
  2_000_000` and `ENTRY_CEILING`/`TOTAL_CEILING`): a Word-import parser stack/size
  guard, already a size guard with a diagnostic ("the document's XML nests deeper than
  … levels"), not a Ksav document nesting cap. Left at 1024.
- **`ksav/engine/src/shape.rs` `BRACKET_CEILING` / `STRAY_CLOSER_CEILING`** and the
  include `MAX_BYTES` / `Limits` lines: already size guards with diagnostics.
- **`ksav/engine/typst/ksav.typ` `_ct_pages*` `guard < 64` and `_sn_assign`
  `guard < 8`:** loop-progress guards (pages of a note, collision passes), not nesting
  depth caps. Left; they are deterministic progress guards.
- **Word import nested list levels** (`docx.rs` `DROPPED_NESTED_LIST_LEVELS`) and Org
  import equivalent: these are a flattening capability of the importer (#419), reported
  in `dropped`, not a depth limit on Ksav's own document model.
- **Heading levels** (`MAX_LEVEL = 9`, `LEVELS = 6`, etc.) are out of scope by the task
  instruction.

## UI needed (collected for one design pass; no buttons/screens added)

- The existing list-depth fold chooser in the UI exposes only depths 1–3
  (`ksav/app/src/actionsurface.ts` `LIST_DEPTHS`, `ksav/app/src/main.ts` depth
  chooser), even though documents and engine folding have no depth cap. A design pass
  should either derive the offered depths from the document's real list depth or say
  the chooser is a shortcut, not a ceiling.
- `resolveDeferred`'s new `problems` array and the engine's `Warning` list
  (`feature: "deferred note cycle"`) need a visible export report surface if the app
  still shows export warnings; currently the app does not read docformat warnings
  (comment at `Warning` says so). No screen was added here.
- Tiers beyond the seven named aliases (`#הערה_בדרגה(8)` / `#tier(8)`) work in the
  editor and prelude, but there is no named button or friendly tier label for them;
  the notes pane's channel label and Insert menu only list the seven named tiers. A
  design pass might show a generic "טיר N" or similar rather than adding seven more
  buttons.
