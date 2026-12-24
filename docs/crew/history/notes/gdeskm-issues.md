# #44 Steal from AlHaTorah: the Gedolah desk — one base text, any set of commentary classes you choose, per corpus

## The idea

This is the "Shas open with everything you want / Tanach like that / Tur–Shulchan Arukh open with everything" feature, and it is the one the reader sees every day.

AlHaTorah's des²k (Mikraot Gedolot, Shas HaMeforash, Rambam/Tur/Shulchan Arukh) is: one **base text** + an open set of **commentary classes** you choose. Two details make it feel like magic:

- **Commentary classes, not individual seforim.** A `data-parshan` value is a class (comma-joined group) — so "the Targum lane" and "the Tosafot lane" are selectable as a unit, and AlHaTorah lists ~90 named commentaries for Shas, ~80 for Tanakh, grouped for selection rather than as an undifferentiated flat list.
- **A lane is greyed, not deleted, where a commentary is absent.** The column stays so the layout does not jump; where the class has no comment on this daf, it renders empty rather than removing the anchor.

And the choice is a profile, not a one-off: pick the set for Shas, and a *different* pick for Tanakh, and each is remembered.

## What I want in Girsa

A reading desk where:
1. You load a **base corpus** (set by the navigator) and it appears with a summary/open/closed set of companion texts.
2. Companions are grouped into **classes** (Targum, Midrash, Mefarshim, Halakhah, Textual-Variant lane, Translation lane) and you select whole classes or individual members.
3. An open class with nothing on this unit renders as an empty greyed lane, preserving layout, rather than collapsing.
4. The selected set is a **per-corpus profile**, stored in the library (not the shell), so it is durable and travels. It also rides in the Source Packet so a citation opens the right companions.
5. Desk-level reader settings become first-class toggles here, as AlHaTorah treats them: nikkud, te'amim, Rashi font, dark mode, infinite/continuation scroll.

This is a *reading-surface* feature, so it belongs in Girsa. Carrying the chosen arrangement into a *print* layout is Ksav's speculative ##15 / ##43 work; the selection model is ours.

## Notes

- Depends on the anchor model (see the "anchor ref (target + range)" issue).
- The per-corpus commenter profiles want the same "lives in the library, not the app" discipline as the מפרשים/companions list (Lamdan #9).

## Acceptance

Open "Berakhot 2a" with {Rashi, Tosafot, Ran} in Shas; open "Beresheet 1:1" and a *different*, remembered set shows for Tanakh; an open class with no comment on a given da,af renders greyed in place; both sets come back on the next session.

## comment
Verification 2026-09-09: LIKELY-VALID (FP suspicion 25%). Spot-checked against source. Not closing.

## comment
<!-- triage-ddrr -->
**Triage — Difficulty 5/5, Risk 3/5**
- Why: Base plus selectable classes plus per-corpus profiles; wrong layout shows visibly
- Risk: Visible layout error
- Full table: `triage.csv` in repo root (D=difficulty, R=risk, 1-5 each).

## comment
**Reading the tree before writing anything, because most of the alignment is already here.**

A Gedolah desk is *one base text, N commentary classes, every column on the same ref*. The second half of that already exists and is tested: `girsa_app::beside::Beside::between(leader, follower, root)` answers exactly *given this segment of the base, where does this column stand* — with `Place::At(ids)` / `Place::NoPlace` (Rashi does not comment on every line, and a column that slid to the nearest comment would show Rashi on a different line under a header naming the one you are on) / `Place::Unrelated`, and with two ways of being related (5,436 works declare `base_text_titles`, and W8's imported edges). N columns is that asked N times; nothing in it is per-pair arithmetic that would not stack.

What is genuinely missing is the **desk shape**, not the alignment:

1. `arrangement::Arrangement` is a tree of panes and shel«s — it can hold base plus N followers, but nothing in it says *these panes are a Gedolah block, scrolled as one and refilled from one chosen set*. Today that grouping lives in the reader's head (or in a saved arrangement that happens to look right).
2. `mefarshim` carries the **chosen set per sefer** (`session` remembers the ticks), which is the right home for *which classes* — but a desk needs its own chosen set frozen with it, or the desk a reader built in Elul shows different columns in Tishrei because they ticked a different mefaresh while reading something else.
3. Per corpus: a commentators register exists now (#46), so *any set of commentary classes* can be offered as a list rather than discovered by ticking and looking — but which corpora a class is *drawn from* (Sefaria's commentaries, Otzaria's, a reader's own note layer) is a data question the shelf can answer and the desk cannot yet ask.

So the recommendation, in the order I would land it: (a) a `Kind::Gedolah { base, chosen }` grouping on `Arrangement` that owns its chosen set; (b) a window block that draws N `Beside` columns from it; (c) *per corpus* folded into that chosen set as `(class, corpus)` pairs rather than a second axis. (a) and (c) are Rust and testable without a window; (b) is the part that needs eyes on it.

Filed as comtai work; nothing in this comment changes a claim the issue makes.

