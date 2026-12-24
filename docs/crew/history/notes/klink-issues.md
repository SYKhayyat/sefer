# #64 Proposal: linked commentary ordering — sort a peirush into reference order via linkers

## Claim

Writing a peirush on a base text (e.g. a mishna) wants two boxes: box A = the reference text, box B = the commentary. The writer drafts B out of order, then runs one command that sorts B into A's order. Linkers in B point at units of A; they can be auto-derived from headers or explicitly marked.

This is a proposal, not a bug. It generalises what deferred-note bodies already do (`sortBodies`) from "note bodies filed at end of file" to "any commentary units sorted against any reference scope".

## Evidence — what already exists

- `ksav/app/src/deferred.ts:1342` `sortBodies(text, grouped)` — puts filed bodies back into reading order and renumbers via `renumberNotes`. Wired as `deferSort` in `ksav/app/src/main.ts:1246` and a sweep button at `main.ts:7506`.
- `ksav/app/src/deferred.ts:351-355,383-393` `problems()` already reports the three states this feature needs: `dangling` (marker, no body), `orphan` (body, no marker), `duplicate` — with jump-to-the-other-half. The filing rule (`deferred.ts:1396-1484`, stable sort, orphans sort last keyed `Infinity`) is the direct precedent.
- `ksav/app/src/numbering.ts:355,375` `resequence` / `resequenceAt` — whole-document renumber pass on siman/seif insertion; the engine has a reader (`_ix_gematria` in `ksav.typ`) but no writer service (see #20).
- `ksav/engine/typst/ksav.typ:688,721,1093` `#דיבור_המתחיל` exists as a styled semantic mark, with `#הגדרות_דיבור_המתחיל` settings — the natural auto-linker vocabulary, but nothing collects or orders by it today.

## Proposed model (to be refined, not prescribed)

- **Box A (reference scope):** a whole document, a section, a paragraph, a region, or a separate document. The scope is picked at sort time, not inferred.
- **Box B (commentary units):** a paragraph, a section, a region, or a separate document. One unit = one linker + prose.
- **Linkers:** two sources. Auto: derived from headers (`סימן`/`סעיף`/`דיבור_המתחיל` text). Explicit: a marked span for when the dibur does not match a header verbatim. Explicit always overrides auto on the same unit.
- **Sort command:** stable sort of B by rank of each linker's target in A. Pure `(doc, scope) -> (text, moved)` transform in the editor (same shape as `sortBodies`), undoable, previewable as a count.

## What we know vs what we don't

Known: the transform is editor-side (no Typst paginator involved); the dangling/orphan/duplicate taxonomy transfers directly; `דיבור_המתחיל` is the display form.

Unknown / to decide:
1. Linker syntax and where it lives in source (inline marker vs deferred-body-style name?).
2. Scope selector UX (how A is named: current section? explicit range? second document via Girsa packet?).
3. Sort key when A has repeats (same pasuk quoted twice) — first occurrence, nearest, or explicit disambiguation?
4. Duplicates (two comments, one dibur): keep input order, or flag?
5. Missing/extra: orphan units sort last (as today) or into a holding region?
6. Interaction with numbering: does a sort imply `resequence`?
7. Dry-run/bounce: show `moved N` + diff before applying, as `sortBodies` returns `{ text, moved }`?
8. Cross-document: is B-in-a-second-file in scope for v1, or same-file sections only?

## Configurability (this should be powerful)

- Linker source: auto / explicit / both (with explicit-wins).
- Scope: document / section / marked region / companion doc.
- Key: document order of A; tie-break: stable-input-order vs flag-duplicate.
- Filter: sort all of B vs only units whose linker resolves inside A.
- Orphan policy: end-of-B vs holding section.
- Grouping: flat (as today) vs grouped by A-unit (cf. `sortBodies(text, grouped)`).

## Test gap / resolving test

No test orders arbitrary commentary units against a reference scope. `sortBodies` is covered for note bodies; nothing covers linker-keyed blocks.

Resolving test: corpus of 3–4 small docs (out-of-order peirush on 5 mishnayos; duplicate dibur; one dangling linker; one orphan unit; one explicit-overrides-auto case) asserting the sort output order, `moved` count, orphan-last placement, and that a second sort is a no-op (idempotent, as healing is).

## Relation to existing issues

Adjacent, not duplicate: #20 (move deferred/numbering scans to Rust — any implementation here should consume `spans.closes` rather than adding a third full lex, per #20's note); #11 (Leo node workflow — out of scope, this stays a textual splice like section moves). Searched open issues for peirush/sort/linker/commentary ordering — no same root found.


## comment
Two things this issue does not say, or says only obliquely. Both are requirements rather than preferences, and the second one changes the shape of the resolving test.

## 1 · The ordering key is a title that is *set*, not a header that happens to be there

The body says linkers are *"auto-derived from headers (`סימן`/`סעיף`/`דיבור_המתחיל` text)"*. The intent is narrower and more explicit than that phrase:

- Certain text in a unit is **set as that unit's title** — the anchor. It is the unit's identity *for ordering*.
- **A is ordered by those titles**, in A's own order; **B is sorted by where A's matching unit sits.**
- The title therefore need not be the visible heading, and does not have to be text that matches A verbatim. Where a dibur does not match, the **explicit linker still overrides auto** — that part of the body stands unchanged.

This matters for a case the body does not mention: a unit whose only stable handle is something a reader never sees. A commentary keyed to *"the case where Rashi and the Tosafot differ about ‫בשם מהותא"* has no header to derive from, and a model that only reads headers cannot order it at all. A **set** title can be given text that is not printed.

Questions this raises, added to the "unknown / to decide" list:

- Is the title **marked** (an entry, the way `#ערך` marks a topic for the index) or is it **the first heading of the unit by convention**? Marked is safer: convention cannot be opted out of by a writer who writes a subheading first.
- If a title is set explicitly, does it change what is **displayed**? It should not, by default. A title used for matching is not a heading shown on the page, and an editor that silently promotes one to a heading would restyle a peirush.
- A unit with **no** title at all — where does it go? Orphan-last is the existing rule for a body with no marker (`deferred.ts`, keyed `Infinity`), and it should carry over unchanged.

## 2 · A toggle: do the commentary's own footnotes interleave with the base text's?

The model has nowhere to say this, and it changes the output.

Take a unit of B that **carries footnotes of its own**, and whose text sits **inside a footnote of the base text**. There are two documents here, not one document with a formatting difference:

- **Interleaved.** That note is numbered and placed **where the footnote is** — among the base text's own footnotes, in reading order. A reader crossing the base text's footnote finds the commentary's note there, and the sequence reads as one.
- **Appended.** Every note B carries is collected to the **end** of the footnote flow, whatever the anchor position was.

Which one a writer wants depends on the genre, and neither is the default for the other: a peirush on a mishna reads better interleaved; a cheshbon, a commentary on a long sugya, or anything where the base text's own footnotes are dense reads better appended. So this is a **flag** — per sort, and presumably also a document setting so a second sort does not have to be re-told.

Three questions this raises, and the third is the one that decides how big the change is:

- **Default:** interleave or append?
- **Where does the flag live** — the sort command, a document setting, or both? And if a document is re-sorted under the other flag, is that a **second undoable transform** or a re-render? It has to be undoable and named: a re-sort that silently changes whether a note is interleaved is a change the writer cannot see in the diff.
- **What does interleaving do to numbering?** The two answers are *not* the same change:
  - **renumber the base text's own footnotes** to make room — invasive, a whole-document pass, and the thing `renumberNotes` exists for; or
  - **reserve a sequence** for the commentary's notes and leave the base's alone — local, and the two sequences coexist.

  Which one is intended is not a detail: the first re-numbers notes the writer has already seen numbered, and the second does not.

## Added to the resolving test

Beyond the corpus already proposed:

- a unit whose **title is set** and does not match any header text — the `אין כותרת` case above, sorted by the set title alone;
- a unit with a title that **is** also a visible heading, asserting the title is not promoted to a second heading;
- a peirush unit **carrying footnotes** and anchored **inside a base footnote**, sorted once under each flag, asserting the note's **number and page position** under each;
- the flag **in the undo entry**, so a re-sort that flips interleaving is a step a writer can see and take back;
- and whichever numbering answer the third question settles, an assertion that the base text's own footnote numbers are either **untouched** (reserved sequence) or **deliberately renumbered** (whole-document pass) — the first run of this test should decide which, by failing.

Related: #68 is the companion that mirrors A's structure into the sorted result, and it inherits both of the above — a transferred heading sits in a unit that may carry footnotes, so the interweave flag has to be stated in its resolving test too.


## comment
<!-- triage-ddrr -->
**Triage — Difficulty 4/5, Risk 3/5**
- Why: Stable sort by linker rank with preview; needs syntax plus scope decisions
- Risk: Needs decisions
- Full table: `triage.csv` in repo root (D=difficulty, R=risk, 1-5 each).
# #68 Proposal: transfer source headings into sorted commentary (companion to #64)

## Claim

#64 sorts a peirush (Box B) into the order of a base text (Box A) via linkers. Sorting alone leaves the sorted peirush as a flat run with no headings — the reader still needs the base's structure to navigate it. This proposes that the same operation optionally **transfers structural parts of A into B**, headed by headings.

This is not a bug. It is the natural companion to #64, and was requested as: "a document can be organized in order of base text elsewhere — how about if certain structural parts — like headers — could be transferred?"

## Evidence — what already exists

- `ksav/app/src/deferred.ts:1342` `sortBodies(text, grouped)` + `main.ts:1246` `deferSort` / `main.ts:7506` sweep — the precedent for a pure `(doc, scope) -> (text, moved)` textual splice that renumbers and is idempotent.
- `ksav/app/src/deferred.ts:351-355,383-393` `problems()` — `dangling` / `orphan` / `duplicate` taxonomy and jump-to-other-half already needed here.
- `ksav/engine/typst/ksav.typ:7000` headings (`_hd_defaults`, `_hd_show`, 9 levels, per-level `הגדרות_כותרת1..9`) and `ksav/ksav/README.md:46` toolbar heading dropdown — the thing to transfer. Also `סימן`/`סעיף`/`דיבור_המתחיל` (`ksav.typ:688,721,1093`) for seforim where "heading" means a siman.
- Current `sortBodies` stable sort, orphans last keyed `Infinity` (`deferred.ts:1396-1484`) — direct precedent for tie-break/orphan policy.

## Proposed model (to be refined, not prescribed)

- **Source scope (Box A):** whole document, a section, a marked region, or a companion document (Girsa packet). Picked at sort time, not inferred.
- **Target (Box B):** commentary units (paragraph / section / region) each carrying one linker.
- **Linkers:** as in #64 — auto from headers (`סימן`/`סעיף`/`דיבור_המתחיל`/heading text) and explicit marked span; explicit wins.
- **Transfer:** at sort time, inject A's headings that govern each linker target into B at the boundary where the governing heading changes. E.g. 5 mishnayos with headings in A → sorted B gains the same headings interleaved.
- **Copy for V1, easy regenerate:** transferred headings are duplicated text in B (portable, no dependency). Re-running the command re-derives them from current A, so changing A is fixed by one regenerate. Live sync (changing A auto-updates B) is noted as desirable but out of scope for V1 — it wants either a watcher or a reference form (`#הפניה`/`#include_part`-style) and is significantly harder.
- **Configurability (requested):**
  - Which levels transfer: `levels: [1]` vs `[2]` only vs `[1,2]` vs all 9 — user picks.
  - Source scope: whole doc vs part/section/region — user picks which slice of A to mirror.
  - Level shift: e.g. A's `כותרת1` becomes B's `כותרת2` so B can keep its own title at h1.
  - Dedup: if B unit already opens with that heading text, don't inject duplicate.
  - Orphan policy: orphans sort last (as today) under a holding heading vs end-of-B.
  - Dry-run: preview `{moved, injected}` counts + diff before applying (as `sortBodies` returns `{text, moved}`).

## What we know vs what we don't

Known: transform is editor-side (no Typst paginator); taxonomy and idempotence transfer directly; headings are found via `spans.ts` (must reuse `spans.closes` per #20, not a third lex).

Unknown / to decide (owner):
1. Level naming: `#סימן` counts as which level, if at all?
2. Duplicate granularity: exact text match vs normalized?
3. Whether transferred headings are `outlined: true` (appear in `#תוכן`) or `false`.
4. Companion-doc case: is A-in-second-file in scope for V1 or same-file sections only?

## Test gap / resolving test

No test transfers headings alongside sorting. `sortBodies` is covered for note bodies only.

Resolving test (app-side, pure): corpus of 3–4 docs — out-of-order peirush on 5 mishnayos/pesukim with 2 heading levels in A; one duplicate linker; one dangling; one orphan; one `levels:[2]` only; one explicit-overrides-auto; one levelShift — asserting B output order + injected heading text/level + `moved`/`injected` counts + orphan-last + second sort idempotent + regenerate after editing A heading text updates B on rerun.

## Relation to existing issues

Companion to #64, not duplicate. #64 sorts units; this mirrors structure into the sorted result. Shares scope/linker questions with #64. Should consume `spans.closes` per #20. Distinct from #11 Leo clones (stays a textual splice like section moves).



## comment
Two clarifications landed on **#64** today that this issue inherits, and it is the better place to read them in full — but both of them reach the resolving test here, so recording the parts that apply:

**1 · The ordering key is a title that is *set*.** #64's "auto-derived from headers" is narrower than it sounds: a unit's identity for ordering is **designated text**, and it need not be a header and need not be printed. A commentary keyed only to *"the case where Rashi and the Tosafot differ"* has no header to derive from, and a model that only reads headers cannot order it.

**2 · A toggle for footnote interleaving.** A unit of B that carries footnotes **of its own**, anchored inside a footnote of the base text, has two legitimate outputs: the notes are **interleaved** with the base's own footnote flow where the anchor is, or **appended** to the end of it. That is a flag, and it depends on a decision #64 now asks explicitly — interleaving either **reserves a sequence** for the commentary's notes (base untouched) or **renumbers the base's own footnotes** (a whole-document pass). The first run of that test should decide which, by failing.

**What that means for this issue's resolving test.** A heading transferred from A into a unit that carries its own footnotes is a heading in a unit that may be interleaved or appended, so a test that asserts only "injected heading text/level" and the order will pass in both worlds and check neither. Added there: the transferred-heading case under **each** flag, asserting the heading lands in the unit the flag puts on the page, and that `moved`/`injected` counts and second-sort idempotence are asserted under both — a sort that is idempotent under one flag and not the other is a real and invisible failure.

Also worth stating here since it is this issue's own subject: if the title used for matching is **not** displayed, then a transferred heading is a *structural* thing and must not be promoted to a title. Otherwise a second sort would read the heading it injected as the anchor and re-order against it.


## comment
<!-- triage-ddrr -->
**Triage — Difficulty 4/5, Risk 3/5**
- Why: Copy headings at sort boundaries with regenerate; wrong inject shows visibly
- Risk: Visible inject error
- Full table: `triage.csv` in repo root (D=difficulty, R=risk, 1-5 each).
