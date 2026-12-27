# Open data this tree ships

Not corpus text. These are the editorial metadata files the lookups in
`girsa-corpus` read from the corpus root — and only those whose licence was
verified **at the source's own licence page**, quoted below with the URL it was
read at. Anything that failed the test is listed at the bottom with the reason,
and nothing was invented to fill a file.

Each file is committed beside the table it was built from, so what ships here
can be re-made and checked:

```sh
node tools/build-places.mjs open-data/places.tsv open-data/places.json \
    --version "2026-12-27 wikidata" \
    --source "Wikidata structured data (CC0 1.0) — https://www.wikidata.org/wiki/Wikidata:Licensing"

cp open-data/places.json corpus/places.json
```

---

## places.json — where the Mikraot Gedolot commentators were

- **File**: `places.json` (built from `places.tsv` by `tools/build-places.mjs`)
- **For**: `girsa_corpus::places` (#46) — the place answer on each
  commentators-timeline row.
- **Source**: Wikidata, read 2026-12-27 through the Wikidata API
  (`action=wbsearchentities` to find the person item, `action=wbgetentities` for
  its `P19` place of birth, that place's Hebrew label and its `P625`
  coordinates). Each line of `places.tsv` carries the person item and the place
  item it came from, so every row can be checked; `places.json` carries the same
  item numbers in each row's `source`.
- **Attribution**: Wikidata contributors, CC0 1.0 Universal —
  <https://www.wikidata.org/>.

**Licence, as the source states it**, from
<https://www.wikidata.org/wiki/Wikidata:Licensing>, read 2026-12-27:

> All structured data (i.e. the main, Property, Lexeme, and EntitySchema
> namespaces) is released into the public domain under [Creative Commons
> Zero](https://creativecommons.org/publicdomain/zero/1.0/). Text in other
> namespaces is copyrighted and available under the Creative Commons
> Attribution-ShareAlike 4.0 License.

and, further down the same page:

> All data in Wikidata has a CC0 license.

The rows here are structured data: Hebrew labels (the person's name and the
place's name), the `P19` claim, and the `P625` coordinate value. No
Wikipedia article text, no description and no prose was taken.

**What it holds**: 20 of the 22 people queried — the standard Mikraot Gedolot
commentators — join the register by `girsa_hebrew::normalize`, so `רש"י` and
`רש״י` are one name. Two were left out rather than guessed at:

| Person (Wikidata item) | Why no row |
|---|---|
| חזקיה בן מנוח (Q12407404) | Wikidata has neither a place of birth nor a place of death for him |
| משה אלשיך (Q786391) | Wikidata lists **two** places of birth (Adrianople and the Ottoman Empire era) — two places under one name is refused by the loader, and nothing here chooses between them |

A place is as Wikidata states it, in Hebrew; no name was normalized,
transliterated or corrected on the way in. A separate gazetteer was not used:
GeoNames' own export page states a Creative Commons attribution licence
(<https://www.geonames.org/export/>) and OpenStreetMap's data is ODbL, but
Wikidata already carries the person's own birthplace coordinates, so no second
source and no second licence is needed.

---

## Not shipping, and why

### Biographies (#52) — no acceptable source

`biographies.json` (the prose half of the biography lookup) has **no entry
here**, because no candidate passed. Every one was read at its own licence
page:

| Candidate | Licence, as the source states it | Why it fails |
|---|---|---|
| Otzaria's `biographies-app.json.gz` (v0.3.1, 4,305 entries) | `AGPL-3.0 with an attribution term: any use of these biographies must credit abaye (see NOTICE)`, and its credits include a CC BY-NC-SA 2.5 source — the local file's own header | AGPL and non-commercial; #52 itself says not to lift theirs |
| `openseforim/hyman` — Hyman, *Toldot Tannaim ve-Amoraim* (1910) | README: "Translations: CC BY-SA 4.0 (see `LICENSE-TEXT`). Code: MIT (LICENSE). Hyman's 1910 Hebrew text is in the public domain." — <https://github.com/openseforim/hyman> | the original is public domain but the transcription is from Hebrew Wikisource and the translation is CC BY-SA: ShareAlike is not one of the allowed licences |
| Hebrew Wikipedia / Hebrew Wikisource articles | CC BY-SA 4.0 — <https://en.wikisource.org/wiki/Wikisource:Copyrights> | ShareAlike |
| Sefaria-Export texts | `LICENSE.md`: "Each text is licensed separately, so there is no overall license for this repository... generally either 'Public Domain', 'CC0', 'CC-BY', 'CC-BY-SA' or 'CC-BY-NC'" — <https://github.com/Sefaria/Sefaria-Export/blob/master/LICENSE.md> | no single licence; a text worth using would have to be checked one by one, and no biography text was found in the export's `books.json` |
| Wikidata (CC0) | as above | passes the licence, but carries no prose: a label and a description are not a biography, and the biography table forbids inventing one |

**The gap is thus a dataset nobody here may take, not a shape that needs
building.** The lookup, its tool and its window row are in the tree and answer
`no_file` until a collection is chosen.

### Daf Yomi Yerushalmi (#22 item 3) — no acceptable source

The cycle is a published calendar, and every implementation of it found on
GitHub is under a licence this repository may not take data from:

| Candidate | Licence at its own page | Verdict |
|---|---|---|
| `hebcal/learning` (Go; `yerushalmi` package) | GPL-2.0 — <https://github.com/hebcal/learning/blob/main/LICENSE> | no |
| `hebcal/hebcal` and `hebcal/hebcal-learning` | GPL-2.0 | no |
| `KosherJava/zmanim` (`YerushalmiYomiCalculator`) | LGPL-2.1 — <https://github.com/KosherJava/zmanim/blob/master/LICENSE> | no |
| `Sefaria/sefaria-project` | GPL-3.0 | no |
| `RazDahan34/yerushalmi-daf-yomi` | README: "האלגוריתם מבוסס על KosherJava (LGPL-2.1). הקוד כאן — MIT" — <https://github.com/RazDahan34/yerushalmi-daf-yomi> | MIT is not on the allowed list, and it is a port of the LGPL-2.1 calculator |
| `HiFiveWeb/daf-yomi-calendar` (JSON/CSV of Daf Yomi dates) | README says MIT; **no licence file** in the repository — <https://github.com/HiFiveWeb/daf-yomi-calendar> | unclear, and it is the Bavli cycle, not the Yerushalmi |
| `Otzaria/otzaria` | `Personal Use License Version 1.0` — <https://github.com/Otzaria/otzaria/blob/master/LICENSE> | no |

`girsa_app::luach`'s own note stands: Daf Yomi Yerushalmi is deliberately
absent because it is a published calendar rather than a formula, and no
CC0 / CC-BY / public-domain edition of it was found to take one from.

### External catalogs (#22 item 7) — no acceptable source

- `Otzaria/otzar-HB_catalog` holds a `version.txt` and nothing else: no
  catalogue data, no licence file — <https://github.com/Otzaria/otzar-HB_catalog>.
- Otzaria's own code is the Personal Use License above, and the HebrewBooks
  and Otzar HaChochma catalogues are their owners' data, with no open licence
  published here.
- This is also a network feature (spec.md §14), so nothing of it runs today.

### What the gaps mean for a shelf

With `places.json` copied in, the places answer is `told` for the 20 people
above and `silent` for everyone else. `biographies.json` is still absent, so
that lookup answers `no_file` — which is a sentence, not an empty biography.
