# Girsa #50 — separate textual-variant, witness and translation lanes (data + engine)

Branch: `merge-lanes`. Worktree: `~/.cache/ksav-crew/w-glanes`.
Two commits on top of `6ae6655a`:

- `34fcdd4c` Read the three lanes off the shelf: variants, witnesses, translations (data layer, `girsa-corpus`)
- `1c61c3d8` Draw a daf's three lanes apart, with the reader's language settings (engine layer, `girsa-app` + coverage numbers)

Nothing outside `girsa/crates/girsa-corpus`, `girsa/crates/girsa-app` and `girsa/docs/coverage.md` was touched. `sefer-crates` and the Source Packet code (`girsa-app::sending`, `girsa-app::scanning`, `girsa-desk::lib`) were not touched. No cargo build/check/clippy/test was run, per the task sheet. `rustfmt --edition 2021 --check` passes on every new/changed file (so they **parse**; nothing is known to compile or pass).

## Items

| Item | State | Where |
| --- | --- | --- |
| 1. Textual-variant lane, separate from content notes | DONE | `girsa-corpus/src/variant.rs`, `girsa-app/src/lanes.rs` (`Lanes.variants`), test `a_variant_is_not_a_note.rs`, `a_daf_has_three_separate_lanes.rs` |
| 2. Manuscript/printing as a selectable corpora class over units | DONE | `girsa-corpus/src/witness.rs`, `girsa-app::lanes::{witnesses_on, in_witness}`, test `witnesses_and_translations_are_classes_over_units.rs` |
| 3. Translations as a companion class, per-language selection + side-by-side + hide | DONE (data + settings engine; rendering is UI) | `girsa-corpus/src/translation.rs`, `girsa-app::lanes::{translations_on, beside, Languages, add_language, remove_language, hide_language, unhide_language, set_side_by_side}` |
| 4. Units bound to anchors with provenance; re-resolve; replaceable | DONE | `girsa-corpus/src/lane.rs` (`Provenance`, `Unit`), every query takes a `Standing` (no exact-id path), registries read from corpus root per call, reader choices in the personal layer |
| UI changes | SKIPPED (by rule) | described below for the one design pass |

## What was built

### Data layer (`girsa-corpus`, commit `34fcdd4c`)

