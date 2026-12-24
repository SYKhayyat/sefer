# Steal from Otzar HaBina: a field review, item by item

A full review of <https://otzarhabina.com> — what it does, what is worth taking into Girsa, what Girsa already does better, and what must not be copied. The long form is [docs/otzar-habina-review.md](https://github.com/SYKhayyat/girsa/blob/main/docs/otzar-habina-review.md); this issue is the checklist, so every finding is listed here with its verdict and its one-line action.

**Reviewed** 27–28 October 2026, snapshot `?v=night20261028`. **Scope:** 99 findings across 11 areas, plus 12 anti-patterns. **Counts:** 74 takes, 13 already ours, 8 not taking, 4 decisions. **No corpus was downloaded**: the terms forbid automated bulk download, and the texts are upstream under open licences. The outreach alternative is #66.

## The site in one line

11,170 seforim in three kinds (830 PDF, 2,743 typeset, 7,597 text), ~7M line-level links, a real page engine, proof levels, and a search grammar — with a login wall around nineteen reading tools and a four-second splash.

## The ten I would do first

1. **I1–I2** — Proof status and the proofing workplace. Girsa already detects suspects and applies corrections; the missing half is a status a reader can see and a page-level workflow.
2. **D2–D6** — The links drilldown: classes → books → words, open-all, pin, peek, back. Girsa has the graph and the panel; this turns a list into a place to learn.
3. **A4–A5, I5** — A book's own page: author, place, year, topics, edition, licence, OCR status. Cheap, and it is the trust story Girsa's spec already tells.
4. **B1, B8** — A first-run/home surface that teaches the five-minute loop. Girsa has the documentation and no in-app door.
5. **C2–C3, C7–C8, C12** — Reading comfort: paper, font, width, spread, ruler, "always here". Small CSS and state; felt every day.
6. **F4–F5** — Save a result set as a shelf list, and scope search to a list. The site's most useful search feature Girsa does not have.
7. **E3, E5** — Group links by corpus, and show the linked words in the panel. Makes a 2,000-edge daf readable.
8. **G9, J7** — A visible OCR queue: progress, pause, priority, resume. Girsa runs OCR in the background and says little about it.
9. **C9, C10, G12** — Region select, the page context menu, copy page text. The scan reader becomes a working surface, not a picture.
10. **H1, H4** — Daily learning and the parasha card, within Girsa's ruling. Retention without guessing calendars.

The ordered argument is in the review; the short version is: make trust visible (proof status), make the link panel a place to learn, give a sefer its own provenance page, and give a first-run reader a door.

## How to read the checklist

`- [ ]` is work worth doing. `- [x] already ours` and `- [x] not taking` are closed deliberately — a tick there does **not** mean work was done. Size: S/M/L. Priority: P1 next, P2 soon, P3 later. The four items that need a ruling from the owner are under **Decisions**, not in the checklist.

## Full checklist

### A. The library and its catalogue

- [ ] **A4 · A book's own page** — **TAKE S P1** — One panel: identity, edition, provenance, licence, OCR/proof status, counts, and "where this came from".
- [ ] **A5 · Credit on every page, licence on the last one** — **TAKE S P1** — A "Sources & credits" section in A4 and in the print sheet, generated from the corpus record, never hand-written.
- [ ] **A2 · Breadth: eleven thousand against Girsa's shelf** — **TAKE L P2** — A coverage report first, then a curated ingestion list.
- [ ] **A3 · One work, several representations, resolved as one** — **TAKE M P2** — Add a representation/twin relation to the work model; use it in search results and the shelf.
- [ ] **A7 · Series and multi-volume sets are first-class shelves** — **TAKE S P2** — Suggest series in the shelf build; let the reader rename/merge/split.
- [ ] **A8 · Duplicate detection and book status** — **TAKE S P2** — Duplicate warning on import (title + size + first segment), and a status column: indexed / not indexed / OCR partial / corrected.
- [ ] **A6 · The catalogue as a downloadable list** — **TAKE S P3** — A `girsa-corpus` export, documented in `tools.md`.
- [x] **A1 · Three kinds of book, one library** — **already ours** — Girsa's `girsa-corpus` editions and scan layer cover the text/scan halves; the typeset third is a non-goal (C1, L1).

