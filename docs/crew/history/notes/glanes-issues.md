## #50 Steal from AlHaTorah: separate textual-variant, manuscript/witness, and multi-language translation lanes

## The idea

Under the gemara/perek, AlHaTorah separates **two kinds of apparatus note** by a "Notes Settings" toggle:

- **שינויי נוסח (textual variants)** — divergences between manuscript / printing witnesses;
- **מקורות וביאורים (content notes)** — sources and explanations.

And in the commentary selector, **manuscripts and printings** (`כתבי יד ודפוסים`) are themselves Commentary-lane options. So a textual-variant is *not* a content note, and the physical-history of the text is a first-class selectable body — two distinctions our current correction layer blurs.

On the translation side, AlHaTorah treats **translations as a lane too**: a "Hebrew Translation" and each targum are selectable commentaries, and `תרגומים צד בצד` (side-by-side) + language selection are reader settings, not properties of a book.

## What I want in Girsa

1. **Textual-variant lane**: a per-unit list of variant readings with their witnesses, kept separate from content notes. This is the beginning of where the correction layer's "a correction someone else made" work eventually goes — a variant is a *candidate* reading with provenance, exactly what a witness apparatus is.
2. **Manuscript/printing as a corpora class**: selectable the way a commentary class is, anchored to units, so "show me what this daf looks like in witness X" is a lawful query.
3. **Translations as a companion class** with **per-language selection and side-by-side**, folded into the same desk machinery as commentary selection (multi-language toggles and "hide these languages" as reader settings).
4. All three — variants, witnesses, translations — are units bound to anchors (the anchor-ref model) with provenance, so they re-resolve and are replaceable like any corpus text.

## Notes

- The `שינויי נוסח` / `מקורות וביאורים` split maps cleanly onto our existing willingness to keep a "correction/personal layer" separate from the replaceable source; this issue is about *textual-variant* being a distinct, structured species of that, not a field on a note.
- Side-by-side translation rendering is a desk concern; the multi-lingual unit structure is the data-model half.

## Acceptance

A daf shows {witness variants} and {content notes} as separate selectable lanes; a witness X can be opened as a commentary-class over units; a translation language can be added side-by-side and hidden; each is a unit bound to its anchor with provenance.

Verification 2026-09-09: LIKELY-VALID (FP suspicion 30%). Spot-checked against source. Not closing.

---

<!-- triage-ddrr -->
**Triage — Difficulty 5/5, Risk 4/5**
- Why: Variants plus witnesses plus translations as lanes; conflation corrupts text silently
- Risk: Silent text corruption
- Full table: `triage.csv` in repo root (D=difficulty, R=risk, 1-5 each).

