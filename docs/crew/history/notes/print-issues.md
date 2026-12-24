# #386 Typst: notes in a run of headings print on the page before their headings (sticky migration leaves the entries behind)

## What the writer sees

A run of headings, where an earlier heading carries a note (`#הערה`), crosses a page break. The headings move to the next page together, as keep-with-next requires. **Their notes stay behind**, at the foot of the earlier page, under body text that has nothing to do with them. Each note is printed exactly once, on the wrong page.

Found on the corpus document `sikkum-basar-chalav` (Typst). It opens with 40-odd headings in a row, many with notes. **Pages 1 and 2 hold nothing but notes**, and the first heading, `איסורי בשר בחלב:`, starts on page 3 (counted with poppler's `pdftotext`, not only with our reader). LuaLaTeX and ConTeXt put every one of those notes on its heading's page.

## Smallest repro (ksav, Typst engine, release binary of cfeb7d5)

N body paragraphs, then two headings in a row with a note each, then body:

```
שורה של טקסט גוף כדי למלא את העמוד עד סופו.   ← × N
#כותרת3[כותרת אלף#הערה[הערה אלף.]]
#כותרת4[כותרת בית#הערה[הערה בית.]]
גוף אחרי הכותרת.
```

| N | page 1 | page 2 |
|---|---|---|
| 27 | both headings, body, both notes | — |
| **28** | **הערה אלף, הערה בית** | כותרת אלף, כותרת בית, body |
| **29** | **הערה אלף** | both headings, body, הערה בית |
| 30 | — | everything |

A **single** heading with a note does not show it under ksav's Typst 0.15 (scanned N = 26…56). Thirty headings in a row with a note each put 26 notes on pages 1 and 2 and all 30 headings on page 3.

## Upstream Typst has it too, so this is not ksav's show rule

Plain Typst, no ksav at all (CLI 0.14.2):

```typ
#set page(height: 300pt)
#v(150pt)
Body before.

=== Head A#footnote[Note A.]
=== Head B#footnote[Note B.]
Body after.
```

The output is `Note A` alone on page 1, and both heads, the body and `Note B` on page 2. Under 0.14.2 one heading is enough (`#v(170pt)` with only `Head A`).

Any block inside a heading's show rule inherits `sticky: true`. ksav's `_hd_show` (`engine/typst/ksav.typ:7229`) returns a plain `block(...)`, so its headings are sticky too. I checked: `block(it.body)` and `context block(it.body)` both keep the bug, and only an explicit `block(sticky: false, …)` makes it go away.

## Root cause (read in `typst-layout-0.15.0`, not patched and tested)

1. Placing a note's entry pushes it into the composer's `column_insertions` and records its location in `skips` (`flow/compose.rs:~500`). Then it asks for a relayout (`compose.rs:412`).
2. On the relayout the note is in `skips`, so it is not placed again.
3. The sticky group then runs out of page. `Distributor::restore` (`flow/distribute.rs:635`) rolls back `composer.work` and truncates `items`, which moves the headings to the next region. **It does not touch `column_insertions`**, so the entries of notes whose markers just moved stay in this region.
4. `finalize` merges the region's `skips` into the work (`compose.rs:209`), so the next page skips those notes too. Each note ends up printed once, on the earlier page.

This breaks the invariant stated at `compose.rs:~478` ("marker and entry are on the same page").

## Fix paths, best first

1. **Upstream.** On a sticky restore, `restore` must also drop the insertions (and `skips`) added after the snapshot. Because that frees space, it must relayout rather than just truncate. The snapshot would carry the insertion lengths and the skip count. First check whether a newer Typst already has it: I have not checked upstream's tracker or newer releases. Then either bump, or carry the patch with `[patch.crates-io]` until it lands.
2. **ksav-side mitigation, with a cost.** Emit `sticky: false` on a heading that holds a note *and* is followed directly by another heading. The heading next to the body stays sticky, so an orphaned heading is still impossible for the last heading of a chain. The cost: an upper heading of a chain can be left at a page foot. Not recommended unless (1) stalls.
3. **Not a fix:** `sticky: false` on every heading. That brings orphaned headings back everywhere.

## How it will be guarded

#370's new engines rule, "a note starts on its anchor's page or the next", catches this on `sikkum-basar-chalav` under Typst. It goes into `expected.mjs` under this issue, so the gate turns it into "fixed" when it starts passing.



# #387 Typst: a line with several notes moves to the next page and leaves its first note's entry behind (relayout keeps placed footnotes)

**Claim.** Under Typst, a line that carries several notes can be moved to the next page while the entry for its first note stays printed on the page before. The reader meets note 123 at the bottom of p6 and finds its marker on p7. No heading is involved. This is not #386's sticky migration; it is a second way the same invariant breaks: a note's entry is placed on a page its anchor is not on.

**Evidence.**

- `avodah-zarah-mishnayos` from the corpus, Typst build. The line `מִתְרַפְּאִין מֵהֶן רִפּוּי מָמוֹן,¹²³ אֲבָל לֹא רִפּוּי נַפְשׁוֹת¹²⁴ ¹²⁵ ¹²⁶ ¹²⁷ ¹²⁸ ¹²⁹` is the first line of p7. The entry `123 רצה לומר, ממון (בהמה) של ישראל מתרפאים מהם` is the last entry on p6, and entries 124–129 are on p7. The same happens on p12→p13 (notes `גויים היו מציירים…` and `סובר שלא עושים…`). In both places the line just before is a `#ממוספרת` item, not a heading. The prelude has no `sticky` anywhere (`grep sticky engine/typst/ksav.typ` is empty).
- Found by the new #370 rule "every note starts on its anchor's page or the next" in `app/test/rules/engines.mjs`.
- Upstream Typst 0.14.2 CLI reproduces it with no ksav involved. On an A4 page with 72pt margins, use `#v(584pt)` and then one paragraph whose first line carries four footnotes of 30–60 words each:

  ```typst
  #set page(height: 842pt, width: 595pt, margin: 72pt)
  #v(584pt)
  Anchorword#footnote[Firstnote word …] then#footnote[Second …] more#footnote[Third …] and#footnote[Fourth …] text text text …
  ```

  - p1 prints footnote entries 1–3 and no body text.
  - p2 prints the whole paragraph with markers 1–4, and only entry 4.
  - The same happens for `v(616pt)`, `v(648pt)` and `v(656pt)`. The heights in between are fine.

**Root cause, as read in the source.** I read this in typst-layout 0.15.0 and did not patch-test it.

1. The line is not sticky, so `Distributor::frame` (`flow/distribute.rs:381`) calls `Composer::footnotes` before pushing the line.
2. `footnotes` (`flow/compose.rs:357`) lays out the first note's entry into `column_insertions`. That note is the only one that may migrate its origin, and it fits, so it is placed and marked skipped.
3. The later notes are queued or placed, and the call returns `Stop::Relayout` so the column is laid out again with the entries' height taken off.
4. On the relayout, `Distributor::line` (`distribute.rs:277–292`) finds that the line no longer fits in what is left, so it returns `Stop::Finish`. The line goes to the next region.
5. The entries placed in step 2 are kept, because relayout keeps insertions by design. The note is now in `skips`, so it is not laid out again next to its marker.

**Fix paths.**

1. Upstream (preferred): when a relayout ends with the origin frame of an already-placed footnote not placed in this region, drop that footnote's insertion and its skip, so it follows its line. A newer Typst than 0.15 may already do this. Checking needs a web lookup, which this pass did not make.
2. A ksav mitigation, if upstream is slow: none is clean. Keeping notes' total height in the line's `need` is not reachable from the prelude. Note it and wait.
3. Not a mitigation: lowering note sizes or margins only moves the heights at which it happens.

**Resolving test.** `engines · avodah-zarah-mishnayos · typst · every note starts on its anchor's page or the next` passes. It is listed in `app/test/rules/expected.mjs` under this issue until then, and goes red when it starts passing.

Related: #386 (same invariant, sticky path), #370 (the rule that found it).



# #425 PDF text layer: pointed Hebrew copies with doubled letters (Typst splits a mark into its own text object without ActualText)

Copying, searching or reading aloud pointed Hebrew from a printed PDF gives doubled or tripled letters. The page looks right; the text layer under it is wrong.

## What a reader gets

`pdftotext` (poppler) on the engine's PDFs, `--engine typst`:

| printed | text layer |
|---|---|
| `אֱלֹהִים` (plain body) | `ֱא ֹלֹלִה ים` (לֹ twice) |
| `#הדגשה[בְּרֵאשִׁית]` | `ְּבְּבְּב ֵר אִׁש ית` (בְּ three times) |
| kesubah title `כְּתֻבָּה` | `ְּכְּכְּכ ֻת ָּבָּב ָּבה` |
| kesubah `#הדגשה[בֶּן]`, `#הדגשה[בַּת]` | `ֶּבֶּב ֶּבן`, `ַּבַּב ַּבת` |

Ctrl+F for `בן` in the kesubah PDF does not find it, and a screen reader reads the doubled letters.

## Root cause (upstream: Typst's PDF writer, not `ksav.typ`)

Plain Typst 0.14.2 does the same with no ksav code in the way:

```typ
#set text(font: "Frank Ruhl Hofshi", lang: "he", dir: rtl)
בְּרֵאשִׁית בָּרָא אֱלֹהִים
#strong[בְּרֵאשִׁית בָּרָא אֱלֹהִים]
```

So does every other Hebrew face tried (David Libre, and the Libertinus fallback). The engine is on typst 0.15.0 / krilla 0.8.2 (`engine/Cargo.lock`).

The content stream of that PDF, decompressed with `qpdf --qdf`, shows the mechanism for `לֹ`:

- The cluster is two glyphs: `<0005>` the holam and `<0006>` the lamed.
- GPOS sets the holam 0.044pt off the baseline (`cm … 763.7196` against `763.7636`). Typst then starts a **new text object** for it: the holam is in `/Span <</MCID 1>>` and the lamed in `/Span <</MCID 2>>`.
- A cluster that stays in one text object is wrapped in `/Span <</ActualText …>>`; for example `הִ` is `<feff05d405b4>`. A cluster split across two objects gets **no** ActualText.
- The ToUnicode CMap maps both glyphs to the whole cluster (`<0005> <05DC05B9>` and `<0006> <05DC05B9>`), so an extractor reads `לֹ` once per glyph.

Bold triples where regular doubles: FrankRuhlHofshi-Bold positions the dagesh and the vowel apart, so `בְּ` becomes three objects.

## What could be done

- **Upstream** (the real fix): give a split cluster one ActualText across its objects, or map only its first glyph to the cluster text and the others to nothing. Not found among typst/typst issues; the closest are #6156 (a visible duplicate under font fallback, a different bug) and krilla #501 and #411 (spaces inside RTL clusters, and viewers that ignore ActualText).
- **In ksav**, until then: rewrite the ToUnicode of a subset so that a mark glyph positioned on its own maps to nothing. It would be a post-pass over the PDF the engine writes. Not small; listed so the choice is visible.

## Found by

`test/rules/marksprint.mjs` (TEST-STAGES 4 C): kesubah's bold `בן`, `בת` and `והכל` were "not printed", because the text layer had `ןבבב`.


## comment
Upstream: typst/typst#4225 is the open issue for this class (complex-shaping clusters extract wrong). Its comment of 2026-12-06 traces Thai doubling to the same cause found here: Typst starts a new text item when a glyph's vertical offset changes (crates/typst-layout/src/inline/shaping.rs#L348-L359), and the mark falls outside its cluster's /ActualText. The Hebrew data point from this issue is posted there: https://github.com/typst/typst/issues/4225#issuecomment-7732638191. Nothing to change in ksav.typ; this stays open until a Typst release fixes it and the engine takes it.
# #465 ConTeXt: notes on siach-shai-shabbos-perek-1 print two pages after their anchors

# 465 ConTeXt: notes on siach-shai-shabbos-perek-1 print two pages after their anchors

`engines` rule "every note starts on its anchor's page or the next" (#370) fails on the
ConTeXt build of `siach-shai-shabbos-perek-1`:

```
✗ engines · siach-shai-shabbos-perek-1 · context · every note starts on its anchor's page or the next
    18 of 18 placed notes found; 6 misplaced: אסורלולצאתבו on p5, its anchor on p3;
    רצהלומרלאיקר on p5, its anchor on p3; רשימפרששחושש on p6, its anchor on p3
```

All 18 placed notes were found, and 6 of them print two pages after the page carrying their
marker (p3 → p5, p3 → p6). Typst and LuaLaTeX put the same notes on the anchor's page or the
next. This is the same page-heavy note apparatus as #356/#397: ConTeXt's note splitter now
splits (`split=tolerant`, note spacing #463), but a split note can start a page later than
the one after its anchor.

**Resolving test.** `engines · siach-shai-shabbos-perek-1 · context · every note starts on
its anchor's page or the next` passes (listed in `app/test/rules/expected.mjs` under this
issue until then).