### B. Finding a sefer

- [ ] **B1 · A search-first home** — **TAKE M P1** — A home/first-run surface with the loop in it: search a sugya, open Rashi, send to Ksav.
- [ ] **B8 · Empty states that teach the next move** — **TAKE S P1** — Make the first-run state a door, not a diagnosis.
- [ ] **B4 · The book context menu** — **TAKE S P2** — A book context menu with the four Girsa-native verbs: open here/beside/new tab, pin, details, scan/correct.
- [ ] **B5 · Favorites, custom lists and quick buttons** — **TAKE S P2** — "Save these results as a folder" and "search this folder"; reuse the personal layer, no new store.
- [ ] **B2 · The library map** — **TAKE S P3** — A "map" toggle over the existing branch data, with counts and a filter.
- [ ] **B7 · Recent books and "continue reading"** — **TAKE S P3** — "Continue" on the home pane; "always open at this page" in the page menu (C12).
- [x] **B3 · The book pane beside the results** — **already ours** — Do not add a second splitter.

### C. Reading

- [ ] **C10 · The page context menu** — **TAKE S P2** — A context menu on the page and on a selection, wired to the existing commands.
- [ ] **C2 · The text reader's chrome** — **TAKE S P2** — One "go to" control that knows the sefer's own divisions, instead of making the reader choose between a TOC and a search.
- [ ] **C3 · Paper, font and width** — **TAKE S P2** — Paper tint (light/sepia/night) for text and scans, per-book font choice, width presets.
- [ ] **C4 · Page images on demand** — **TAKE S P2** — Prefetch the next page and the other tabs' current pages; cache aspect per book; quantise render width.
- [ ] **C5 · Text mode for a scan** — **TAKE S P2** — A split text/image toggle in the scan view, with the OCR badge and the page's proof status.
- [ ] **C9 · Select a region of a page** — **TAKE M P2** — Region select → OCR text + crop, with "copy", "search", "correct", "save image".
- [ ] **C11 · Tabs that behave like documents** — **TAKE S P3** — The three missing tab verbs; no new model.
- [ ] **C12 · "Always open at this page"** — **TAKE S P3** — A per-sefer start page in the personal layer, with a clear "use last position" default.
- [ ] **C6 · Page and amud navigation** — **TAKE S P3** — A daf/amud grid in the TOC for works with a daf paging scheme; keep the existing box.
- [ ] **C7 · Two-page spread and focused reading** — **TAKE S P3** — Spread for scans; focused reading for text is already there.
- [ ] **C8 · The reading ruler** — **TAKE S P3** — A ruler overlay with a keyboard toggle; remember per reader, not per book.
- [x] **C1 · The page facsimile** — **not taking** — A page facsimile for text would contradict a deliberate non-goal.

### D. Mefarshim

- [ ] **D2 · The three-level links drilldown** — **TAKE M P1** — Group/filter the existing link rows by corpus class, with counts; keep the sefer grouping inside each class.
- [ ] **D3 · "Open all" in a group** — **TAKE S P2** — With a cap and a confirmation that names the count; prefer panes to tabs.
- [ ] **D4 · Pin a commentary** — **TAKE S P2** — A per-work pinned mefaresh stored in the personal layer; it affects order, not inclusion.
- [ ] **D6 · The back stack** — **TAKE M P2** — A per-tab navigation stack of (work, segment, panel state); back restores all three.
- [ ] **D7 · The fixed Mikraot Gedolot desk** — **TAKE S P2** — Default companion profiles per corpus, with the site's Chumash list as a starting point (checking each edition's licence).
- [ ] **D5 · Peek before you open** — **TAKE S P3** — A peek card with the first lines and the ref; click to open; no auto-open.
- [x] **D1 · Mefarshim in classes, with counts** — **already ours** — Keep Girsa's folders; do not replace them with the site's six classes.

### E. Links between seforim

