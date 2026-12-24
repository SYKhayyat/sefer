# Proofread report — work/gproof

Scope read: `git diff c708d3a8..HEAD` (the Girsa `work/*` merges and the batch merged into `work/gmerge`), plus cross-checking all call sites changed by those diffs across `girsa/`, `ksav/`, and `sefer-crates/`.

## Fixed

1. **`girsa/app/src/pane.ts` — duplicate block declaration in `fixSelection`**
   - `const at = this.byId.get(chosen.from)` and, in the same function block, the new
     `let at = 0` added for the `<br>`-aware selection walk. TypeScript rejects this
     with TS2451 (`Cannot redeclare block-scoped variable 'at'`).
   - Renamed the loop cursor to `offset` (and its uses) in the new run walk. The
     returned `at` field still uses `chosen.from`.
   - Commit: `c8e9868a`

2. **`girsa/app/src/api.ts` — browser API stubs missing newly declared fields**
   - The browser `find` stub lacked `picked`, `semantic`, `fell_back` (required by
     `Found`); the runtime object is cast `as T` so tsc did not complain, but the
     declared shape was incomplete and the browser preview would draw `undefined`.
   - The browser `lane_state` stub lacked `enabled`, `available`,
     `vectors_persisted`, `needs_full_reindex` (required by `LaneState`), same
     reasoning.
   - Added the fields to both stubs in the one place the comment says every
     interface field is declared.
   - Commit: `2061d3ae`

## Checked with no issue found

- All changed Rust files parse cleanly under `rustfmt --edition 2021 --check`.
- Checked changed Rust signatures against all call sites in the tree:
  - `reading::gap` / `gap_over` (all call sites pass the new `Language`),
  - `notes::clip_here` (`&Shown` at shell and tests),
  - `quoted::in_the_words` (`&Shown` at shell, MCP and tests),
  - `sending::cite_of_ref_in` / `printed_address_in` / `Addresser::of_address`,
  - `girsa_post::Errand::Open` (new fields present in every construction/pattern),
  - `Marshalling` of the new MCP `lane_status` / `search` groups and `Status`
    fields, `girsa_lane::Coverage::said_named`, and the `girsa_search` citation
    API (`bare_daf`, `passage`, `citations`).
- Checked new struct literals/derives for changed fields (`CommentatorRow`,
  `CommentatorsRow`, `LaneRow`, `LaneAnswer`, `KeptProfile`, `Mark`,
  `Opening`, `Landing`), and the test-only structs added in the merged tests.
- Checked `girsa-post` `Mode` / `Param` / `deep_link` match arms are exhaustive.
- Checked the new `girsa-corpus/src/markup.rs` module is declared in `lib.rs`
  and both former copies call it.
- Checked all changed JS test files with `node --check`; no syntax errors.

## Not run

- No `cargo`, `npm`, `tsc`, or build was run, per the task rules. The Rust and
  TypeScript checks above are static reading plus `rustfmt`/`node --check` only;
  the batch still needs a real `cargo check`/`tsc` pass.

## UI needed (for the design pass)

- None introduced by these proofreading fixes. The merged batch's existing
  semantic/regular/hybrid search UI and lane status are unchanged by this pass;
  no new buttons or screens were added.
