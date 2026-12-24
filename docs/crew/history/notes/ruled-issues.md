# #277 Parallel texts in sync (reledpar) need chunk anchors between two documents

BACKENDS.md step 6c (parallel texts in sync) is blocked on a model question. This issue records it and proposes an answer.

## The question

FRONTENDS.md Q11 makes texts that share a page without markers (#43: top and bottom halves, text and translation) **separate documents**. reledpar needs more than that: it pairs the two texts **chunk by chunk** (`\pstart…\pend` on the left matched with the n-th one on the right) and keeps each pair on the same spread or column pair.

So the model needs to say which chunk of document A goes with which chunk of document B.

## Proposal

- **A chunk is a block, and it can be named.** A sync anchor is a block-level `#עוגן("id")`, or the n-th top-level block when there are no anchors. This is the same identity question as a pinned note (FRONTENDS.md Q3, a hidden `מזהה:`), so it can reuse that mechanism.
- **The pairing lives in the leading document:** `#מקביל("translation.ksav", פריסה: "עמודים" | "טורים", עיגון: "עוגנים" | "בלוקים")`.
  - `פריסה` is the layout: "עמודים" is facing pages (`\Pages`) and "טורים" is facing columns (`\Columns`).
  - `עיגון` is the anchoring: "עוגנים" pairs by named anchors and "בלוקים" pairs by block order.
- **Engines.**
  - LaTeX: reledpar, with `\beginnumbering…\endnumbering` in `\begin{pages}`/`\begin{pairs}`, and one `\pstart` per chunk on each side (6b already writes the body as `\pstart` chunks).
  - Typst: side-by-side flows with no sync (an approximation, stated in the report) until #43's page compositor can align chunks.
- **Capability:** `Feature::Parallel { layout, anchoring }`. On LaTeX it is native, and on Typst it is approximate.

## Open points

- Whether anchors survive edits made outside Ksav. Named anchors do; block order does not, and that is the reason to prefer anchors.
- Whether notes on the right-hand text share the left text's series, or keep their own (reledpar supports both).

Related: #184, #43, #80.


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
<!-- triage-ddrr -->
**Triage — Difficulty 4/5, Risk 3/5**
- Why: Shared parser plus fuzzy aliases; wrong parse inserts wrong text visibly
- Risk: Visible wrong insert
- Full table: `triage.csv` in repo root (D=difficulty, R=risk, 1-5 each).
# #264 ConTeXt column sets run left to right under r2l

`\definecolumnset[daf][n=3]` under `\setupalign[r2l]` with `bidi=global` numbers its columns from the left. Commentary then flows left to right around the central span. A gemara page or a #43/#65 layout built on column sets needs the column order set explicitly. Find the column set option, or reverse the spans in the emitter, before step 8 builds on it. `spike/backends/verify/grid.tex` reproduces it.

Found in the backends spike (#260, `decisions/2026-11-30-backends-spike.md`).
Checked: nothing in the ConTeXt emitter or ksav-env.tex uses column sets yet, so this is a constraint on future #43/#65 work, not a live bug.