- [ ] **E3 · Grouping by corpus, not just by sefer** — **TAKE S P1** — A corpus-class facet/group in the links panel, derived from the work's taxonomy, not hand-tagged per edge.
- [ ] **E1 · Seven million edges, per line** — **TAKE L P2** — A coverage metric and a build report: lines with links / lines without, by corpus.
- [ ] **E6 · Links to books outside the corpus** — **TAKE M P2** — Allow link targets outside the shelf with a provenance record; render them with a "not on this shelf" badge.
- [ ] **E2 · A count on the line** — **TAKE S P3** — An optional count glyph in the margin for lines with links; off by default.
- [ ] **E4 · Opening at the exact address, with fallbacks** — **TAKE S P3** — Show "target not on this shelf" rather than filtering it out.
- [x] **E5 · Words in the panel** — **already ours** — Do not add a second preview path.
- [x] **E7 · The link graph is not a search result** — **already ours** — No action; cite it when someone asks for auto-sources.
- [x] **E8 · No backlinks surface** — **already ours** — Guard it; a "cited by" surface is a Girsa advantage.
- [x] **E9 · No link repair** — **already ours** — No action.

### F. Search

- [ ] **F5 · Save a result set as a list** — **TAKE S P1** — "Save these results as a folder" in the search panel; dedupe; name defaults to the query.
- [ ] **F1 · Books, not hits** — **TAKE S P2** — A "group by sefer" toggle for large result sets, with counts; default stays hits.
- [ ] **F4 · Scope: everywhere, this book, a category, a list** — **TAKE S P2** — Scope to a folder/list and to a saved result set; say the scope in the header.
- [ ] **F11 · Result ordering by representation** — **TAKE S P3** — A "best form first" sort when a work has several representations.
- [ ] **F2 · Counts first, snippets lazily** — **TAKE S P3** — Show elapsed ms on the result header; abort is done.
- [ ] **F3 · The query grammar** — **TAKE S P3** — Implement the spec's sigil-to-chip rule and document the four operators on the empty state.
- [ ] **F7 · Part-of-word search discloses what it matched** — **TAKE S P3** — Show the matched forms (capped) under the header, with "add letters" and a one-click return to exact.
- [ ] **F8 · The reference jump in the search box** — **TAKE S P3** — Use the site's cases as a resolver regression list.
- [x] **F10 · The index that builds on first use** — **not taking** — Do not make the first search pay for the index.
- [x] **F12 · The 600-book cap is said out loud** — **already ours** — No action; a reminder for new surfaces.
- [x] **F6 · Category filter with counts** — **already ours** — Facets are stronger.

### G. The personal layer and tools

- [ ] **G10 · Adding a book** — **TAKE S P2** — Reuse the import path; no admin queue.
- [ ] **G11 · Feedback with the page attached** — **TAKE S P2** — A local report bundle with context; no telemetry.
- [ ] **G5 · Lists as objects** — **TAKE S P2** — Two verbs on the existing folder model.
- [ ] **G7 · The tools drawer** — **TAKE M P2** — Keep them as tools, not search modes; each needs its own data source and licence.
- [ ] **G8 · Look up a selected word** — **TAKE S P2** — A lookup submenu on selection, with the source/licence on each result.
- [ ] **G9 · The OCR queue is visible and steerable** — **TAKE M P2** — A scan/OCR panel with the site's five facts and two controls; do not add thread pinning unless the engine exposes it.
- [ ] **G12 · Print, share and copy** — **TAKE S P3** — Add range + include marks to the print dialog; skip share links.
- [ ] **G3 · Mark types** — **TAKE S P3** — Check whether Girsa's tag already covers "key"; if not, add it as a tag kind, not a new store.
- [ ] **G4 · A topic index built from your own marks** — **TAKE S P3** — A tag index over the personal layer, with counts and jump-to.
- [ ] **G6 · History and pinned searches** — **TAKE S P3** — A recent-searches menu; saved queries stay the durable object.
- [x] **G1 · Works without an account; syncs with one** — **not taking** — Do not add accounts to get sync; the personal layer is a folder the reader owns.
- [x] **G2 · Nineteen tools behind the login wall** — **not taking** — Record it as a rule: every reading verb works offline, on the first run, with no identity.

### H. The study cycle

