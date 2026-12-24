## #22 Steal from Otzaria: dictionaries, Daf Yomi Yerushalmi, measurements, encoding, deep-link params, external catalogs

A grab-bag of smaller, self-contained steals from Otzaria. Ideas only — reimplement (their code is Personal Use License).

## Where to look (mekoros)

- `Otzaria/otzaria/lib/tools/` — aramaic_dictionary, acronyms_dictionary, measurement_converter, calendar, shamor_zachor
- `Otzaria/otzaria/docs/deep_links.md` — full `otzaria://` grammar
- `Otzaria/otzaria/docs/text_encoding_detection.md` — Windows-1255 / CP862
- `Otzaria/otzar-HB_catalog` — external catalog DBs (Otzar HaChochma, HebrewBooks)

## Items

1. **Aramaic–Hebrew dictionary** tool — what a learner reaches for; we have gematria/notarikon/atbash/dilug instruments but no lexicon
2. **ראשי תיבות dictionary** tool
3. **Daf Yomi Yerushalmi** — we ruled it "writable but nobody has"; they wrote it. Steal the calendar data, keep our honest luach
4. **Measurement converter (מדות ושיעורים)** — small, self-contained
5. **Windows-1255/CP862 decoding** — relevant to `.txt` importers taking Bar-Ilan/DBS-era files in legacy encodings
6. **Richer deep-link params** — we already have `girsa://open` / `girsa://search`; steal their parameter conventions (`?index=`, `?m=<text>` highlight, `?mode=`, Windows Jump List)
7. **External catalogs** — HebrewBooks (free) catalog search beyond the shelf; a network feature, so an explicit button (§14)

## Ruled out (deliberately not stolen)

- Shamor-Zachor learning tracker — we have Chovos Hayom for that
- DOCX export — Ksav is Typst; print-to-PDF already covers the need
- Mobile / web — the platform ruling stands

Verification 2026-09-09: UNCERTAIN (FP suspicion 40%). grab-bag. Spot-checked against source. Not closing.

---

<!-- triage-ddrr -->
**Triage — Difficulty 4/5, Risk 2/5**
- Why: Grab-bag of small additive tools; wrong entries are isolated metadata errors
- Risk: Isolated metadata
- Full table: `triage.csv` in repo root (D=difficulty, R=risk, 1-5 each).

---

Item 4 (measurement converter) landed in dc86413e: `girsa_app::measure` converts length and volume under R. Chaim Naeh and the Chazon Ish, and the MCP catalogue exposes it as `shiurim` with both opinions side by side and a caveat. Kezayit is deliberately omitted because its values are disputed. Item 5 (encoding/visual order) was already done; remaining here are the Aramaic and rashei tevot dictionaries, Daf Yomi Yerushalmi, richer deep-link params, and external catalogs.

## #52 Steal from Otzaria: biographies tool (identity/era lookup for authors cited)

Otzaria ships lib/tools/biographies (biographies_screen.dart + data/models/repository/widgets) — a who-was-this-author lookup. Verified in the Otzaria 0.9.96 lib/ tree.

Not covered by the existing Otzaria-steal issues: #22 items 1–2 cover Aramaic and rashei-teivos lexicons but not people, and nothing else in #16–#21 mentions biographies. Girsa has no biographies surface (no matching module under app/src or crates).

Why it must be added: both readers and writers constantly meet names (Rishonim, Acharonim, Geonim) and need era/identity attribution — it is also the human face of the AlHaTorah commentators-register work (#46). Minimal shape: a name -> short bio lookup over a versioned data file with recorded provenance, same pattern as the shelf build. Note Otzaria's bio data is key-encoded (dart_defines key, git-ignored locally) — source or license our own data rather than lifting theirs.

Verification 2026-09-09: LIKELY-VALID (FP suspicion 30%). Spot-checked against source. Not closing.

---

<!-- triage-ddrr -->
**Triage — Difficulty 2/5, Risk 2/5**
- Why: Versioned bio lookup with provenance; wrong bio is bounded metadata
- Risk: Bounded metadata
- Full table: `triage.csv` in repo root (D=difficulty, R=risk, 1-5 each).

---

**Half of this now exists from the other end, and the other half is a data decision.**

The *identity* half — who was this author, when, what did he write, was the attribution doubted — is answered by the commentator register in #46 (`b9c7093`, MCP `commentator` / `commentators`). That is not a biography, but it is the same lookup a reader performs on the same name, it is derived from the catalogue rather than from a second dataset, and its provenance is the corpus itself.

The prose half needs a dataset this machine does not have. Otzaria's is key-encoded and git-ignored (as the issue says), and nothing else here carries licensed bios, so a `biographies` surface written today would be a loader with no rows — and #26's rule applies: a read-only surface advertised as gated, with nothing behind it, is the defect.

Two questions for you, and then the code is short:

1. **Which dataset, under what terms?** If the answer is Otzar HaBina, this belongs with #66/#67 (the outreach that asks for catalogue, pointers and licence clarity) rather than being built before it.
2. **What shape?** Proposal, mirroring `corpus/lexicon.tsv` — `name<TAB>bios<TAB>source<TAB>retrieved`, read by `girsa_corpus::biography::Biographies::of(root)`, keyed by the **same normalized name** the register uses (`girsa_hebrew::normalize`), so `רמב״ם` and `רמב"ם` find the same row and no second naming rule exists. Three answers stay distinct: the bio, `no bio for this author` (a person the register knows, with no row), and `not an author this corpus names` (no such person).

I will build the loader as soon as a source is chosen; it is about a day's worth and it is worth doing once the data is real rather than around a fixture.


