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