- [ ] **H4 · Parashat hashavua, opened at the first verse** — **TAKE S P2** — The card + first-verse landing; no new calendar.
- [ ] **H7 · Daf Yomi's nearest-page honesty** — **TAKE S P2** — Apply the same sentence to any page-mapping miss.
- [ ] **H3 · The Hebrew calendar and date converter** — **TAKE M P3** — Date converter + yahrzeit/aveilut/bar-mitzvah, with the same no-location rule.
- [x] **H5 · Siddur, tikkun koreh, shenayim mikra** — **not taking** — Note it as a corpus question, not a feature ticket.
- [x] **H6 · Saved study environments** — **already ours** — Desks are ahead.

### I. Trust, correction and provenance

- [ ] **I1 · Proof levels are first-class** — **TAKE M P1** — A page proof status (none / checked-suspects / read-against-image), a book aggregate, and a badge in the shelf, tab and search row.
- [ ] **I2 · The proofing workplace** — **TAKE L P1** — A proof pane that uses the existing suspects/fix commands, with the site's four verbs (check, clear, draft, status).
- [ ] **I5 · A book's sources and credits** — **TAKE S P1** — See A4/A5.
- [ ] **I3 · The OCR error rate is stated** — **TAKE S P2** — State the measured rate (and its conditions) in the proof panel; never present it as a guarantee.
- [ ] **I4 · Corrections capture context** — **TAKE S P2** — A report bundle with ref + context; inline confirmation after a fix.
- [ ] **I8 · Scanned vs recognised is badged** — **TAKE S P2** — Two independent badges, with hover explanations.
- [ ] **I6 · The terms are a product surface** — **TAKE S P3** — A short "where this comes from" page and a per-sefer licence record; no legal boilerplate.
- [ ] **I7 · "Not a posek" is said twice** — **TAKE S P3** — Use the site's sentence shape in the lane header and docs.
- [x] **I9 · The site has no link correction** — **already ours** — Guard it.

### J. Performance and architecture

- [ ] **J2 · The search budget** — **TAKE S P2** — Keep payloads proportional; no server.
- [ ] **J3 · The page-image budget** — **TAKE S P2** — Quantised render width + aspect cache + prefetch; measure on a 500-page scan.
- [ ] **J7 · The OCR queue is resumable** — **TAKE S P2** — See G9.
- [ ] **J4 · Catalogue payloads** — **TAKE S P3** — Keep the catalogue row small; the detail panel (A4) can ask for the rest.
- [ ] **J5 · Script and font weight, and no offline** — **TAKE S P3** — Verify the shipped font licences and the Rashi fallback chain.
- [x] **J1 · The forced splash** — **not taking** — Record it as an anti-pattern in the performance notes.
- [x] **J6 · Server-rendered pages and landing pages** — **not taking** — Do not build a web surface.
- [x] **J8 · Stable ids and a redirect map** — **already ours** — Verify work-level renames use the redirect table; no new work.
- [x] **J9 · No offline mode** — **not taking** — Offline is the moat.

### K. Accessibility, mobile and language

- [ ] **K1 · The accessibility overlay** — **TAKE S P3** — Keep the settings (contrast, spacing, stop animations, readable font) and a published statement; do not ship an overlay as the strategy.
- [ ] **K2 · Reading settings are per book** — **TAKE S P3** — Per-work look overrides, falling back to global.
- [ ] **K3 · Mobile collapses the toolbar** — **TAKE S P3** — Hide advanced controls under one button below a width breakpoint; do not port the app.
- [ ] **K5 · Mixed direction is deliberate** — **TAKE S P3** — A regression test for mixed titles.
- [ ] **K6 · Reduced motion and focus** — **TAKE S P3** — An accessibility pass over the new home/proof panels.
- [x] **K4 · The interface is fully bilingual** — **already ours** — Do not add a second string table.

## Decisions this review cannot make

