# Shemos replacement on print/export (#44, owner's per-rule decision)

Commit: `a4adfc26` on `work/ds6-shem` (one commit).

## Per item

| Item | Status | Notes |
| --- | --- | --- |
| Five built-in rules switched on one by one, each with a changeable replacement | DONE | `print::Shemos` is now an object: `havayah`, `adnus`, `elokim`, `shakai`, `tzevakos` each `{on, replacement}`, plus `replace`. Defaults: `havayah` ה׳, `adnus` אד׳, `elokim` ק (replacing the sacred ה in the name), `shakai` ש׳, `tzevakos` צב׳. All off by default (`is_off()`); `clean` fast-paths when all off. |
| Ambiguous words never touched by a built-in rule | DONE (with decisions below) | Built-ins never match `אל`, `אלה`, `אלי`, `אהיה`, `יה`, `אדון`, `אדנות`, `אליהו`, `הללויה`, `כשדים`, `שדים`; `צבאות` is matched only in a divine-name phrase. Pointed secular `אֲדֹנִי` ("my lord") and `שֵׁדִי` ("my demon") are left alone by the hiriq/tsere on the nun, shin and dalet; unpointed they have the same letters and the switched-on rule applies (decision 4). |
| Writer's own replace table ("this becomes that") | DONE | `shemos.replace: [{from, to}]`. Literal substring pairs, applied after the rules, one left-to-right pass, first matching pair wins, output not rescanned, empty `from` refused/skipped, empty `to` deletes. Documents a non-idempotent table as single-pass. |
| Print/export output only, never the saved document | DONE | `print::clean` only borrows `&str` and returns a new string; applied to the expanded source copy in `read_document` before any output route; the editor source/preview stays pointed and named. |
| Works with and without nikud/taamim | DONE | Matching is on the consonant skeleton; marks are kept on the letters they belong to (`אֱלֹהִים` → `אֱלֹקִים`, unpointed `אלהים` → `אלקים`); stripping and replacement compose in one export. |
| Works with attached prefixes (ו, ל, ב, מ, ש, כ, ה) | DONE | Longest-stem-first prefix split keeps leading prefix letters and their marks; tested for every rule and every prefix letter, including `שדי` (whose own first letter is a prefix letter) and prefixed `צבאות` in a phrase. |
| Off by default | DONE | `DocConfig::default().shemos` is all-off with the default replacement strings; request absent/empty/null is all off. |
| Tests written alongside | DONE (WRITTEN, UNRUN) | Unit tests in `ksav/engine/src/print.rs`; route/request tests in `ksav/engine/tests/print_export.rs`; app data-layer test added in `ksav/app/test/exports.test.mjs`. Per task rules no cargo build/check/clippy/test and no npm test/tsc were run. `rustfmt --edition 2021` parsed and formatted all changed Rust files. |
| Engine and data layer only; UI described, not changed | DONE | No UI change: `appheader.ts` untouched. App data layer updated: `api.ts` (`ShemosRules`, `ShemosRule`, `PrintReplacement`; `DocConfig.shemos` accepts legacy style or rules) and `exports.ts` (`CleanOptions.shemosRules`, sent in preference to legacy `shemos`). `facts.gen.json` updated by hand for the new default object. |
| Decide/report `אלהים אחרים` | DONE (reported, not guessed) | The Elokim rule is form-based; with Elokim on, `אלהים אחרים` prints `אלקים אחרים` (pointed too). No semantic/context exception was invented; test `elokim_other_gods_is_a_judgement_call_reported_not_guessed` records this. Owner decision 3. |

## What is unsure to compile

- No Rust or TypeScript compiler was run, per the task rules. `rustfmt` succeeded on `print.rs`, `config.rs`, `wire.rs`, `build.rs`, `tests/print_export.rs`, so syntax parses.
- `facts.gen.json` was edited by hand to the exact pretty-JSON form serde should produce for the new `Shemos` default (field order `havayah, adnus, elokim, shakai, tzevakos, replace`; nested `on`, `replacement`). `cargo test --test facts` is the check; if formatting differs, re-bless with `KSAV_BLESS=1 cargo test --test facts` then `cd ../app && npm run fixtures` (engine.gen.ts omits `shemos` via `NOT_A_SETTING`, so it should stay unchanged).
- `read_shemos_object` relies on disjoint-field mutable borrows of `cfg.spec_refusals` and the individual `cfg.shemos.*` fields; this is standard borrowck-accepted code but was not compiler-checked.
- Integration tests use `NameRule`/`Replacement`/`Shemos` `PartialEq`/`Debug` and `serde_json::json!` with a `Value` in one spot; all believed fine, unrun.
- The `Shemos` legacy shorthand keeps `he`/`yod` meaning the old two-rule behavior so the existing appheader select continues to work without UI changes; `api.ts` and `exports.ts` were not typechecked.

