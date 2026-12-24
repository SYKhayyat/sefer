# #46 Steal from AlHaTorah: a commentators register (identity, era, corpora, attribution status) with map and timeline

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

## comment
Verification 2026-09-09: LIKELY-VALID (FP suspicion 30%). Spot-checked against source. Not closing.

## comment
<!-- triage-ddrr -->
**Triage — Difficulty 3/5, Risk 2/5**
- Why: Commentator entities plus timeline; wrong biography is isolated metadata
- Risk: Isolated metadata
- Full table: `triage.csv` in repo root (D=difficulty, R=risk, 1-5 each).

## comment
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


## comment
**Item 3 is in** (`3c7d28c`): the per-anchor answer now names a person.

`girsa_app::mefarshim::Marks::who(at, chosen, &register)` joins the two tables that had never met — the link graph, which knows which classes have a unit at a segment and answers in slugs, and the register, which knows who wrote them. One row per class, in the reader's own tick order (the same order the comments come back in, so the names and the diburim cannot disagree), carrying name + other spellings, era in the reader's words, years, and `doubted`. `name: null` is a commentary the corpus carries anonymously — 990 works are in that state, and a row dropped there would make the list shorter than the answer it belongs to.

`Marks::everyone(at)` is the other half: with nothing ticked, `on` is empty by design (the marker follows the ticks) while `everyone` still says what is written about the line. MCP `on_line` exposes the join with `built` beside it, because *nobody wrote about this line* and *the links have not been built* are different sentences.

**And step 14 (`eyes`) is measured green here for the first time.** It was never a missing capability, it was a missing path: the nix store already holds chromium, and `EYES_BROWSER=/nix/store/7y0iz98mpfkb18ww37gzy2sjvlha3cdg-chromium-156.0.8078.47/bin/chromium node tools/eyes.mjs` gives *60 seen, 0 wrong*. Two caveats for whoever runs it next: it must be run **outside** `nix develop` (inside the devshell the wrapper picks an unwrapped chromium whose glibc is newer than the shell's — `GLIBC_2.43 not found`), and step 5 (`shell clippy`) must be run **inside** it, for the opposite reason (GTK's `gdk-3.0.pc` is only in the devshell). So a full green row is two invocations, not one; that is an environment fact and not a defect in the gate.

What is left of this issue: the timeline surface (comtai #11), and it is a window surface, which is why it is filed rather than written blind.

# #52 Steal from Otzaria: biographies tool (identity/era lookup for authors cited)

Otzaria ships lib/tools/biographies (biographies_screen.dart + data/models/repository/widgets) — a who-was-this-author lookup. Verified in the Otzaria 0.9.96 lib/ tree.

Not covered by the existing Otzaria-steal issues: #22 items 1–2 cover Aramaic and rashei-teivos lexicons but not people, and nothing else in #16–#21 mentions biographies. Girsa has no biographies surface (no matching module under app/src or crates).

Why it must be added: both readers and writers constantly meet names (Rishonim, Acharonim, Geonim) and need era/identity attribution — it is also the human face of the AlHaTorah commentators-register work (#46). Minimal shape: a name -> short bio lookup over a versioned data file with recorded provenance, same pattern as the shelf build. Note Otzaria's bio data is key-encoded (dart_defines key, git-ignored locally) — source or license our own data rather than lifting theirs.

## comment
Verification 2026-09-09: LIKELY-VALID (FP suspicion 30%). Spot-checked against source. Not closing.

## comment
<!-- triage-ddrr -->
**Triage — Difficulty 2/5, Risk 2/5**
- Why: Versioned bio lookup with provenance; wrong bio is bounded metadata
- Risk: Bounded metadata
- Full table: `triage.csv` in repo root (D=difficulty, R=risk, 1-5 each).

## comment
**Half of this now exists from the other end, and the other half is a data decision.**

The *identity* half — who was this author, when, what did he write, was the attribution doubted — is answered by the commentator register in #46 (`b9c7093`, MCP `commentator` / `commentators`). That is not a biography, but it is the same lookup a reader performs on the same name, it is derived from the catalogue rather than from a second dataset, and its provenance is the corpus itself.

The prose half needs a dataset this machine does not have. Otzaria's is key-encoded and git-ignored (as the issue says), and nothing else here carries licensed bios, so a `biographies` surface written today would be a loader with no rows — and #26's rule applies: a read-only surface advertised as gated, with nothing behind it, is the defect.

Two questions for you, and then the code is short:

1. **Which dataset, under what terms?** If the answer is Otzar HaBina, this belongs with #66/#67 (the outreach that asks for catalogue, pointers and licence clarity) rather than being built before it.
2. **What shape?** Proposal, mirroring `corpus/lexicon.tsv` — `name<TAB>bios<TAB>source<TAB>retrieved`, read by `girsa_corpus::biography::Biographies::of(root)`, keyed by the **same normalized name** the register uses (`girsa_hebrew::normalize`), so `רמב״ם` and `רמב"ם` find the same row and no second naming rule exists. Three answers stay distinct: the bio, `no bio for this author` (a person the register knows, with no row), and `not an author this corpus names` (no such person).

I will build the loader as soon as a source is chosen; it is about a day's worth and it is worth doing once the data is real rather than around a fixture.

