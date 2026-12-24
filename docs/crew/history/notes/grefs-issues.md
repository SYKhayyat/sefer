## #45 Steal from AlHaTorah: quoted sources inside every commentary are live refs into the library, distinct from the unit's anchor

## The idea

The mapping that "blew you away" is not just "a commentary sits under a verse." It is that a commentator *quotes* other sources — Rashi cites a midrash, Tosafot cites a Yerushalmi, the Rambam cites a masechta — and on AlHaTorah each of those is a **resolvable ref**: click "עיין Bereshit 22:1" inside Rashi and you land in the library at Bereshit 22:1.

So the model distinguishes two kinds of ref on a commentary unit:
- its **anchor** — what the unit is *on* (its `data-target` / `data-range`); and
- its **quoted sources** — what the unit *points at* when it cites.

Both are the same kind of thing (a canonical ref), but they play opposite roles, and they must not be conflated in storage. The "fantastic mapping of commentaries and sources" is that second kind rendered live, throughout the corpus.

## What I want in Girsa / sefer-crates

1. A commentary unit can carry **quoted-source refs** distinct from its anchor.
2. Those refs are turned into **live links** inside the reader: click → open that source in the library (this is the existing `linkify` service, promoted from "the certain ones only" to a first-class unit property).
3. The reverse mapping ships with it: given a target source, show which open commentaries cite it — this is the `mekoros`/"where is this phrase from" service, generalized from a phrase search to a structured citation index.
4. Quoted-source refs survive re-segmentation through the same redirect table as anchors.
5. In the Source Packet, quoted sources travel with the unit's anchor, so the citation to *Ksav* carries not just where the text is but what it cites.

This is the heart of the "mapping of commentaries and sources," and it is squarely on the Girsa / `girsa-ref` / `girsa-cite` side of the seam.

## Acceptance

Open Rashi on "Beresheet 1:1"; his cited midrash is a live link that opens the midrash text in the reader; a reverse index shows every open commentary across Shas citing a given target; both directions survive a corpus re-segmentation.

Verification 2026-09-09: LIKELY-VALID (FP suspicion 25%). Spot-checked against source. Not closing.

---

<!-- triage-ddrr -->
**Triage — Difficulty 4/5, Risk 4/5**
- Why: Anchor versus quoted-ref index plus linkify; wrong ref misdirects reader silently
- Risk: Silent misdirect
- Full table: `triage.csv` in repo root (D=difficulty, R=risk, 1-5 each).

## #47 Steal from AlHaTorah: parallels relation (biblical parallels lane) and a compare desk aligned on refs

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

Verification 2026-09-09: LIKELY-VALID (FP suspicion 25%). Spot-checked against source. Not closing.

---

<!-- triage-ddrr -->
**Triage — Difficulty 4/5, Risk 4/5**
- Why: Ref-pair relation plus compare desk plus detection; false parallel misleads silently
- Risk: Silent mislead
- Full table: `triage.csv` in repo root (D=difficulty, R=risk, 1-5 each).

## #46 Steal from AlHaTorah: a commentators register (identity, era, corpora, attribution status) with map and timeline

## The idea

AlHaTorah ships a **Commentators Map and Timeline** (`/Commentators:Home/Map`, `/Commentators:Home/Timeline`): every commentator the site carries is a first-class item with who they were, roughly when, and (for later figures) where. That resolves the single most common reader question when a sefer opens a mefaresh you have never met — "who is this, and why are they here?"

