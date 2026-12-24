# #22 Steal from Otzaria: dictionaries, Daf Yomi Yerushalmi, measurements, encoding, deep-link params, external catalogs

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

## comment
Verification 2026-09-09: UNCERTAIN (FP suspicion 40%). grab-bag. Spot-checked against source. Not closing.

## comment
<!-- triage-ddrr -->
**Triage — Difficulty 4/5, Risk 2/5**
- Why: Grab-bag of small additive tools; wrong entries are isolated metadata errors
- Risk: Isolated metadata
- Full table: `triage.csv` in repo root (D=difficulty, R=risk, 1-5 each).

## comment
Item 4 (measurement converter) landed in dc86413e: `girsa_app::measure` converts length and volume under R. Chaim Naeh and the Chazon Ish, and the MCP catalogue exposes it as `shiurim` with both opinions side by side and a caveat. Kezayit is deliberately omitted because its values are disputed. Item 5 (encoding/visual order) was already done; remaining here are the Aramaic and rashei tevot dictionaries, Daf Yomi Yerushalmi, richer deep-link params, and external catalogs.