## Decisions for the owner

1. **Defaults for the three rules not given one.** Owner specified Havayah `ה׳` and Elokim `ק`; I used `אד׳` for Adnus, `ש׳` for Shakai, `צב׳` for Tzevakos. All are replaceable per rule; confirm or change.
2. **Tzevakos scope.** Standalone `צבאות` is ordinary Hebrew ("armies") and is ambiguous, so the built-in Tzevakos rule only matches `צבאות` when the previous word (separated by whitespace only) is a divine name (`יהוה`, `אדני`, `שדי`, or an Elokim form): `יהוה צבאות` → `יהוה צב׳`; `צבאות`, `צבאות פרעה`, `צבאות האויב` stay. If the owner wants standalone `צבאות` changed too, that is a rule change (or the writer's replace table can do it).
3. **`אלהים אחרים`.** The form-based Elokim rule changes it to `אלקים אחרים`; whether "other gods" should be exempt is a judgement call reported, not decided here.
4. **Unpointed secular `אדני` / `שדי`.** With nikud, `אֲדֹנִי` and `שֵׁדִי` are left alone; without nikud the same letters as the names are replaced when the rule is on. This follows "work with and without nikud" but means unpointed "my lord"/"my demon" is changed if Adnus/Shakai is on.
5. **Elokim forms and replacement semantics.** The form list is the previous list plus `אלהימו`, `אלוהימו`; the Elokim replacement string is inserted in place of the single sacred `ה` (default `ק`), keeping all other letters and marks. Confirm the added forms and whether a multi-character replacement should behave that way.
6. **Replace table shape and order.** The table lives at `shemos.replace` as `[{from, to}]`, runs after built-in rules, is literal substring replacement (not word-only), first matching pair wins in table order, one left-to-right pass, output never rescanned; empty `from` refused, empty `to` deletes. Confirm location/order/semantics.
7. **Legacy shorthand kept.** `shemos: "" | "he" | "yod"` still maps to all-off / havayah+elokim (`ה׳`) / havayah+elokim (`י״י`) so an older client and today's menu select keep working. Decide whether to drop it after the UI design pass.
8. **Wire refusal keys.** Bad shape uses `spec_refusals` with keys `shemos` (unknown style or unknown rule name), `shemos.<rule>` (bad rule type/extra key), `shemos.<rule>.on`, `shemos.<rule>.replacement`, `shemos.replace`. A rule object with no `on` is switched on; whitespace-only `replacement` is refused and the default kept. Confirm the object-without-`on` convenience if you want explicit `on`.
9. **Prefix `ה` on Havayah** is preserved as written, so `הַיהוה` prints `הַה׳` (a double He). That is literal prefix preservation; confirm or make `הַיהוה` special if the printed convention should be `הַה׳` vs something else.
10. **Excluded names** — `אהיה`, `אל`, `אדנות` are not built-in rules (ambiguous/common); they are only reachable through the writer's replace table. Confirm no built-in is wanted for them.

## UI controls needed (collected for one design pass)

- Replace the single "Sacred names" `<select>` in `appheader.ts` (`cleanRow`) with five rule rows, each a checkbox plus a text field showing/editing its replacement:
  - Havayah (default `ה׳`)
  - Adnus (default `אד׳`)
  - Elokim (default `ק`, with a note that it replaces the sacred `ה` in the Elokim forms, not the whole word)
  - Shakai (default `ש׳`)
  - Tzevakos (default `צב׳`, with a note that it applies to `צבאות` after a divine name; standalone `צבאות` is untouched)
- Add a compact "Replace on print" table editor: rows of `from` → `to` inputs, add/remove row. Empty `from` rows are refused/ignored; empty `to` deletes.
- All of it stays per-export state beside nikud/taamim and the page range (never persisted), off by default; include a clear reset/off action. Show a hint for `אלהים אחרים` / `צבאות` scope if the design pass wants the nested notes.
- Data layer is ready: set `exports.setCleanOptions({ shemosRules: {...} })` with `ShemosRules` from `api.ts`; leave the legacy `shemos` empty (rules win when `shemosRules` is present). Existing select currently sets the legacy `shemos` field and still works only as the two-rule `he`/`yod` shorthand until rewritten.
- i18n: add Hebrew/English labels for the five rule names, their replacement inputs, the table add/remove controls, and the scope notes; existing `shemosLabel`/`shemosOff` can be retired or repurposed.
