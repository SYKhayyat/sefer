
# #44 Print/export: nikud/taamim stripping + shemos kedoshim replacement options
Otzaria (open here, v0.9.96) offers this on its printing screen: the commentary print builder cleans HTML only, and nikud/taamim removal plus shemos-kodash replacement happen at PDF creation per the user's choices in the print dialog (see lib/printing/commentary_print_builder.dart header + printing/view/printing_screen.dart).

Ksav has nothing equivalent. Verified: no nikud/taamim/shemos handling anywhere in ksav/app/src/*.ts or ksav/engine/src/*.rs outside bidi classing and a refresh nikud flag.

Why it must be added: a sefer is a printed object and this is halacha of printing sefarim, not a theme. Writers retyping a daf with nikud to print clean, or hand-replacing shemos before every export, will do it wrong by hand. Ksav already owns per-document page setup (exports.ts wordEnvelope reads docConfig); these three toggles belong beside it on every route that makes pages (PDF/print, and arguably the Word handoff).

Suggested shape: three per-export (not persisted) options — strip nikud, strip taamim, replace shemos — applied at export time so the source never loses information. At minimum on PDF/print; state explicitly what the Word/HTML routes do.

--- comment:
Verification 2026-09-09: VALID (FP suspicion 10%). Feature request nikud/taamim strip + shemos replacement; valid proposal. Never closing; suspicion only.
--- comment:
<!-- triage-ddrr -->
**Triage — Difficulty 2/5, Risk 4/5**
- Why: Three per-export toggles; wrong shemos handling violates print halacha silently
- Risk: Silent halachic violation
- Full table: `triage.csv` in repo root (D=difficulty, R=risk, 1-5 each).

# #69 Proposal: templated headings and lists — per-level prefix and auto number (e.g. 'דף ב')
> **Clarification (owner): number and template are orthogonal — they can travel together or separately.** The template is literal text (`קידומת`/`סיומת`, e.g. `"דף "`), the number is an independent per-level auto-counter (`מספור` + `התחלה` + `כיוון` + `צעדים` via `_hb_num`). Set either alone or both together, per level: `קידומת` with no `מספור` → every `כותרת2` gets `דף `; `מספור` with no `קידומת` → every `כותרת2` auto-numbers ב, ג, ד; both → `דף ב. …`. Same split for lists.

## Claim

Heading and list numbering today is the hierarchical counter (`ksav.typ:7000` `_hd_defaults` `מספור` + `_hd_show` `counter(heading).display(scheme)` at `:7109`). It numbers the outline 1, 1.1, 1.1.1 and can be Hebrew-lettered (`א.`). What a Hebrew writer often wants instead is a **templated prefix per level that carries its own auto-number** — e.g. every `כותרת2` should automatically read `דף ב.` , `דף ג.` , counting up (or down), without typing the `דף` or the letter each time and renumbering by hand on insert.

Same for lists: per-depth list templates (beyond current `מספור`/`סמן` in `ksav.typ:7210` `_ls_defaults`).

Requested as: "how about if we added template to headings and lists etc, so that you could easily make each heading have דף in front of it, and also you could easily make it be a number, going up or down, and you could do this by heading level."

This is a proposal, not a bug.

## Evidence — what already exists

- Headings: `ksav/engine/typst/ksav.typ:7013` `_hd_defaults` (size/weight/colour per level), `:7025` `מספור: none`, `_hd_show:7095` renders `counter(heading).display(scheme)` + `_cfg_pick` per level, 9 levels (`_hd_levels:7046`) with per-level config doors `#הגדרות_כותרת1..9` (`:7077`).
- Lists: `ksav.typ:7210` `_ls_defaults` (`סמן`, `מספור: auto`, `התחלה: auto`) and `tables` — list templates would be the same shape at a different level.
- Named counters: `ksav.typ:1712` `#מונה` / `#הגדרות_מונה` — already a query-based rank (`_ksav_rank`) that renumbers on insert and restarts via `_nr_origin` / `#התחל_מספור` / `אפס_לפי`. Direct precedent for "count up/down from N".
- Hebrew numerals: `ksav.typ:380` `_hb_num` / `_hb_marks` / `geresh`/`gershayim` — already renders `17→יז` etc., used by heading and note numbering. Needed so `דף טו` is correct, not `יה`.
- No test asserts a per-level heading prefix + auto number.

## Proposed model (to be refined, not prescribed)

- **Per-level template on headings:** extend `#הגדרות_כותרות` / `#הגדרות_כותרת<k>` with template knobs, e.g.:
  - `קידומת: "דף "` (prefix text before the number)
  - `סיומת: ". "` or `" — "` (suffix between number and body)
  - `מספור: "א"` / `"1"` / `"א׳"` — scheme for this level's number (reuse `_hb_num`)
  - `התחלה: 2` — first value (default 1; `auto` = continue)
  - `כיוון: "עולה"` / `"יורד"` — increment vs decrement
  - `צעדים: 1` — step size (so `דף ב, ד, ו` if needed)
  - When `קידומת`/`מספור` not set for a level, that level renders as today (backward-compatible, `none` = off).

- **Lists analogously:** per-depth prefix/template on `#הגדרות_רשימות` (or per-depth form), same knobs.

- **Semantics:**
  - Each level owns an independent counter (like `#מונה` per series, not the hierarchical `counter(heading)`), so inserting a `כותרת2` between two others increments only that level and leaves `כותרת1` untouched.
  - Direction `יורד` counts down from `התחלה` (useful for countdowns or reverse folios).
  - Numbers render through `_hb_num` so Hebrew `גרשיים` settings apply.
  - Whether the generated `קידומת+מספר+סיומת` appears in `#תוכן` (TOC) is a config (default: yes, since it is part of the heading's text; off means TOC shows the body only).

- **Example:**
  ```typst
  #הגדרות_כותרת2(קידומת: "דף ", מספור: "א", התחלה: 2)
  #כותרת2[ברכות] // → דף ב. ברכות
  #כותרת2[שבת]   // → דף ג. שבת
  #הגדרות_כותרת2(קידומת: "דף ", מספור: "א", התחלה: 10, כיוון: "יורד")
  // → דף י. …, דף ט. … 
  ```

## What we know vs what we don't

Known: prelude-only change is viable (state per level, read in `_hd_show` at heading location); no Rust needed for v1. Independent per-level counters give the requested behaviour; hierarchical outline counter does not.

Unknown / to decide:
1. Interaction with existing `מספור: "1.1"`: independent per-level counters vs hierarchical — keep both (two knobs) or one replaces the other when templated?
2. TOC inclusion default.
3. Scope of `התחלה`/`אפס_לפי` interaction — does `#התחל_מספור` restart templated heading numbers?
4. Template expressiveness: fixed prefix+suffix sufficient for V1 or `{n}` placeholder string e.g. `"דף {א׳} — "` wanted immediately?
5. Lists: separate issue or same prelude plumbing?

## Test gap / resolving test

No render test for per-level templated heading prefix+number.

Resolving test (engine `probe`): document with 4× `כותרת2` under 2× `כותרת1`, with `#הגדרות_כותרת2(קידומת:"דף ", מספור:"א", התחלה:2)` — assert via `probe` that each heading's measured text is `דף ב. …`, `דף ג. …` etc., in order, no duplication, plus a `כיוון:"יורד"` variant and a `כותרת1` unaffected by the `כותרת2` config, and an unchanged `מספור:none` baseline (no prefix). Also assert TOC entries carry (or not) the prefix per config.

## Relation to existing issues

Adjacent, not duplicate. #28 template coverage gate would then cover these new guarantees. Uses `_hb_num` / `_hd_show` / `#מונה` precedent. Distinct from #64 header-transfer (which copies A headings into B) — this auto-generates numbers *on* headings where they are written. No existing heading-template issue found (searched open issues for template/heading/daf).




--- comment:
Note on your last comment — applied:

> the number and template are different - they can travel together or not

Clarifying that here so V1 does not fuse them:

- **Template** = literal text around the heading/list body (e.g. `קידומת: "דף "`, `סיומת: " — "`). Works with no number at all — every `כותרת2` just gets "דף " in front.
- **Number** = independent per-level auto-counter (`מספור` scheme + `התחלה` + `כיוון:"עולה"/"יורד"` + `צעדים`). Works with no template at all — every `כותרת2` just auto-numbers ב, ג, ד via `_hb_num`.
- Together = `דף ב. <body>`, separately = `דף <body>` or `ב. <body>`, per-level independently. Same split for lists.

This is now explicit in the model below (no issue body rewrite needed beyond this note, but keeping it recorded on the issue).

--- comment:
<!-- triage-ddrr -->
**Triage — Difficulty 3/5, Risk 3/5**
- Why: Per-level prefix plus counter via Typst; wrong template numbers visibly wrong
- Risk: Visible mis-number
- Full table: `triage.csv` in repo root (D=difficulty, R=risk, 1-5 each).

# #66 Smart navigation — type what you mean, get what you need
# Smart navigation — type what you mean, get what you need

## Summary

A single text input that parses free-form references to *any sefer* and inserts the right text into your document — or asks when it isn't sure.

## What it should do (Ksav-specific)

| You type | It does |
|---|---|
| `berachos 2a` | Inserts the text of Berachos 2a into the document |
| `ברכות ב א` | Same — Hebrew input |
| `brachos 2a` | Same — phonetic English |
| `rambam hilchos teshuva 3:4` | Inserts Rambam, Hilchos Teshuva 3:4 |
| `mishnayos peah 1:2` | Inserts Mishnah Peah 1:2 |
| `shulchan aruch orech chaim 1:1` | Inserts SA OC 1:1 |
| `2a` alone | Asks "Which masechet?" |
| `berachos 2a, shabbos 3b` | Inserts each as separate blocks |
| `(berachos 2a, shabbos 3b)` | Inserts as one combined source-sheet block |
| `berachos` alone | Inserts the whole masechet text |
| `shulchan aruch orech chaim` | Inserts the whole section |

## Scope

- Works for **every sefer on the shelf**, not just Gemara.
- Address-scheme awareness: daf for Bavli, perek-mishnah for Mishnayos, perek-halacha for Rambam, siman-se'if for SA, perek-passuk for Tanach, etc.
- The parser and name table should live in `sefer-crates` (or lamdan), shared with Girsa.
- A small fuzzy-matching layer (Levenshtein or tiny model) handles variant spellings: `brachos`→ברכות, `rambam`→רמב"ם.

## Not in scope (yet)

- Ranged references (`berachos 2a-3b`), folio subdivisions, complex citations.

## Proposed resolving test

```rust
#[test]
fn smart_navigation_parses_all_schemes() {
    assert_eq!(parse("berachos 2a"), Nav::Daf("ברכות", Daf(2, 'a')));
    assert_eq!(parse("ברכות ב א"),   Nav::Daf("ברכות", Daf(2, 'a')));
    assert_eq!(parse("brachos 2a"),  Nav::Daf("ברכות", Daf(2, 'a')));
    assert_eq!(parse("2a"),          Nav::AmbiguousDaf(Daf(2, 'a')));
    assert_eq!(parse("mishnayos peah 1:2"), Nav::PerekMishnah("פאה", 1, 2));
    assert_eq!(parse("rambam hilchos teshuva 3:4"), Nav::Halacha("רמב"ם", "הלכות תשובה", 3, 4));
    assert_eq!(parse("shulchan aruch orech chaim 1:1"), Nav::Siman("אורח חיים", 1, 1));
    assert_eq!(parse("yeshayahu 40:1"), Nav::PerekPassuk("ישעיהו", 40, 1));
    assert_eq!(parse("berachos"), Nav::Masechet("ברכות"));
}
```

--- comment:
<!-- triage-ddrr -->
**Triage — Difficulty 4/5, Risk 3/5**
- Why: Shared parser plus fuzzy aliases; wrong parse inserts wrong text visibly
- Risk: Visible wrong insert
- Full table: `triage.csv` in repo root (D=difficulty, R=risk, 1-5 each).