- `lane.rs` — shared once: `Provenance { source, edition, license }` (edition is always the registry file's own `version`) and `Unit { at: SegmentId, text }`.
- `witness.rs` — `witnesses.json` at the corpus root: `Witness { id, he_title, en_title, kind: manuscript|printing, shelfmark, date, provenance, units }`. `Witnesses { read, open, version, witnesses, len, is_empty, get, classes_on(work) -> Vec<Class>, at(witness, &Standing) -> Answer }` with `Answer::{NoSuchWitness, Silent, Told}` and `Seen` rows carrying both the live `at` and the stored `anchor` plus provenance.
- `variant.rs` — `variants.json` at the corpus root: `Variant { id, at, from_char, to_char, was, reads, witnesses, provenance }`. Anchored through `girsa_corpus::span::Anchored`; `Variants::at(&Standing, text) -> At { landed: Vec<Landed>, stale: Vec<Variant> }`; `Variants::unheld(&Witnesses) -> Vec<Unheld>`. Empty `reads` is carried as an omission; missing `reads`, empty `was`, a span that does not hold `was`, no witness, no source, no version, duplicate id or bad anchor refuse the whole file.
- `translation.rs` — `translations.json` at the corpus root: file-level `languages: [{code, name}]`, `Translation { id, language, he_title, en_title, translator, provenance, units }`. `Translations::at(&Standing, language) -> Answer::{NoSuchLanguage, Silent, Told}` with `Said` rows carrying `at`, `anchor`, provenance. A translation in a language the file does not name is refused; duplicate language code, duplicate id, bad anchor, no words, two units at one place, no source, no version all refuse the file.
- All three kinds of unit are keyed by permanent segment ids and queried only through `Standing::named_by` plus `BTreeMap<SegmentId, _>` (whose `Ord` is work + ordinal), so a cut parent's unit still speaks for its pieces and an inserted sibling does not inherit it; `Anchored::place` decides span placement and reports stale where the words are gone or there twice.

### Engine layer (`girsa-app`, commit `1c61c3d8`)

`girsa_app::lanes`:

- `Loaded<T> { NoFile | Unread { why } | Read { version, held } }` — a missing or unreadable registry is never an empty lane.
- `Lanes { variants: VariantLane, notes: Vec<NoteRow> }` — two fields, never one list. `at(&Shelf, &Open, &SegmentId)` and `at_with(&Path, &Notes, &Standing, &str)`; `VariantLane::Read` carries `landed`, `stale`, `unheld`, and `checked_against: WitnessesSeen` (so when there is no witness registry the lane says the witness names were not checked).
- `witnesses_on(root, slug)` (the chooser's classes) and `in_witness(root, class, &Standing)` ("show me what this daf looks like in witness X").
- `translations_on(root, slug)`, `Languages` in `personal/languages.json` (`side_by_side: bool`, `chosen: Vec<String>` in reader order, `hidden: Vec<String>` as an overlay), `load` (moves a damaged file aside, `Code::Unreadable`), `save`, `shows`, `shown`, `is_hidden`; `add_language`, `remove_language`, `hide_language`, `unhide_language`, `set_side_by_side` all write the personal layer before memory moves and refuse with a coded string (`no-such` / `read-only` / `unreadable`); adding a hidden language unhides it; removing also drops its hidden entry. `beside(root, &Languages, &Standing)` gives one row per chosen language: `Told { said }`, `Silent`, `Hidden`, `BesideOff`, `Unknown` (language vanished on registry replacement).
- `docs/coverage.md` integration counts updated by hand to what the gate will recount: girsa-corpus 10 → 12, girsa-app 42 → 43 (three new `tests/*.rs` files).

## Unsure to compile (not checked)

Nothing was built or type-checked. The specific places I would look first when the build runs:

1. `girsa-app/src/lanes.rs: Loaded<T>` is a `#[serde(tag = "state")]` generic enum used with struct variants only; serde's derive should be fine, but it is the newest shape.
2. Test patterns using match ergonomics on references (`let VariantLane::Read { .. } = &lanes.variants else { ... }`, `let WitnessAnswer::Told { .. } = &answer else { ... }`, `matches!(row(&rows, "en"), LanguageRow::BesideOff { .. })`) — expected to compile on edition 2021, unverified.
3. `Standing::derived(&id, |id| id == &id, |_| Vec::new())` closure inference in the new corpus tests.
4. Clippy with `-D warnings` (the gate runs it): I avoided `unwrap`/`expect` in `src` and kept messages plain, but possible style lints in new code are unverified.
5. `girsa-app/tests/the_numbers_in_the_readme_are_measurements.rs` will recount `integration-girsa-corpus` (12) and `integration-girsa-app` (43); I counted `ls */tests/*.rs` by hand.
6. The app test `a_daf_has_three_separate_lanes.rs` assumes the fixture's Mishnah Berakhot first segment has ≥ 4 characters and more than one segment (used `chars().take(4)` for `was`, and the last segment as "silent" place).

## Decisions for the owner

- **Three registry files at the corpus root**, modelled on `mitzvot.json`: `witnesses.json`, `variants.json`, `translations.json`. All optional — `NoFile` when absent. No importer builds them yet (the corpus carries no witnesses, as `docs/PLAN-2026-12-17.md` says in *What I would drop*); the plan's "drop #50" paragraph was **not** edited — that is your call.
- **A variant cannot express a pure insertion.** A variant must replace at least one word (`was` non-empty) because a stored range without its words is the failure `girsa_corpus::span` exists to refuse; an empty `reads` is an omission and is allowed. If insertions matter, they need an anchor design of their own (between-characters anchor with neighbouring words).
- **Variant witnesses are ids into `witnesses.json`.** A variant with no witness is refused; a witness id the witness registry does not hold is *reported* (`Variants::unheld`, and `checked_against` in the engine) rather than refused at read time, because the two files are read separately and the registry is replaceable.
- **Language codes are lowercased and matched case-insensitively**; a translation in a language the file does not name is refused rather than given an invented display name.
- **`Languages` is one global reader setting**, not per-shelf like `mefarshim.json`. If the reader wants per-shelf language sets ("this shelf shows Aramaic"), it is a small extension of the same file; say so.
- **`side_by_side` is one boolean**, with `chosen` languages and a `hidden` overlay that keeps a hidden language's place on the chosen list. Adding a hidden language unhides it.
- **Variants are deliberately not `girsa_fix::Patch`** and there is no bridge to the correction layer; a test asserts no correction was minted from a variant and the base text is unchanged. If "a correction somebody else made" should be importable as a variant, that conversion belongs next to `girsa-fix`.
- **MCP surface not extended** — no new `girsa-mcp` tools. If programs should be able to ask these lanes, a follow-up adds tools there.
- **Replaceability** is structural: registries are owned by the corpus and re-read from `root` on each call; nothing of the reader's lives in them. I did not add a file-stamp cache like `mitzvot.rs` has (not needed for these call shapes; add if a pane calls `at()` per drawn line on a large registry).

## UI needed (for the one design pass; nothing here changes the window)

- **Daf view — two selectable lanes**: `שינויי נוסח` (variants) and `מקורות וביאורים` (notes), separately toggled. A variant row shows the candidate reading (`reads`), the witnesses, provenance (source · edition · licence where present), and whether it is placed at offsets or `moved` or reported stale (never placed). A note row opens the note. Lane state must be visible: no registry file, registry unread (with reason), checked against witness registry or not.
- **Witness chooser**: witness classes beside the commentary classes for the base sefer (name, manuscript/printing badge, shelfmark, unit count); opening witness X gives a column of its text following the base `Standing`, with "silent here" where it has no unit and the option to jump to a witness named on a variant.
- **Translation settings panel**: a side-by-side toggle (`תרגומים צד בצד`), a list of the register's languages to add/remove beside the text, and a "hide these languages" list; per place the beside rows say told / silent / hidden / side-by-side off / language no longer in the register.
- No Hebrew sentences are needed for new refusal codes: only existing `Code::NoSuch`, `Code::Unreadable`, `Code::ReadOnly` are used, so `app/src/trouble.ts` needs no change.

## Not done

- No cargo build/check/clippy/test (rule); no commit of `.comtai/` or other tool files; nothing pushed.
- No Tauri commands / TypeScript / MCP tools / importer for the three registries.
