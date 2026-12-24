# kproof report — proofreading the fourteen merged branches (no build)

Worktree: `~/.cache/ksav-crew/w-kproof`, branch `work/kproof`.
Range read: `git diff f601ea73..HEAD` (85 files, +3541/−577).

Nothing was compiled. No cargo, npm, tsc, or node test was run. The only checks
run were `node --check` on the changed `.mjs` files and
`node --experimental-strip-types --check` on the changed `.ts` files (both
parse-only); everything below was found by reading the diff against the code it
calls.

## Fixed (3 commits)

### Rust — things the compiler or a test would reject

1. **`ksav/engine/src/include.rs:673` and `ksav/engine/tests/includes.rs:637`**
   — the two new deep-chain tests (`a_chain_of_thirty_parts_is_all_included`,
   `a_chain_of_twenty_parts_expands_whole`) built the *last* part as
   `… #כלול("pN")`, a name that is not in the map. `include::expand` reports a
   missing part in `out.problems` (include.rs:394), so the tests' own
   `assert!(out.problems.is_empty())` could never hold. The chain now ends at a
   part that includes nothing; the depth claim (30/20 > the old cap of 8) is
   unchanged.

2. **`ksav/engine/src/edits.rs:3866`** — `a_heading_list_costs_one_visit_per_heading`
   counted the visit plus one `while let` check per heading plus one per pop:
   `3 * N - 3` for the 2,000-heading fixture (5,997), not `2 * N`. The bound is
   now `3 * N`, and the comment says what the counter counts.

3. **`ksav/engine/src/linked.rs:1057`, `notepages.rs:175`, `edits.rs:1932`** —
   the three new `thread_local!` blocks used the macro unqualified;
   `thread_local!` is not in the standard prelude, so this is a hard name
   error. Qualified as `std::thread_local!`.

4. **`ksav/engine/src/linked.rs:1076,1099`, `notepages.rs:191`** — the three new
   bisections spelled the midpoint `lo + (hi - lo) / 2`. Under the pinned
   toolchain (1.97.1) `clippy::manual_midpoint` is a default-warn lint, and
   CI runs clippy with `-D warnings`. Replaced with `usize::midpoint(lo, hi)`
   (stable since 1.85); behaviour and the step counters are unchanged.

### TypeScript — one syntax defect, one type-narrowing risk, one false fixture

5. **`ksav/app/src/narrowing.ts:163`** — a merge artifact: the `notesSpan` doc
   comment was left open and `listKey`'s `/**` ran into the same comment, so
   `listKey`'s documentation was swallowed and the comment block carried two
   openings. Closed the first comment before `listKey`'s.

6. **`ksav/app/src/narrowing.ts:359`** — `listAfter`'s `moved` compared
   `def.from` under a `!!def && …` guard, which does not narrow a
   `false | {...} | undefined` value for `tsc`. Replaced with optional chaining
   (`def?.from === p.def?.from && def?.to === p.def?.to`), same meaning.