Girsa already has a מפרשים/companions list (see Lamdan #9). This turns the list into **metadata**: each commentator is an entity with
- identity (canonical name in Hebrew + English, common variants/attributions like "מיוחס ל…", "attributed to…");
- a lifetime/era (enough to place them in an ordering / timeline);
- provenance where it is known;
- the **corpora they commented on** (which books they appear under) — which is what powers the Gedolah-desk selection and the "who comments here" answer.

## What I want in Girsa / sefer-crates

1. A commentator **register** as corpus metadata: an entity per commentator carrying the fields above, keyed by the same id the reader uses everywhere (so attribution, profile selection, and auto-linking all agree).
2. **Era-ordered** view (timeline) and, where we have coordinates, a **map** — but the data model first, the visual surfaces after.
3. The "who comments here" answer per base-text unit: given an anchor, list/summarize the commentator classes that have a unit (this makes the Gedolah-desk greyed-lane logic and this register the same data).
4. "Attributed to / מיוחס" handled honestly: a class can be a *tentative* attribution, and that uncertainty is a first-class field, not a silent qualifier.

## Notes

- Reuses the কমmentators/companions list; the new work is turning a flat list into typed, queryable entities and wiring them to anchors and classes.
- The visual map needs geography data we mostly do not have; make location optional and the timeline the always-available surface.

## Acceptance

Given "Rashi" → entity with era, corpus coverage, canonical names, and its attribution status; given anchor "Berakhot 2a" → the set of commentator classes with units there; a flat chronological ordering renders without inventing precise dates.

Verification 2026-09-09: LIKELY-VALID (FP suspicion 30%). Spot-checked against source. Not closing.

---

<!-- triage-ddrr -->
**Triage — Difficulty 3/5, Risk 2/5**
- Why: Commentator entities plus timeline; wrong biography is isolated metadata
- Risk: Isolated metadata
- Full table: `triage.csv` in repo root (D=difficulty, R=risk, 1-5 each).

---

**The register is in** (`b9c7093`): `girsa_corpus::commentator::Register`, plus MCP `commentator` (a person) and `commentators` (who comments on a sefer). The issue stays open for the parts below.

**The data was already there and unread.** `author`, `era`, `comp_date` and `commentary_on` are on every work; 5,150 works declare a base text and 422 author strings name the people behind them. What was missing is the grouping: `רמב״ם` is the author of 195 works here, so the shelf showed him 195 times and could never answer *who is this*.

Taken from the corpus, verbatim, nothing inferred:

| question | answer |
|---|---|
| one man or two? | the **normalized** author string (`girsa_hebrew::normalize`) — `רמב״ם`/`רמב"ם` one, `רמב״ם`/`רמב״ן` two. No fuzzy merge. |
| when? | `comp_date` first, then the era code (`girsa_corpus::era`). Span = earliest start to latest end across his works: a life, not one sefer's dates. |
| which spelling? | the most frequent is `name`, the rest `also_called` — a register showing one at random would make the other search look empty. |
| certain? | `attribution`: `stated`, or `doubted` with the qualifier **as written**. The three `מיוחס` works carry both the catalogue's claim and the title's, and this decides neither. |
| why here? | `on` — the base slugs, from `commentary_on`, which the corpus reads from the schema rather than guessing from `X on Y`. |
| unnamed? | counted, in total and per sefer: *nobody is named here* ≠ *nobody comments here*. |

Two finds worth recording:

- `מיוחס לו` is a pronoun, and `מיוחס ל` is a prefix of it. Matching phrases in list order produced a commentator called `ו`. Longest match wins now, and the pronoun yields `to: None` because a name invented for it is an identity the title did not state.
- A window prohibition (`prohibitions.test.mjs`, "girsa-search marks spans by walking, not by collecting words") caught `concordance.rs` collecting tokenized words. It counts them by walking now. The rule was written for segments and applied, correctly, to a one-word query.

Measured on the catalogue on disk (`corpus/works/index.jsonl`, 6,509 works): Rashi is one person, ראשונים, 1060–1115, 38 works, on Bavli Berakhot among others; `chronological()` is monotone in the start year wherever two people both have years. That test runs against the real catalogue, because the register's whole subject is a real corpus.

**Still open:**

1. *Per-anchor*: `girsa_app::mefarshim` already answers *which classes have a unit at Berakhot 2a*, and it does not know this register's era and attribution. Joining them means one call that answers *who is on this line* with a person behind each class, which is item 3 of the issue in its exact wording.
2. *Timeline and map surfaces*: `chronological()` is the ordering; nothing draws it. The issue says the data model first, and this is where that line falls — no browser here to check a panel against anyway.


---

**Item 3 is in** (`3c7d28c`): the per-anchor answer now names a person.

`girsa_app::mefarshim::Marks::who(at, chosen, &register)` joins the two tables that had never met — the link graph, which knows which classes have a unit at a segment and answers in slugs, and the register, which knows who wrote them. One row per class, in the reader's own tick order (the same order the comments come back in, so the names and the diburim cannot disagree), carrying name + other spellings, era in the reader's words, years, and `doubted`. `name: null` is a commentary the corpus carries anonymously — 990 works are in that state, and a row dropped there would make the list shorter than the answer it belongs to.

`Marks::everyone(at)` is the other half: with nothing ticked, `on` is empty by design (the marker follows the ticks) while `everyone` still says what is written about the line. MCP `on_line` exposes the join with `built` beside it, because *nobody wrote about this line* and *the links have not been built* are different sentences.

**And step 14 (`eyes`) is measured green here for the first time.** It was never a missing capability, it was a missing path: the nix store already holds chromium, and `EYES_BROWSER=/nix/store/7y0iz98mpfkb18ww37gzy2sjvlha3cdg-chromium-156.0.8078.47/bin/chromium node tools/eyes.mjs` gives *60 seen, 0 wrong*. Two caveats for whoever runs it next: it must be run **outside** `nix develop` (inside the devshell the wrapper picks an unwrapped chromium whose glibc is newer than the shell's — `GLIBC_2.43 not found`), and step 5 (`shell clippy`) must be run **inside** it, for the opposite reason (GTK's `gdk-3.0.pc` is only in the devshell). So a full green row is two invocations, not one; that is an environment fact and not a defect in the gate.

What is left of this issue: the timeline surface (comtai #11), and it is a window surface, which is why it is filed rather than written blind.


