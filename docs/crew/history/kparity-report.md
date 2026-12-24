# kparity — print-engine parity sweep

## What was done

Swept the 171 commands in `engine/src/commands.rs` against the model's
vocabulary (`engine/src/model/vocab.rs`), the capability table
(`engine/src/model/capability.rs`) and the three writers (`engine/typst/ksav.typ`,
`engine/src/model/latex.rs` + `ksav.sty`, `engine/src/model/context.rs` +
`ksav-env.tex`). Also checked notes on notes at depth 5 and deeper, parallel
texts, and multiple note series in each engine.

Everything below is written and committed; no build or test command was run
(`cargo build`, `cargo test`, `cargo clippy`, `npm test` and `tsc` were skipped
as instructed — `cargo fmt` was the only gate run).

## Findings and fixes

1. **A merged table cell was silently flattened in ConTeXt**
   `\starttabulate` has no column span here, and `context.rs` ignored `Cell.span`
   entirely while LaTeX emitted `\multicolumn`. Now `Feature::TableSpan` is
   refused for ConTeXt (`capability.rs`), the emitter writes `\ksavrefused`
   and still prints the cell's text (`context.rs`), so `--unprintable=omit`
   loses the merge but not the text, and `--unprintable=stop` says why.
   Test: `tests/context.rs::a_merged_table_cell_is_refused_and_keeps_its_text_in_context`.

2. **ConTeXt's horizontal rule ignored its colour and alignment**
   `ksav-env.tex`'s `קו_מפריד` body read only `רוחב` and `עובי`; the shipped
   look (and any call's own settings) for `צבע` and `יישור` were dropped.
   Both are now read (`ksavifknob{צבע}`, `ksavifknob{יישור}`); LaTeX's body
   already did this.
   Test: `tests/context.rs::context_rule_honours_its_colour_and_alignment`.

3. **A formula was rendered as plain text in both TeX engines**
   `#נוסחה`/`#נוסחה_בשורה` take Typst math notation and the TeX bodies wrote
   the string as literal text with no diagnostic. Now the capability table
   reports an Approximate gap for LaTeX and ConTeXt explaining that the source
   is set as text (Typst remains native).
   Test: `tests/capability.rs::a_formula_in_a_tex_engine_is_reported_as_text`.

4. **Region settings were ignored with no diagnostic in both TeX writers**
   `#אזור` settings other than `כותרת` and its `מיקום` were dropped; the
   region's `גובה` was never reported either. Added `On::Region` and a walk
   over the region's own options (`capability.rs`), so `גובה`, `פריסה` etc.
   appear in the report as Approximate gaps.
   Test: `tests/capability.rs::a_region_setting_is_reported_by_name`.

5. **A parallel option was accepted, stored, and dropped by every writer**
   `#מקביל(…, מרווח: 2em)` (anything besides `פריסה` and `עיגון`) ended up in
   `Parallel.options`, which no writer reads. The model now refuses an unknown
   parallel setting (`lower.rs`), and the Typst prelude validates the named
   options and values too.
   Test: `tests/parallel.rs::a_parallel_setting_it_does_not_take_is_refused`.

6. **A lone side of a parallel pair vanished on Typst**
   `ksav.typ`'s `מקביל` returned `none` for a single body (and ignored all
   named settings). It now prints a lone side, still prints the two sides side
   by side, refuses a value it cannot read, and refuses more than two bodies.
   Test: `tests/parallel.rs::typst_prints_a_lone_parallel_side_and_refuses_an_unknown_layout`.

7. **Four registry commands were refused on both TeX engines although their
   siblings had bodies**: `#ימין` (right), `#קטן` (tiny),
   `#מימין_לשמאל` (rtl) and `#מעבר_עמוד` (page break). Bodies added to both
   `ksav.sty` and `ksav-env.tex` with matching specs.
   Tests: `tests/latex.rs::right_tiny_rtl_and_pagebreak_have_latex_bodies`,
   `tests/context.rs::right_tiny_rtl_and_pagebreak_have_context_bodies`.

