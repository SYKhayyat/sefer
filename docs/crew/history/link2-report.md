# Linked commentary in the engine (#64, #68 + deferred-marker follow-up)

Worktree `~/.cache/ksav-crew/w-link`, branch `work/ds8-linked`.
Two commits on top of `a55d1e32`; working tree clean.

## Commits

- `24fe9adc` — **fix(core): the engine answers linked commentary, its note flow and
  mirrored headings (#64, #68)** — `engine/src/linked.rs` (module + `linked` service +
  tests), `words.rs` helpers, `lib.rs` / `services.rs` registry row, generated tables,
  client contract, Emacs door and README rows.
- `bca1ae62` — **refactor(linked): delete linked.ts and its test, and the boundary
  ceiling returns to 84** — `app/src/linked.ts` and `app/test/linked.test.mjs` deleted,
  `app/test/boundary.test.mjs` `READERS` 85 → 84 and the 84→85 paragraph removed.

## What changed

### The Rust module (`engine/src/linked.rs`)

`app/src/linked.ts` is ported function for function, over byte offsets internally
(converted to/from UTF-16 only at the service edge):

- `base_order(text)` — the base text's reference order from `#עוגן`/`#chunk_anchor`
  anchors and headings, in source position; duplicate keys rank at their first
  occurrence; each reference records level, enclosing note (`in_note`, found among
  note bodies from the app's own note rules) and active heading `path`.
- `explicit_order(titles)` — the same table stated outright (`from`/`to` = -1, kind
  `explicit`).
- `sort_commentary(commentary, &BaseOrder, &SortOptions)` — unit parsing, key
  precedence (`linkers` set title → anchor → own heading, never a transferred
  heading), scoped, stable, unresolved units as barriers, whitespace kept in its slot
  so a no-op sort returns the bytes unchanged.
- `note_plan(&BaseOrder, commentary, &NotePlanOptions)` — `reserve` (foot channel
  hanging off the base's foot sequence) and `append` (end channel); base notes keep
  their own numbering in both; commentary notes carry `unit`, `series`, `number`,
  `under`, `placement`, and the `#ערוץ(…)` declaration line in the document's
  language.
- `transfer_headings(commentary, base, &TransferOptions)` — base heading path copied
  at each sort boundary, filtered by `levels` and base `scope`, shifted by `shift`
  (clamped 1..9), unchanged levels copied verbatim, shifted ones rebuilt through the
  heading-call spelling (`#כותרתN`/`#hN` for 1–6, generic beyond), a writer's own
  identical heading left alone, `// ksav:from-source` marker above every copy, and a
  regenerate that strips the previous draft first.

Reused, not rewritten: `crate::docnodes` (the engine's call tree — `nodes`,
`split_args`, `Role`, `lang_of`, `byte_to_utf16`, `utf16_to_byte`) and
`crate::noteindex::Rules::app()` (the app's note rules: which commands open a note
body, which are deferred bodies/markers, the channel argument names and the
command→series table) so no command list is copied into Rust. `words.rs` grew a
`pub(crate)` byte-range half — `markup_of` and `plain_text_in` — and `words()` now
calls it, so heading titles take their plain words from the engine's one answer
without rescanning the document per heading.

### Follow-up: deferred footnotes rank at their marker

A base event (anchor or heading) inside a `#גוף_הערה("א")[…]` / `#note_body` body
is now ranked where its `#הערה_בשם("א")` / `#note_named` marker stands (first marker
of that name, matching `noteindex.rs`'s pairing; bracket-form markers and
`שם:`/`name:` arguments handled). Consequences:

- `rank` order follows the marker (definitions written in another order do not
  reorder the commentary);
- the heading `path` recorded on that reference — and therefore the headings
  `transfer_headings` copies — is the path active at the marker's place in the sefer;
- `transfer_headings`' scope test and a sort's reference lookup use that position
  (`rankFrom`), while `from`/`to` remain the anchor's own source range, and `inNote`
  is still the footnote body it stands inside.

### The service (`linked`, `POST /linked`, cost `Work`, reach `All`)

One service with an `op`:

| op | request | answer |
| --- | --- | --- |
| `base-order` | `{base}` | `{references, notes, headings}` |
| `explicit-order` | `{titles}` | same shape |
| `sort` | `{commentary, base, options?}` | `{text, moved, units, unlinked, order}` |
| `note-plan` | `{base, commentary, options?}` | `{interweave, channel, base, commentary, declarations}` |
| `transfer-headings` | `{commentary, base, options?}` | `{text, inserted, skipped}` |

`base` is the base text or a list of titles (explicit order). `options` takes
`scope: {from, to}` (commentary offsets for `sort`, base offsets for
`transfer-headings`), `level`, `linkers`, `levels`, `shift`, `interweave`, `channel`,
`lang`. All request and answer offsets are UTF-16, as every document service uses.
Unknown ops and unreadable requests are `Reply::fail` sentences.

Wiring: `engine/src/lib.rs` (`pub mod linked`), `engine/src/services.rs` row,
`engine/facts.gen.json` row, and `node tools/emit-services.mjs` /
`emit-emacs.mjs` regenerated (`app/src/services.gen.ts`,
`app/public/sw-services.gen.js`, `editors/emacs/ksav-services.el`). Client contract:
`app/src/api.ts` (`LinkedHeading`, `LinkedReference`, `LinkedNote`, `LinkedOrder`,
`LinkedUnit`, `LinkedPlannedNote`, `LinkedPlacedHeading`, `LinkedRequest`,
`LinkedAnswer`, `Backend.linked`), `app/src/transports.ts` (`ServiceClient.linked`),
`app/test/services.test.mjs` row. Docs/Emacs doors: root `README.md` service table
row, `editors/emacs/README.md` door row, `ksav-engine.el`'s `ksav-linked`.

`app/test/boundary.test.mjs` is back to `const READERS = 84;`.

## Tests written (unrun)

`engine/src/linked.rs` `#[cfg(test)] mod tests`: every assertion of the deleted
`app/test/linked.test.mjs` (reference order, anchor in note, explicit order, sort /
idempotence / stability, set title vs heading, anchor beats heading, automatic
headings, barrier, scope, reserve/append note plans and declarations, heading
transfer with levels/shift/scope/regenerate, transferred heading never a key,
paragraph units with set linkers), plus:

- deferred-footnote marker rank: reversed marker/definition order, heading path at
  the marker, `inNote`, `rankFrom`, and transfer + scoped transfer over a deferred
  reference;
- service tests: each op's answer shape, UTF-16 offset conversion (a Hebrew
  anchor's `from`), scope measured in the commentary for `sort` and in the base for
  `transfer-headings`, English channel declaration, and refusal sentences for
  malformed/unknown requests.

## What is unbuilt / not verified (important)

- Per the rules, **no `cargo build/check/clippy/test`, `npm test` or `tsc` was run.**
  What did run: `rustfmt` (parsed and formatted clean) on `engine/src/linked.rs` and
  `engine/src/words.rs`; `node --check` on the changed `.mjs` files;
  `node tools/emit-services.mjs --check` and `emit-emacs.mjs --check` (up to date);
  `tools/facts.mjs::disagreements()` (0 — the `svc(` count matches the JSON);
  `facts.gen.json` parses; the prohibitions regex checks that touch `.rs` were
  hand-run against `linked.rs` (registry-size, content-block brace, control chars:
  clean). The Emacs fences and the unit suite were not run (`node_modules` absent
  in this worktree, so esbuild-dependent fences cannot run here).
- **This branch does not compile standalone, by construction.**
  `engine/src/linked.rs` imports `crate::docnodes` (the call tree introduced on
  `work/ds5-view`, already merged into `work/ds8-batch`), and that file — plus the
  `pub(crate)` visibility on `scan.rs`'s `Facts` fields it needs, and the `format`
  service alongside which this was patterned — is **not in this branch's base**
  (`b3228974`). I deliberately did not copy `docnodes.rs` into this branch or merge
  the batch, to keep the change to this issue and the ratchet at the requested 84.
  When `work/ds8-linked` is merged into `work/ds8-batch`, `linked.rs` should compile
  against the batch's `docnodes.rs`; if the merge order is reversed, `docnodes.rs`
  must be present first. Unverified spots most worth a compiler's eye:
  - `linked.rs` borrows `Node.role` by reference everywhere (match ergonomics) and
    builds `serde_json::Value`s with `json!` from borrowed fields;
  - `linked_request`'s `let empty = Value::Object(...); let options =
    v.get("options").unwrap_or(&empty);` and the `Result<_, Reply>` helpers;
  - `words.rs::plain_text_in` extraction (signature change only, `words()` behaviour
    unchanged);
  - the `rankFrom` addition to `BaseReference` (wire + `api.ts` type).
- `engine/facts.gen.json`'s new `linked` row was written by hand to match
  `services.rs`; the batch must re-bless it with `KSAV_BLESS=1 cargo test --test facts`
  (or it will agree already, since the row text matches the serialisation order —
  but it has not been compiled to check).
- `facts.gen.json` and the generated files on this branch do not carry the batch's
  `direction`/`outline`/…/`format` rows; merging into `work/ds8-batch` will textually
  conflict in `facts.gen.json`, `services.gen.ts`, `sw-services.gen.js`,
  `ksav-services.el`, `api.ts`/`transports.ts`/`services.test.mjs` neighbourhoods —
  expected, resolve by keeping both sides' services and regenerating both emitters.
- The engine's `engineTests` doc fact is a floor (`>= 1_300`), so the added tests
  cannot break it.

## UI needed (for the one design pass; carried from the first report)

No UI was changed. The engine half is now the `linked` service; the interface still
needs one action/panel over it:

1. **Linked commentary panel** (opened on the commentary document): choose the base
   text; list the units read from the commentary with an editable **ordering title**
   (`options.linkers`, including titles not displayed) per unit, falling back to the
   unit's anchor/heading; a preview of the sorted text and the moved/unlinked report
   from `sort`; a scope control and unit-level selector; the footnote-interweave
   toggle (`reserve` vs `append`) with channel-name field showing the `#ערוץ(…)`
   declaration each mode writes and that base note numbers do not change; apply as
   one undoable edit.
2. **Transfer-headings controls** on the sorted commentary: base text (shared),
   levels multi-select, base scope, level shift, preview of the inserted headings
   from `transfer-headings`; a Regenerate action (strips and rewrites the
   `// ksav:from-source` draft); wording that the copy is a draft, not a live link,
   and that a later sort will not read a copied heading as a title.
3. Labels/status strings in `i18n-he.ts` / `i18n-en.ts`, plus a browser/UAT journey
   for sort → preview → apply, an unlinked barrier, reserve/append, and
   transfer/regenerate. The Emacs door (`ksav-linked`) is a plain callable; any
   key/command over it belongs to this same design pass.