7. **`ksav/app/test/notewriting.test.mjs:267`** — the new deferred-note check
   asserted `piece.markerTo === markerEnd` (one past the whole
   `#הערה_בשם("d1")` call) but its fixture handed `noterows.deferred()` only
   `"#הערה_בשם"`, whose `to` is one past the command name. The fixture now
   passes the whole call, which is what the engine's `NoteRow.to` reports
   (`noteindex.rs`, the node's end offset).

### Typst

8. **`ksav/engine/typst/ksav.typ:4752-4753`** — the channel-cycle `panic`
   joined its Hebrew and English halves with a trailing `\` inside one string
   literal. That is a Rust/JS habit; Typst string escapes do not include line
   continuation. Split into two literals joined with `+`.

## Read and found sound (no change)

- **Signatures against call sites.** `docnodes::byte_to_utf16` (floored) is used
  with the right `&str` at build.rs:177/178/293; `diagnostics::floor_boundary`
  made `pub(crate)` and its two new callers (jump.rs, layout.rs, notepages.rs)
  pass `&str`+`usize`; `model::vocab::spelled` is reached from
  `docformat::canonical_name` and returns `Spelled { hebrew }`; `include::expand`
  lost the `depth` parameter at every call site (wire.rs, jump.rs ×3, tests);
  `Heading::head` returning `heading::Head` is matched in both writers
  (latex.rs:765, context.rs:651) and nowhere else; `Heading` still has `name_to`
  / `args` / `body_from` for the new `set_level`; `Role::Cell { merge, … }` and
  `Node::name` are what edits.rs reads; `TableCell.name` is filled in the one
  constructor and in `blank_cell`.
- **Imports.** No unused import introduced (`noUnusedLocals` on): `notes.ts`
  dropped `TIERS`/`tierCommand` and imports `tieredNoteSnippet`; `ribbon.ts`
  uses `bothSpellings`; `save.ts` uses `crash`; `parts.ts` no longer mentions
  `MAX_DEPTH`; `link.rs`/`notepages.rs`/`edits.rs` test imports are all used.
  `@codemirror/commands` in `node_modules` does export `isolateHistory`.
- **Exhaustive matches.** `Feature::TableSpan` is handled in `support()`
  (Context refused, Typst falls to `(Typst, _) => Native`, LaTeX to the last
  `(Latex | Context, _) => Native`), in `Display`, and in `capability::Walk`;
  `On::Region` in `On::name` and the Region branch; there is no other
  exhaustive `match` over either enum.
- **Borrows.** `docformat::expand`'s `stack: &mut Vec<String>` and
  `warnings: &mut Vec<Warning>` are passed through the recursion without
  overlapping borrows; `resolve_deferred` returns `(String, Vec<Warning>)` and
  both callers (`render`, one test) destructure it.
- **Duplicate items after the merges.** No duplicate `fn` in any changed Rust
  file (the only repeated names are `run_tex`, already `#[cfg]`-split, and
  `of`/`edit` in different impl scopes); no duplicate top-level declaration in
  any changed TS file; no conflict markers left.
- **Tests still true after the other branches.**
  - `tests/context.rs` and `tests/latex.rs` were updated for
    `\ksavdeepheading{7}` instead of the flattened sixth head; `heading.rs`'s
    `with_level` grows the tuple to `SETTABLE.max(level)` and `entry` falls back
    to the last ramp entry, so a level-30 look cannot index out of bounds.
  - `docmodel.rs`'s narrowing anchor test now expects `n.from` (the marker),
    which is what `narrowing_request` already returns.
  - The `set_level` cases in `docmodel.rs` (named→named, named→generic through
    level 7, generic with `בתוכן` preserved) were traced against the new edit
    spans and produce the asserted strings; `level_arg_span` returns the digit
    span, and the insertion offsets sort correctly for the two cases with no
    argument list.
  - `related` helper assertions: the notepages bisection test (6 lookups × ≤14
    steps = 84 ≤ 156), the linked bisection test (≈5,400 ≤ 7,200), and the
    heading-list step test (5,997 ≤ 6,000 after the fix) were computed by hand
    from the fixtures.
- **App tests' imports of new helpers** all exist: `bracketAnalysis` (edits.ts),
  `stubEdits`/`settledEdits` (test/fakeedits.mjs), `wholeListCount`,
  `notePieceNear`, `tieredNoteSnippet`, `markOpened`, `clearFor`,
  `wireUnloadGuard`, `TOGGLE_NAMES`/`ITALIC_BY_CLASS` source regexes in
  ribbonanswer.test.mjs all match the new source.

## Not verified (no build allowed)

- Everything typed: the TS type checks, the Rust type/borrow checks and the
  `cargo fmt` format of the new code have been read, not compiled.
- The ConTeXt string assertions in the new `context_rule_honours_its_colour_and_
  alignment` (exact `\ksavcall{קו_מפריד}[צבע={B91C1C},יישור={center}]` and the
  look line) and the `\ksavrefused{` count were not run; they depend on the
  existing paint/emit formatting, which was not changed by these merges.
- `ksav.typ`'s `#מקביל` and `_ch_chain` were read for arity and scope (every
  variable bound before use, `named` dictionary key lookups, `bodies.at(0)`
  on a content value), not compiled by Typst.

## UI needed

None. No button, menu, panel or screen was added or changed by these fixes.
(For the design pass, the branches themselves add no new controls either: the
heading number box already existed and only lost its `max`.)

## Shortcuts taken that would be costly to reverse

None.