## Checks on the explicit areas

- **Notes on notes at depth 5 and more**: existing depth-5 tests cover LaTeX,
  ConTeXt and Typst; added `tests/parallel.rs::six_deep_notes_and_two_series_in_a_parallel_pair_keep_every_text`
  covering six levels (`הערה` → `הערה_ב` → … → `הערה_ה`) plus a stream note
  inside a parallel pair, in all three writers. No depth cap was touched (left
  to the nesting-limit writer).
- **Parallel texts**: `פריסה`/`עיגון` values are validated in Typst and in the
  model; single sides, empty sides, named chunk pairing and multi-series notes
  inside pairs are covered by the existing `tests/parallel.rs` suite plus the
  new tests above.
- **Multiple note series**: series letters, series-specific numbering and
  notes on notes across series are exercised in `tests/parallel.rs` (new six
  deep test) and the existing `tests/latex.rs`/`tests/context.rs` deep-series
  tests. No silent merge was found below the hard 25-letter TeX series limit;
  that limit is a remaining engine limit (see below).

## Remaining limits seen (not changed here)

- LaTeX/ConTeXt series letters in `model/channels.rs` are single letters
  `A`–`Z`; more than 25 declared/implicit note series cannot be named. This is
  a hard limit of the current `\ksavchannel`/`\definenote` naming; not
  silently hit in normal documents, but worth an explicit diagnostic in a
  follow-up if documents with >25 streams are expected.
