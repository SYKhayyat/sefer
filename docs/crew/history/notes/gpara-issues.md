# #47 Steal from AlHaTorah: parallels relation (biblical parallels lane) and a compare desk aligned on refs

## The idea

Two AlHaTorah surfaces run on the same underlying relation: two refs pointing at the same/similar text.

- **Biblical Parallels** (a lane in the Tanakh Gedolah desk): for a given pasuk, list the parallel passages elsewhere in Tanakh.
- **Tanakh Lab / Compare Lab**: align *two* texts at matching refs and read them side by side.

"Two texts that echo each other" is a claim about refs, not about prose: this is a structured relation hanging off the anchor model, updated when the source moves. That is the kind of thing we can already express with canonical refs and a redirect table, and it is squarely the library's job.

## What I want in Girsa

1. A **parallels relation**: a unit (anchor range) is *in parallel* with one or more other units elsewhere. Rendered as a selectable lane in the desk, and as a "jump to parallel" from the unit.
2. A **compare desk**: pick two texts, align them by anchor, render side by side; the comparison position is itself just a pair of refs (so it is sendable / re-resolvable).
3. Parallel claims participate in the same life-cycle as the text: they are data with provenance (algorithmic echo-detection, or editorial), they can be corrected via the correction layer, and they re-resolve through the redirect table when a source moves.
4. In the Source Packet, a parallel or comparison is a pair/tuple of refs, so it ships to Ksav the same way a plain citation does.

## Notes

- Generate the initial set by our own echo/parallel detection over the corpus (we have the text and the search spine), rather than importing someone else's parallel tables wholesale — and mark algorithmic provenance accordingly.
- The desktop *render* (two columns, a linking line) is a reading-surface concern; the relation itself is the data model.

## Acceptance

On "Shemot 20:1" the parallel lane offers "Devarim 5:4" (or whichever parallel our detection finds); a compare desk aligns those two anchors and follows both through a re-segmentation.

## comment
Verification 2026-09-09: LIKELY-VALID (FP suspicion 25%). Spot-checked against source. Not closing.

## comment
<!-- triage-ddrr -->
**Triage — Difficulty 4/5, Risk 4/5**
- Why: Ref-pair relation plus compare desk plus detection; false parallel misleads silently
- Risk: Silent mislead
- Full table: `triage.csv` in repo root (D=difficulty, R=risk, 1-5 each).