- [ ] **B6 · "Open beside" and the quick window** — The split is done; the floating window is a shell question, not a library one.
- [ ] **F9 · The question mode** — If the owner wants it, it is a *query helper* that returns sources and never a verdict, with the site's disclaimer copied verbatim in spirit.
- [ ] **H1 · Eight daily tracks, from a published calendar** — Add Nach Yomi / Halacha Yomit only with a published, licensed calendar; keep the ruling for the three that are formulas in disguise.
- [ ] **H2 · Zmanim by city** — The current ruling stands unless the owner reopens it.

These are not tickets until the owner rules. Each one either reopens a documented non-goal (spec §6.2, §14) or needs a licence/permission we do not have. The review states the argument for each.

## Not taking, in one place

- **C1 · The page facsimile** — A page facsimile for text would contradict a deliberate non-goal.
- **F10 · The index that builds on first use** — Do not make the first search pay for the index.
- **G1 · Works without an account; syncs with one** — Do not add accounts to get sync; the personal layer is a folder the reader owns.
- **G2 · Nineteen tools behind the login wall** — Record it as a rule: every reading verb works offline, on the first run, with no identity.
- **H5 · Siddur, tikkun koreh, shenayim mikra** — Note it as a corpus question, not a feature ticket.
- **J1 · The forced splash** — Record it as an anti-pattern in the performance notes.
- **J6 · Server-rendered pages and landing pages** — Do not build a web surface.
- **J9 · No offline mode** — Offline is the moat.

The twelve anti-patterns named in the review, including the ones already covered above:

| | The thing | Why not |
|---|---|---|
| L1 | A typeset page for text seforim | Spec §6.2: a typesetting project, not a layout problem; the scan is the daf (§6.3) |
| L2 | Translation / bilingual reading | Spec §14: not a translation project; ship what exists |
| L3 | A question-answering mode | Spec §14: not a paskening machine; the semantic lane's own measurement says questions are its weak case |
| L4 | Login-gated reading tools | Print, copy, highlight and bookmark are not a perk of registering |
| L5 | Server accounts and sync | Local-first is the product; the personal layer is a folder the reader owns |
| L6 | Bulk download of the library | The terms forbid it; the texts are upstream under open licences; the link graph is their work |
| L7 | The four-second splash | It steals the one thing a local app is for |
| L8 | SEO landing pages from raw OCR | The scan page's meta description is OCR garbage |
| L9 | A search index built on first query | The first reader pays minutes and gets a partial answer |
| L10 | A fixed city for zmanim | Girsa deliberately does not ask where the reader is |
| L11 | An accessibility overlay as the strategy | Settings, not a widget; semantics, not a filter |
| L12 | Centralised curation / manager-only removal | A local shelf belongs to its reader |

The two that matter most: **L4** (never gate a reading verb behind an account) and **L6** (never bulk-download a library whose terms say not to; use the upstream open sources or #66).

## Numbers behind the takes

| | |
|---|---|
| Works | 11,170 (830 PDF + 2,743 typeset + 7,597 text) |
| Search, five queries | 70–485 ms server, 0.55–0.78 s end-to-end, 8–192 KB |
| Largest query | 322,056 places / 6,773 books ("שבת") |
| Question mode | 40 sources, 627 ms |
| Page image, 1000 px | 137 KB, 0.78 s |
| One masechta link file | 2,142 line entries, 1.1 MB |
| Home payload | 9.8 KB HTML + 382 KB CSS/JS, 33 font faces |
| Forced splash | 4 s minimum, 6 s maximum |

## Limits

No account was created, so the login-gated proofing workplace was observed only as a gate; the print dialog, a real printer, feedback sending, Safari/Firefox and a physical phone were not exercised. The site changes daily (`?v=night20261028`), so this is a snapshot. The downloadable Excel catalogue was linked but not fetched.

## Related

- #66 — the email to Otzar HaBina: catalogue, upstream pointers, link-graph licence, proof data, collaboration. Send only with the owner's approval.
- [docs/otzar-habina-review.md](https://github.com/SYKhayyat/girsa/blob/main/docs/otzar-habina-review.md) — the long form, with evidence and the full argument.
- Existing related issues: #44 (Gedolah desk), #45 (quoted sources), #48 (concordance), #51 (whole-word/scope), #63 (smart navigation). Several findings here confirm or extend them rather than duplicating them.