- Commands with no TeX body are already refused by the capability table
  (`Feature::Command` / `Signature`, "no LaTeX/ConTeXt body for this command
  yet"); they are listed as `refused` in the parity table below.
- Elements whose options the writers do not read (list/table/mark/note/image
  settings) already surface as Approximate gaps; formulas now do too.

## Parity table

Legend: **native** = printed as asked; **approximate** = printed differently
and said so by the capability report; **refused** = the writer emits
`\ksavrefused` and the report says why; **in its container** = not a
standalone command, handled inside its list/table argument.

| Command (he / en) | Category | Typst | LaTeX | ConTeXt |
|---|---|---|---|---|
| `#הדגשה` / `bold` | style | native | native | native |
| `#נטוי` / `italic` | style | native | native | native |
| `#קו_תחתון` / `uline` | style | native | native | native |
| `#קו_חוצה` / `sthrough` | style | native | native | native |
| `#עיצוב` / `styled` | style | native | refused | refused |
| `#סימון` / `mark` | style | native | native | native |
| `#רברבתי` / `scaps` | style | native | native | native |
| `#כתב_רשי` / `rashi` | style | native | refused | refused |
| `#עילי` / `sup` | style | native | native | native |
| `#תחתי` / `sub_` | style | native | native | native |
| `#גדול` / `big` | style | native | native | native |
| `#קטן` / `tiny` | style | native | native | native |
| `#צבע` / `color` | style | native | refused | refused |
| `#רקע` / `bg` | style | native | refused | refused |
| `#גופן_שונה` / `usefont` | style | native | refused | refused |
| `#קוד` / `mono` | style | native | refused | refused |
| `#גודל_גופן` / `fsize` | style | native | refused | refused |
| `#מרווח_אותיות` / `track` | style | native | refused | refused |
| `#שער` / `title` | heading | native | native | native |
| `#תת_שער` / `subtitle` | heading | native | native | native |
| `#כותרת1` / `h1` | heading | native | native | native |
| `#כותרת2` / `h2` | heading | native | native | native |
| `#כותרת3` / `h3` | heading | native | native | native |
| `#כותרת` / `hlevel` | heading | native | native | native |
| `#כותרת_בהערה` / `note_heading` | heading | native | refused | refused |
| `#הגדרות_כותרת_בהערה` / `note_heading_config` | heading | native | refused | refused |
| `#הגדרות_כותרות` / `headings_config` | heading | native | native | native |
| `#הגדרות_כותרת1` / `h1_config` | heading | native | native | native |
| `#הגדרות_כותרת2` / `h2_config` | heading | native | native | native |
| `#הגדרות_כותרת3` / `h3_config` | heading | native | native | native |
| `#הגדרות_כותרת4` / `h4_config` | heading | native | native | native |
| `#הגדרות_כותרת5` / `h5_config` | heading | native | native | native |
| `#הגדרות_כותרת6` / `h6_config` | heading | native | native | native |
| `#הגדרות_כותרת7` / `h7_config` | heading | native | native | native |
| `#הגדרות_כותרת8` / `h8_config` | heading | native | native | native |
| `#הגדרות_כותרת9` / `h9_config` | heading | native | native | native |
| `#מרכז` / `center_` | align | native | native | native |
| `#ימין` / `right_` | align | native | native | native |
| `#שמאל` / `left_` | align | native | native | native |
| `#משמאל_לימין` / `ltr_` | align | native | native | native |
| `#מימין_לשמאל` / `rtl_` | align | native | native | native |
| `#רשימה` / `bullets` | list | native | native | native |
| `#ממוספרת` / `numbered` | list | native | native | native |
| `#ממוספרת_עברית` / `henum` | list | native | native | native |
| `#פריט` / `item` | list | native | native (in its container) | native (in its container) |
| `#רשימת_הגדרות` / `deflist` | list | native | refused | refused |
| `#הגדרות_רשימות` / `lists_config` | list | native | refused | refused |
| `#טבלה` / `mktable` | table | native | native | native |
| `#תא` / `cell` | table | native | native (in its container) | native (in its container) |
| `#כותרת_תא` / `headcell` | table | native | native (in its container) | native (in its container) |
| `#הגדרות_טבלאות` / `tables_config` | table | native | refused | refused |
| `#מיזוג` / `colspan_` | table | native | native (in its container) | native (in its container) |
| `#הערה` / `fnote` | footnote | native | native | native |
| `#ערוץ` / `channel` | footnote | native | native | native |
| `#אזור` / `region` | footnote | native | approximate | approximate |
| `#הצג_אזור` / `show_region` | footnote | native | native | native |
| `#הערה_על_הערה` / `subnote` | footnote | native | native | native |
| `#הערה_א` / `tier1` | footnote | native | native | native |
| `#הערה_ב` / `tier2` | footnote | native | native | native |
| `#הערה_ג` / `tier3` | footnote | native | native | native |
| `#הערה_בדרגה` / `tier` | footnote | native | native | native |
| `#הגדרות_הערות` / `footnote_config` | footnote | native | refused | refused |
| `#הגדרות_טקסט_הערות` / `notes_text_config` | footnote | native | refused | refused |
| `#הגדרות_מספור` / `numbering_config` | footnote | native | refused | refused |
| `#התחל_מספור` / `restart_numbering` | footnote | native | refused | refused |
| `#המשך_מספור` / `continue_numbering` | footnote | native | refused | refused |
| `#מונה` / `count_` | footnote | native | refused | refused |
| `#הגדרות_מונה` / `counter_config` | footnote | native | refused | refused |
| `#הפניה_להערה` / `noteref` | reference | native | refused | refused |
| `#מדור_א` / `band1` | footnote | native | refused | refused |
| `#מדור_ב` / `band2` | footnote | native | refused | refused |
| `#מדור_ג` / `band3` | footnote | native | refused | refused |
| `#מדור_בדרגה` / `band` | footnote | native | refused | refused |
| `#הערות_מדורגות` / `banded_notes` | footnote | native | refused | refused |
| `#הגדרות_מדורגות` / `banded_config` | footnote | native | refused | refused |
| `#הערתסיום` / `endnote` | footnote | native | refused | refused |
| `#הגדרות_הערתסיום` / `endnote_config` | footnote | native | refused | refused |
| `#הערות_בסוף` / `endnotes` | footnote | native | refused | refused |
| `#הגדרות_הערות_סיום` / `endnotes_config` | footnote | native | refused | refused |
| `#הערות_בסוף_צד` / `endnotes_side` | footnote | native | refused | refused |
| `#מדף_א` / `pageband1` | footnote | native | refused | refused |
| `#מדף_ב` / `pageband2` | footnote | native | refused | refused |
| `#מדף_ג` / `pageband3` | footnote | native | refused | refused |
| `#מדף_בדרגה` / `pageband` | footnote | native | refused | refused |
| `#הגדרות_מדפים` / `pagebands_config` | footnote | native | refused | refused |
| `#הערה_זרם` / `stream_note` | footnote | native | native | native |
| `#הערת_תוכן` / `contentnote` | footnote | native | native | native |
| `#הערת_מקור` / `sourcenote_stream` | footnote | native | native | native |
| `#הגדרות_זרמים` / `streams_config` | footnote | native | refused | refused |
| `#הערה_בשם` / `note_named` | footnote | native | refused | refused |
| `#גוף_הערה` / `note_body` | footnote | native | refused | refused |
| `#גופי_הערות` / `note_bodies` | footnote | native | refused | refused |
| `#ציטוט` / `blockquote` | block | native | native | native |
| `#הערת_צד` / `callout` | block | native | native | native |
| `#אזהרה` / `warnbox` | block | native | native | native |
| `#הצלחה` / `okbox` | block | native | native | native |
| `#תיבה` / `framebox` | block | native | native | native |
| `#מקור` / `cite_` | block | native | native | native |
| `#קו_מפריד` / `hrule` | layout | native | native | native |
| `#הגדרות_קו_מפריד` / `hrule_config` | layout | native | refused | refused |
| `#מרווח` / `vspace` | layout | native | native | native |
| `#מעבר_עמוד` / `pbreak` | layout | native | native | native |
| `#הזחה` / `indent_` | layout | native | native | native |
| `#טורים_בלוק` / `cols` | layout | native | refused | refused |
| `#מקביל` / `parallel` | layout | native | native | approximate |
| `#חסר` / `blank` | layout | native | native | native |
| `#מעבר_שורה` / `lbreak` | layout | native | native | native |
| `#מעבר_פסקה` / `parabreak` | layout | native | native | native |
| `#מעבר_טור` / `cbreak` | layout | native | native | native |
| `#רווח_אופקי` / `hspace` | layout | native | native | native |
| `#תמונה` / `img` | image | native | native | native |
| `#לטך` / `latex` | block | native | native | refused |
| `#קונטקסט` / `ConTeXt` | block | native | refused | native |
| `#הגדרות_תמונה` / `image_config` | image | native | refused | refused |
| `#סימן` / `siman` | torah | native | refused | refused |
| `#סעיף` / `seif` | torah | native | native | native |
| `#פסוק` / `verse` | torah | native | native | native |
| `#מראה_מקום` / `sourcenote` | torah | native | refused | refused |
| `#ציון` / `refmark` | torah | native | refused | refused |
| `#גמרא` / `gemara` | torah | native | refused | refused |
| `#אות` / `os` | torah | native | refused | refused |
| `#דיבור_המתחיל` / `dh` | torah | native | refused | refused |
| `#ציון_מקור` / `sourceref` | torah | native | refused | refused |
| `#כלול` / `include_part` | block | native | refused | refused |
| `#מפתח_מקורות` / `sourceindex` | torah | native | refused | refused |
| `#ערך` / `indexentry` | torah | native | refused | refused |
| `#מפתח_ענינים` / `topicindex` | torah | native | refused | refused |
| `#רשימת_סימונים` / `marklist` | torah | native | refused | refused |
| `#הגדרות_סימונים` / `marks_config` | torah | native | refused | refused |
| `#הגדרות_סימן` / `siman_config` | torah | native | refused | refused |
| `#הגדרות_סעיף` / `seif_config` | torah | native | refused | refused |
| `#הגדרות_אות` / `os_config` | torah | native | refused | refused |
| `#הגדרות_מראה_מקום` / `sourcenote_config` | torah | native | refused | refused |
| `#הגדרות_ציון` / `ref_config` | torah | native | refused | refused |
| `#הגדרות_גמרא` / `gemara_config` | torah | native | refused | refused |
| `#הגדרות_דיבור_המתחיל` / `dh_config` | torah | native | refused | refused |
| `#הגדרות_פסוק` / `verse_config` | torah | native | refused | refused |
| `#הגדרות_ציון_מקור` / `sourceref_config` | torah | native | refused | refused |
| `#הגדרות_ערך` / `indexentry_config` | torah | native | refused | refused |
| `#הגדרות_ציטוט` / `blockquote_config` | block | native | refused | refused |
| `#הגדרות_הערת_צד` / `callout_config` | block | native | refused | refused |
| `#הגדרות_אזהרה` / `warnbox_config` | block | native | refused | refused |
| `#הגדרות_הצלחה` / `okbox_config` | block | native | refused | refused |
| `#הגדרות_תיבה` / `framebox_config` | block | native | refused | refused |
| `#הגדרות_מקור` / `cite_config` | block | native | refused | refused |
| `#הגדרות_שער` / `title_config` | heading | native | refused | refused |
| `#הגדרות_תת_שער` / `subtitle_config` | heading | native | refused | refused |
| `#עם_פירוש` / `commentary` | torah | native | refused | refused |
| `#עם_הערות_צד` / `sidenotes` | footnote | native | refused | refused |
| `#הערת_גיליון` / `sidenote` | footnote | native | refused | refused |
| `#עם_הערות_דו_צד` / `twosided` | footnote | native | refused | refused |
| `#הערת_ימין` / `noteright` | footnote | native | refused | refused |
| `#הערת_שמאל` / `noteleft` | footnote | native | refused | refused |
| `#הוספה` / `inserted` | review | native | refused | refused |
| `#מחיקה` / `deleted` | review | native | refused | refused |
| `#הערת_עורך` / `comment_` | review | native | refused | refused |
| `#הגדרות_סקירה` / `review_config` | review | native | refused | refused |
| `#הגדרות_הוספה` / `inserted_config` | review | native | refused | refused |
| `#הגדרות_מחיקה` / `deleted_config` | review | native | refused | refused |
| `#הגדרות_הערת_עורך` / `comment_config` | review | native | refused | refused |
| `#מקטע_עמוד` / `page_section` | layout | native | refused | refused |
| `#כותרת_עליונה` / `running_head` | layout | native | refused | refused |
| `#כותרת_תחתונה` / `running_foot` | layout | native | refused | refused |
| `#נוסחה` / `formula` | math | native | approximate | approximate |
| `#נוסחה_בשורה` / `iformula` | math | native | approximate | approximate |
| `#הגדרות_נוסחה` / `formula_config` | math | native | refused | refused |
| `#הגדרות_נוסחה_בשורה` / `iformula_config` | math | native | refused | refused |
| `#תוכן` / `toc` | reference | native | refused | refused |
| `#סמן` / `anchor` | reference | native | native | native |
| `#עוגן` / `chunk_anchor` | reference | native | native | native |
| `#הפניה` / `xref` | reference | native | native | native |

## UI needed

No new buttons or screens are needed for these fixes. The only UI consequence
is that the existing completion/report surfaces now show the new gaps (a merged
table cell in ConTeXt, a region setting, a formula in TeX, an unknown parallel
option) through the existing capability report/completion data; no new control
is proposed. The registry snippets are unchanged (including the `פסוק` snippet
order mismatch observed while sweeping, left for a UI/registry pass).
