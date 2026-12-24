# Girsa #47 — automatic parallel detection and its measurement

Branch: `merge-parallels`, worktree `~/.cache/ksav-crew/w-gpar`. Engine and data
layer only; no UI code was changed. Corpus reads were read-only; only the worktree, the
Girsa target directory and `/tmp/claude-1000/s/168637437387/scratchpad` were written.

## Commits

- `ac10a406` Add a machine-found link method and keep reader repairs over it
- `23ff3156` Find parallel passages by their words and store them as machine-found
- `6bea276a` Set the parallel detector's defaults from the #47 measurement

## 1. What the engine does

`girsa-link/src/parallels.rs` + bin `girsa-link-parallels`:

- Normalizes text through the tree's one normalizer (`girsa_hebrew::for_each_token`): markup,
  HTML entities and editorial `{ס}`/`{פ}` markers are stripped; nikud and te'amim are
  removed; final letters are folded; common attached prefixes (ו/ה/ב/כ/ל/מ/ש/ד) are peeled
  while the word stays long enough; internal ו/י are folded where that is the cheap
  ktiv-male/chaser tolerance.
- **Candidates:** 2-word shingle inverted index. A shingle appearing in more than
  `max_df` passages is a stock phrase and is dropped *including its earlier occurrences*
  (the pair evidence is collected in a second pass over the surviving posting lists, so a
  formula's first `max_df` copies cannot pair with each other). Pairs sharing at least
  `min_shingles` surviving shingles go on.
- **Verification:** word-level LCS and longest contiguous run over canonical words. A
  finding needs `matched >= min_matched` and `matched / min(len_a, len_b) >= min_coverage`,
  and passage length is bounded by `min_words`/`max_words`. Same-work pairs are allowed
  (Ps 14/53), but passages within `neighbours` of each other in reading order are skipped.
- **Storage:** every finding becomes an `Edge` with `EdgeType::ParallelTo`,
  `Method::MachineFound` and empty `source_label`. `Method::MachineFound` serializes as
  `"machine-found"`, reads back via `Method::named` (unknown words still fall back to
  `sefaria-seed`), has confidence 0.4 (below both seeds and below a hand-drawn 1.0), and
  `Repaired::is_curated` returns false for it until a person confirms it or draws one.
- **Re-running is safe:** `write_findings` passes every non-machine row through unchanged.
  A machine row whose `name_of(edge)` (`from → to`) is mentioned anywhere in the reader's
  personal layer (`Repairs::says_anything_about`) is kept exactly as stored — so a
  rejection, retype, reanchor or pin survives a detector re-run even when the detector no
  longer proposes that pair. Fresh findings whose exact anchor pair a shipped/drawn edge
  already names are skipped rather than duplicated.
- **CLI:** `girsa-link-parallels <corpus> (--all | --work <slug>... | --works-file <path>)
  [--write --personal <dir>] [--shingle N --min-shingles N --min-matched N --coverage F
  --min-words N --max-words N --max-df N --neighbours N --cross-work-only]`. It prints TSV
  `from, to, matched, coverage, longest_run, shared_shingles` and a summary to stderr.

Checked end-to-end on a synthetic fixture: first `--write` wrote one
`"type":"parallel-to","method":"machine-found"` row; after adding a rejection record to
`personal/links.jsonl` and re-running `--write`, the second run reported
`written=0 kept=1 removed=0` and the row was still there (the unit test additionally
asserts `repairs.apply(rows)` still marks it rejected). `cargo test --release -p girsa-link
--lib`: **101 passed, 0 failed** (includes the new parallels tests and the machine-found
method/store tests).

## 2. UI (described, not implemented)

No UI files were touched. The existing app surfaces fit the new method with one required
display rule and no data migration:

- **Badge / label.** Every `Link` carries `Repaired.edge.method`. A row whose method is
  `MachineFound` must show a visible text badge (e.g. "machine-found" /
  "נמצא אוטומטית") and distinct styling; it must never be rendered as a shipped seed or
  as a link the reader drew. `Repaired::is_curated()` already refuses it until confirmed,
  so any place that uses `is_curated()` to mean "show as fact" stays correct.
- **Parallels lane / comparison.** `girsa-app/src/parallels.rs`'s `says_parallel` accepts
  any `EdgeType::ParallelTo` that is not rejected, so machine-found rows appear in the
  parallels lane and comparison once written. With the badge above, the reader sees they
  are proposals. `confidence()` is 0.4 until confirmed, so they sort below shipped links
  and hand-drawn ones.
- **Reader actions.** Reject, retype, reanchor a span, and pin a span all already go
  through `Repairs::judge/retype/reanchor/pin` keyed by `name_of(edge)`. A rejection hides
  the link from the lane (it stays in the line's link list, marked rejected, where it can
  be taken back). Re-running the detector preserves all four actions because
  `write_findings` keeps any machine row named in the personal layer. Confirming a machine
  row makes `is_curated()` true and confidence 1.0 without changing its method.
- **Numbers.** The CLI exposes matched/coverage/longest-run/shared-shingle counts; `Edge`
  has no score field, so the UI can show the method badge and the two-way comparison
  without a schema change. If a score tooltip is wanted later, `Finding` is the value to
  pass through; nothing was added to the row format.

## 3. Measurement setup

- **Corpus:** `~/ink-land/girsa/corpus` (read-only), 9,324 works files /
  8.86M segment rows in the whole tree; measurements below ran on named subsets, listed in
  the results.
- **Ground truth — Tanakh:** 262 verse-pair expectations in 10 blocks, built in
  `ground_truth.py` from the corpus's own segment ids. The mappings follow the corpus's
  verse division (Exodus 20 / Deuteronomy 5 fold several commandments into one verse;
  Isa 37:15 and Ps 14:6 have no separate counterpart; Jer 52's split/merged verses and
  Ezra 2 / Neh 7's merged name-list entries are excluded from the denominator where no
  one-to-one pair exists). Per-block counts: II Sam 22/Ps 18 51; Ps 14/Ps 53 6;
  I Chr 17/II Sam 7 27; Isa 36/II Kings 18 22; Isa 37/II Kings 19 37; Isa 38/II Kings 20
  10; Isa 39/II Kings 20 8; Jer 52/II Kings 25 25; Ezra 2/Neh 7 63; Ex 20/Deut 5 13.
- **Parallel-typed links the corpus already carries:** none. Across all 6,739 shard files
  there are 2,643,210 seeded rows, 26 distinct labels, and no label spelling parallel or
  parallel-to; `EdgeType::from_sefaria` never produces `ParallelTo` (it maps labels to
  CommentsOn / Quotes / Paraphrases / References only). The corpus does carry
  `quotation`, `quotation_auto*`, `allusion` and `related` labels, but those are not
  parallel-typed, so this ground-truth source contributes zero pairs.
- **Mishnah/Tosefta/Bavli sample:** 6 tractates — Berakhot, Megillah, Taanit, Makkot,
  Sukkah, Kiddushin — with Mishnah (6 works), Tosefta (Vilna, 6 works) and Bavli
  (6 tractates): 18 works, 9,950 passages. Also ran all 63 Mishnah + 94 Tosefta works
  (157 works, 11,820 passages).
  - Bavli↔Mishnah ground truth: the corpus's explicit `mishnah in talmud` edges whose both
    ends are in the six-tractate sample: 79 edges (spans expanded to segments).
  - Mishnah↔Tosefta ground truth: 21 hand-checked pairs (same law reworded or quoted,
    including pairs with different chapter:halakha numbering) in `gt_mishnah_tosefta_hand.tsv`.
- **Tool:** a Python wrapper (`measure_run.py`) runs the release binary, captures stdout
  and records wall seconds and child `ru_maxrss` (KB). Wall times were measured while other
  checkout builds were running on the machine, so they are conservative.

## 4. Results

### 4.1 Tanakh recall (default options, 39 books, 23,206 passages)

Default = shingle 2, min_shingles 2, min_matched 4, coverage 0.4, min_words 4,
max_words 600, max_df 4. Run: 2,697 findings, **1.79s wall**, **48,752 KB max RSS**.

| block | found / total | recall |
|---|---:|---:|
| II Sam 22 / Ps 18 | 39/51 | 76.5% |
| Ps 14 / Ps 53 | 6/6 | 100.0% |
| I Chr 17 / II Sam 7 | 21/27 | 77.8% |
| Isa 36 / II Kings 18 | 22/22 | 100.0% |
| Isa 37 / II Kings 19 | 36/37 | 97.3% |
| Isa 38 / II Kings 20 | 8/10 | 80.0% |
| Isa 39 / II Kings 20 | 8/8 | 100.0% |
| Jer 52 / II Kings 25 | 25/25 | 100.0% |
| Ezra 2 / Neh 7 | 50/63 | 79.4% |
| Ex 20 / Deut 5 | 11/13 | 84.6% |
| **total** | **226/262** | **86.3%** |

Misses are concentrated in: reworded verses (Ex 20:11 / Deut 5:15 give different reasons
for Shabbat; II Sam 22:2 / Ps 18:2 change ויאמר / ארחמך; Isa 38:4 / II Kings 20:4), short or
formulaic verses (II Sam 22:15, 25, 33 etc.; I Chr 17:2-3; Isa 37:5), and name lists where
spellings or numbers differ (Ezra 2 / Neh 7, 13 misses; the two misses there are aligned
number/list rows).

### 4.2 Thresholds tried (Tanakh, fixed max_df two-pass; selected grid points)

Before the max_df two-pass fix, the original defaults (coverage 0.3, max_df 50) produced
**27,877** findings and 250/262 (95.4%) recall in 3.17s / 79,324 KB. After the fix the same
settings give 21,003 findings / 93.5%. Raising the cap adds mostly stock formulas; the
chosen point is the one that removes them while keeping most ground truth.

| shingle | min_sh | min_match | coverage | max_df | findings | recall |
|---:|---:|---:|---:|---:|---:|---:|
| 2 | 2 | 4 | 0.30 | 50 | 21,003 | 93.5% |
| 2 | 2 | 5 | 0.45 | 12 | 4,671 | 86.3% |
| 2 | 2 | 6 | 0.40 | 20 | 5,893 | 77.5% |
| 3 | 2 | 6 | 0.40 | 20 | 5,712 | 75.2% |
| 2 | 2 | 8 | 0.60 | 20 | 2,247 | 59.2% |
| 2 | 2 | 4 | 0.40 | 8 | 4,690 | 90.5% |
| 2 | 2 | 4 | 0.40 | 6 | 3,789 | 88.9% |
| 2 | 2 | 4 | 0.40 | 5 | 3,287 | 87.8% |
| 2 | 2 | 4 | 0.35 | 4 | 3,001 | 86.3% |
| **2** | **2** | **4** | **0.40** | **4** | **2,697** | **86.3%** |
| 2 | 2 | 4 | 0.40 | 3 | 2,033 | 82.4% |
| 2 | 1 | 4 | 0.40 | 4 | 5,475 | 92.7% |
| 2 | 2 | 3 | 0.35 | 4 | 3,156 | 86.6% |

All runs above were on the 39 Tanakh books. Clean-machine-equivalent time for the chosen
point was 1.0-1.8s and max RSS 47-49 MB; `--min-shingles 1` roughly doubles candidate
volume and noise for a few points of recall. Shingle 3 loses short poetic parallels;
coverage >= 0.5 and min_matched >= 8 cost far more recall than they buy precision.

### 4.3 Precision — hand check

Definition used for the verdicts: **true** = the two places genuinely share wording in a
related context (a repeated verse/law, quotation, parallel account, or a reused phrase in
the same or parallel context); **false** = only a stock formula, a regnal synchronism, a
shared name/date/number, or a common idiom/argument template in unrelated topics.
Borderline items are noted in the tables.

- **Sample A (Tanakh, seed 47, 40 findings): 34 true, 6 false → 85.0%.**
- **Sample B (Tanakh, seed 123, 30 findings): 24 true, 6 false → 80.0%.**
- **Sample C (Mishnah/Tosefta/Bavli six-tractate run, seed 47, 30 findings): 24 true,
  6 false → 80.0%.**
- **All 100 checked: 82 true / 18 false → 82.0% strict precision.**

The 40-pair sample with both texts' words:

| # | from | to | words in from | words in to | verdict | note |
|---|---|---|---|---|---|---|
| 1 | i-kings/7:18#235 | ii-chronicles/4:13#65 | וַיַּ֖עַשׂ אֶת־הָעַמּוּדִ֑ים וּשְׁנֵי֩ טוּרִ֨ים סָבִ֜יב עַל־הַשְּׂבָכָ֣ה… | וְאֶת־הָרִמּוֹנִ֛ים אַרְבַּ֥ע מֵא֖וֹת לִשְׁתֵּ֣י הַשְּׂבָכ֑וֹת שְׁנַ֨יִם… | true | shared verse/law/repeated passage |
| 2 | deuteronomy/9:14#276 | numbers/14:12#516 | הֶ֤רֶף מִמֶּ֙נִּי֙ וְאַשְׁמִידֵ֔ם וְאֶמְחֶ֣ה אֶת־שְׁמָ֔ם מִתַּ֖חַת הַשּׁ… | אַכֶּ֥נּוּ בַדֶּ֖בֶר וְאוֹרִשֶׁ֑נּוּ וְאֶֽעֱשֶׂה֙ אֹֽתְךָ֔ לְגוֹי־גָּד֥ו… | true | shared verse/law/repeated passage |
| 3 | ii-kings/19:24#552 | isaiah/37:25#723 | אֲנִ֣י קַ֔רְתִּי וְשָׁתִ֖יתִי מַ֣יִם זָרִ֑ים וְאַחְרִב֙ בְּכַף־פְּעָמַ֔י… | אֲנִ֥י קַ֖רְתִּי וְשָׁתִ֣יתִי מָ֑יִם וְאַחְרִב֙ בְּכַף־פְּעָמַ֔י כֹּ֖ל י… | true | shared verse/law/repeated passage |
| 4 | leviticus/10:7#239 | leviticus/8:33#205 | וּמִפֶּ֩תַח֩ אֹ֨הֶל מוֹעֵ֜ד לֹ֤א תֵֽצְאוּ֙ פֶּן־תָּמֻ֔תוּ כִּי־שֶׁ֛מֶן מ… | וּמִפֶּ֩תַח֩ אֹ֨הֶל מוֹעֵ֜ד לֹ֤א תֵֽצְאוּ֙ שִׁבְעַ֣ת יָמִ֔ים עַ֚ד י֣וֹם … | true | shared verse/law/repeated passage |
| 5 | ii-samuel/13:12#307 | judges/19:23#538 | וַתֹּ֣אמֶר ל֗וֹ אַל־אָחִי֙ אַל־תְּעַנֵּ֔נִי כִּ֛י לֹא־יֵעָשֶׂ֥ה כֵ֖ן בְּ… | וַיֵּצֵ֣א אֲלֵיהֶ֗ם הָאִישׁ֙ בַּ֣עַל הַבַּ֔יִת וַיֹּ֣אמֶר אֲלֵהֶ֔ם אַל־א… | true | shared verse/law/repeated passage |
| 6 | leviticus/19:7#543 | leviticus/7:18#152 | וְאִ֛ם הֵאָכֹ֥ל יֵאָכֵ֖ל בַּיּ֣וֹם הַשְּׁלִישִׁ֑י פִּגּ֥וּל ה֖וּא לֹ֥א י… | וְאִ֣ם הֵאָכֹ֣ל יֵ֠אָכֵ֠ל מִבְּשַׂר־זֶ֨בַח שְׁלָמָ֜יו בַּיּ֣וֹם הַשְּׁלִ… | true | shared verse/law/repeated passage |
| 7 | i-kings/22:42#805 | ii-chronicles/20:31#424 | יְהוֹשָׁפָ֗ט בֶּן־שְׁלֹשִׁ֨ים וְחָמֵ֤שׁ שָׁנָה֙ בְּמׇלְכ֔וֹ וְעֶשְׂרִ֤ים… | וַיִּמְלֹ֥ךְ יְהוֹשָׁפָ֖ט עַל־יְהוּדָ֑ה בֶּן־שְׁלֹשִׁים֩ וְחָמֵ֨שׁ שָׁנָ… | true | shared verse/law/repeated passage |
| 8 | i-chronicles/16:14#583 | psalms/105:7#1737 | ה֚וּא יְהֹוָ֣ה אֱלֹהֵ֔ינוּ בְּכׇל־הָאָ֖רֶץ מִשְׁפָּטָֽיו׃ | ה֭וּא יְהֹוָ֣ה אֱלֹהֵ֑ינוּ בְּכׇל־הָ֝אָ֗רֶץ מִשְׁפָּטָֽיו׃ | true | shared verse/law/repeated passage |
| 9 | jeremiah/51:51#1317 | psalms/69:8#1053 | בֹּ֚שְׁנוּ כִּֽי־שָׁמַ֣עְנוּ חֶרְפָּ֔ה כִּסְּתָ֥ה כְלִמָּ֖ה פָּנֵ֑ינוּ כ… | כִּֽי־עָ֭לֶיךָ נָשָׂ֣אתִי חֶרְפָּ֑ה כִּסְּתָ֖ה כְלִמָּ֣ה פָנָֽי׃ | true | shared verse/law/repeated passage |
| 10 | ii-chronicles/18:3#351 | ii-kings/3:7#50 | וַיֹּ֜אמֶר אַחְאָ֣ב מֶלֶךְ־יִשְׂרָאֵ֗ל אֶל־יְהֽוֹשָׁפָט֙ מֶ֣לֶךְ יְהוּדָ… | וַיֵּ֡לֶךְ וַיִּשְׁלַח֩ אֶל־יְהוֹשָׁפָ֨ט מֶלֶךְ־יְהוּדָ֜ה לֵאמֹ֗ר מֶ֤לֶך… | true | shared verse/law/repeated passage |
| 11 | ii-chronicles/23:21#483 | ii-kings/11:20#316 | וַיִּשְׂמְח֥וּ כׇל־עַם־הָאָ֖רֶץ וְהָעִ֣יר שָׁקָ֑טָה וְאֶת־עֲתַלְיָ֖הוּ ה… | וַיִּשְׂמַ֥ח כׇּל־עַם־הָאָ֖רֶץ וְהָעִ֣יר שָׁקָ֑טָה וְאֶת־עֲתַלְיָ֛הוּ הֵ… | true | shared verse/law/repeated passage |
| 12 | numbers/3:36#124 | numbers/4:31#170 | וּפְקֻדַּ֣ת מִשְׁמֶ֘רֶת֮ בְּנֵ֣י מְרָרִי֒ קַרְשֵׁי֙ הַמִּשְׁכָּ֔ן וּבְרִ… | וְזֹאת֙ מִשְׁמֶ֣רֶת מַשָּׂאָ֔ם לְכׇל־עֲבֹדָתָ֖ם בְּאֹ֣הֶל מוֹעֵ֑ד קַרְשׁ… | true | shared verse/law/repeated passage |
| 13 | deuteronomy/26:8#679 | jeremiah/32:21#806 | וַיּוֹצִאֵ֤נוּ יְהֹוָה֙ מִמִּצְרַ֔יִם בְּיָ֤ד חֲזָקָה֙ וּבִזְרֹ֣עַ נְטוּ… | וַתֹּצֵ֛א אֶת־עַמְּךָ֥ אֶת־יִשְׂרָאֵ֖ל מֵאֶ֣רֶץ מִצְרָ֑יִם בְּאֹת֣וֹת וּ… | true | shared verse/law/repeated passage |
| 14 | ii-kings/15:32#424 | isaiah/7:1#129 | בִּשְׁנַ֣ת שְׁתַּ֔יִם לְפֶ֥קַח בֶּן־רְמַלְיָ֖הוּ מֶ֣לֶךְ יִשְׂרָאֵ֑ל מָל… | וַיְהִ֡י בִּימֵ֣י אָ֠חָ֠ז בֶּן־יוֹתָ֨ם בֶּן־עֻזִּיָּ֜הוּ מֶ֣לֶךְ יְהוּדָ… | FALSE | regnal synchronism formula only (names, "מלך יהודה/ישראל") |
| 15 | deuteronomy/12:16#361 | deuteronomy/15:23#447 | רַ֥ק הַדָּ֖ם לֹ֣א תֹאכֵ֑לוּ עַל־הָאָ֥רֶץ תִּשְׁפְּכֶ֖נּוּ כַּמָּֽיִם׃ | רַ֥ק אֶת־דָּמ֖וֹ לֹ֣א תֹאכֵ֑ל עַל־הָאָ֥רֶץ תִּשְׁפְּכֶ֖נּוּ כַּמָּֽיִם׃ … | true | shared verse/law/repeated passage |
| 16 | exodus/27:12#749 | exodus/38:12#1110 | וְרֹ֤חַב הֶֽחָצֵר֙ לִפְאַת־יָ֔ם קְלָעִ֖ים חֲמִשִּׁ֣ים אַמָּ֑ה עַמֻּדֵיהֶ… | וְלִפְאַת־יָ֗ם קְלָעִים֙ חֲמִשִּׁ֣ים בָּֽאַמָּ֔ה עַמּוּדֵיהֶ֣ם עֲשָׂרָ֔ה… | true | shared verse/law/repeated passage |
| 17 | amos/1:10#10 | amos/1:14#14 | וְשִׁלַּ֥חְתִּי אֵ֖שׁ בְּח֣וֹמַת צֹ֑ר וְאָכְלָ֖ה אַרְמְנוֹתֶֽיהָ׃ {פ} | וְהִצַּ֤תִּי אֵשׁ֙ בְּחוֹמַ֣ת רַבָּ֔ה וְאָכְלָ֖ה אַרְמְנוֹתֶ֑יהָ בִּתְרו… | FALSE | stock oracle formula "ושלחתי אש בחומת… ואכלה ארמנותיה" |
| 18 | i-chronicles/16:8#577 | isaiah/12:4#250 | הוֹד֤וּ לַֽיהֹוָה֙ קִרְא֣וּ בִשְׁמ֔וֹ הוֹדִ֥יעוּ בָעַמִּ֖ים עֲלִילֹתָֽיו… | וַאֲמַרְתֶּ֞ם בַּיּ֣וֹם הַה֗וּא הוֹד֤וּ לַֽיהֹוָה֙ קִרְא֣וּ בִשְׁמ֔וֹ הו… | true | shared verse/law/repeated passage |
| 19 | jeremiah/10:13#268 | psalms/135:7#2307 | לְק֨וֹל תִּתּ֜וֹ הֲמ֥וֹן מַ֙יִם֙ בַּשָּׁמַ֔יִם וַיַּעֲלֶ֥ה נְשִׂאִ֖ים מִ… | מַעֲלֶ֣ה נְשִׂאִים֮ מִקְצֵ֢ה הָ֫אָ֥רֶץ בְּרָקִ֣ים לַמָּטָ֣ר עָשָׂ֑ה מֽוֹ… | true | shared verse/law/repeated passage |
| 20 | judges/13:16#391 | judges/13:21#396 | וַיֹּ֩אמֶר֩ מַלְאַ֨ךְ יְהֹוָ֜ה אֶל־מָנ֗וֹחַ אִם־תַּעְצְרֵ֙נִי֙ לֹא־אֹכַ֣… | וְלֹא־יָ֤סַף עוֹד֙ מַלְאַ֣ךְ יְהֹוָ֔ה לְהֵרָאֹ֖ה אֶל־מָנ֣וֹחַ וְאֶל־אִשׁ… | true | shared verse/law/repeated passage |
| 21 | daniel/3:12#82 | daniel/3:18#88 | אִיתַ֞י גֻּבְרִ֣ין יְהוּדָאיִ֗ן דִּֽי־מַנִּ֤יתָ יָתְהוֹן֙ עַל־עֲבִידַת֙ … | וְהֵ֣ן לָ֔א יְדִ֥יעַ לֶהֱוֵא־לָ֖ךְ מַלְכָּ֑א דִּ֤י (לאלהיך) [לֵֽאלָהָךְ֙… | true | shared verse/law/repeated passage |
| 22 | i-kings/12:2#436 | ii-chronicles/10:2#203 | וַיְהִ֞י כִּשְׁמֹ֣עַ ׀ יָרׇבְעָ֣ם בֶּן־נְבָ֗ט וְהוּא֙ עוֹדֶ֣נּוּ בְמִצְר… | וַיְהִ֞י כִּשְׁמֹ֨עַ יָרׇבְעָ֤ם בֶּן־נְבָט֙ וְה֣וּא בְמִצְרַ֔יִם אֲשֶׁ֣ר… | true | shared verse/law/repeated passage |
| 23 | leviticus/18:13#519 | leviticus/20:19#592 | עֶרְוַ֥ת אֲחֽוֹת־אִמְּךָ֖ לֹ֣א תְגַלֵּ֑ה כִּֽי־שְׁאֵ֥ר אִמְּךָ֖ הִֽוא׃ {… | וְעֶרְוַ֨ת אֲח֧וֹת אִמְּךָ֛ וַאֲח֥וֹת אָבִ֖יךָ לֹ֣א תְגַלֵּ֑ה כִּ֧י אֶת־… | true | shared verse/law/repeated passage |
| 24 | ii-kings/19:14#542 | isaiah/37:14#712 | וַיִּקַּ֨ח חִזְקִיָּ֧הוּ אֶת־הַסְּפָרִ֛ים מִיַּ֥ד הַמַּלְאָכִ֖ים וַיִּקְ… | וַיִּקַּ֨ח חִזְקִיָּ֧הוּ אֶת־הַסְּפָרִ֛ים מִיַּ֥ד הַמַּלְאָכִ֖ים וַיִּקְ… | true | shared verse/law/repeated passage |
| 25 | genesis/41:23#1219 | genesis/41:6#1202 | וְהִנֵּה֙ שֶׁ֣בַע שִׁבֳּלִ֔ים צְנֻמ֥וֹת דַּקּ֖וֹת שְׁדֻפ֣וֹת קָדִ֑ים צֹמ… | וְהִנֵּה֙ שֶׁ֣בַע שִׁבֳּלִ֔ים דַּקּ֖וֹת וּשְׁדוּפֹ֣ת קָדִ֑ים צֹמְח֖וֹת א… | true | shared verse/law/repeated passage |
| 26 | habakkuk/2:13#30 | jeremiah/51:58#1324 | הֲל֣וֹא הִנֵּ֔ה מֵאֵ֖ת יְהֹוָ֣ה צְבָא֑וֹת וְיִֽיגְע֤וּ עַמִּים֙ בְּדֵי־א… | כֹּֽה־אָמַ֞ר יְהֹוָ֣ה צְבָא֗וֹת חֹ֠מ֠וֹת בָּבֶ֤ל הָרְחָבָה֙ עַרְעֵ֣ר תִּ… | true | shared verse/law/repeated passage |
| 27 | job/38:18#942 | job/38:4#928 | הִ֭תְבֹּנַנְתָּ עַד־רַחֲבֵי־אָ֑רֶץ הַ֝גֵּ֗ד אִם־יָדַ֥עְתָּ כֻלָּֽהּ׃ | אֵיפֹ֣ה הָ֭יִיתָ בְּיׇסְדִי־אָ֑רֶץ הַ֝גֵּ֗ד אִם־יָדַ֥עְתָּ בִינָֽה׃ | FALSE | only "הגד אם ידעת" + "ארץ", different questions |
| 28 | jeremiah/7:23#196 | leviticus/26:12#791 | כִּ֣י אִֽם־אֶת־הַדָּבָ֣ר הַ֠זֶּ֠ה צִוִּ֨יתִי אוֹתָ֤ם לֵאמֹר֙ שִׁמְע֣וּ ב… | וְהִתְהַלַּכְתִּי֙ בְּת֣וֹכְכֶ֔ם וְהָיִ֥יתִי לָכֶ֖ם לֵֽאלֹהִ֑ים וְאַתֶּ֖… | true | shared verse/law/repeated passage |
| 29 | i-kings/8:15#283 | ii-chronicles/6:4#92 | וַיֹּ֗אמֶר בָּר֤וּךְ יְהֹוָה֙ אֱלֹהֵ֣י יִשְׂרָאֵ֔ל אֲשֶׁר֙ דִּבֶּ֣ר בְּפ… | וַיֹּ֗אמֶר בָּר֤וּךְ יְהֹוָה֙ אֱלֹהֵ֣י יִשְׂרָאֵ֔ל אֲשֶׁר֙ דִּבֶּ֣ר בְּפ… | true | shared verse/law/repeated passage |
| 30 | ii-kings/24:20#689 | jeremiah/52:3#1333 | כִּ֣י ׀ עַל־אַ֣ף יְהֹוָ֗ה הָיְתָ֤ה בִירוּשָׁלַ֙͏ִם֙ וּבִ֣יהוּדָ֔ה עַד־הִ… | כִּ֣י ׀ עַל־אַ֣ף יְהֹוָ֗ה הָֽיְתָה֙ בִּירוּשָׁלַ֣͏ִם וִֽיהוּדָ֔ה עַד־הִש… | true | shared verse/law/repeated passage |
| 31 | i-chronicles/10:1#408 | i-samuel/31:1#799 | וּפְלִשְׁתִּ֖ים נִלְחֲמ֣וּ בְיִשְׂרָאֵ֑ל וַיָּ֤נׇס אִֽישׁ־יִשְׂרָאֵל֙ מִ… | וּפְלִשְׁתִּ֖ים נִלְחָמִ֣ים בְּיִשְׂרָאֵ֑ל וַיָּנֻ֜סוּ אַנְשֵׁ֤י יִשְׂרָ… | true | shared verse/law/repeated passage |
| 32 | deuteronomy/17:13#482 | deuteronomy/19:20#531 | וְכׇל־הָעָ֖ם יִשְׁמְע֣וּ וְיִרָ֑אוּ וְלֹ֥א יְזִיד֖וּן עֽוֹד׃ {ס} | וְהַנִּשְׁאָרִ֖ים יִשְׁמְע֣וּ וְיִרָ֑אוּ וְלֹֽא־יֹסִ֨פוּ לַעֲשׂ֜וֹת ע֗וֹ… | FALSE | stock legal deterrence formula "ישמעו ויראו ולא… עוד" |
| 33 | leviticus/14:25#391 | leviticus/14:28#394 | וְשָׁחַט֮ אֶת־כֶּ֣בֶשׂ הָֽאָשָׁם֒ וְלָקַ֤ח הַכֹּהֵן֙ מִדַּ֣ם הָֽאָשָׁ֔ם … | וְנָתַ֨ן הַכֹּהֵ֜ן מִן־הַשֶּׁ֣מֶן ׀ אֲשֶׁ֣ר עַל־כַּפּ֗וֹ עַל־תְּנ֞וּךְ א… | true | shared verse/law/repeated passage |
| 34 | i-kings/9:3#337 | ii-chronicles/7:16#146 | וַיֹּ֨אמֶר יְהֹוָ֜ה אֵלָ֗יו שָׁ֠מַ֠עְתִּי אֶת־תְּפִלָּתְךָ֣ וְאֶת־תְּחִנ… | וְעַתָּ֗ה בָּחַ֤רְתִּי וְהִקְדַּ֙שְׁתִּי֙ אֶת־הַבַּ֣יִת הַזֶּ֔ה לִֽהְיוֹ… | true | shared verse/law/repeated passage |
| 35 | i-kings/7:39#256 | ii-chronicles/4:10#62 | וַיִּתֵּן֙ אֶת־הַמְּכֹנ֔וֹת חָמֵ֞שׁ עַל־כֶּ֤תֶף הַבַּ֙יִת֙ מִיָּמִ֔ין וְ… | וְאֶת־הַיָּ֗ם נָתַ֞ן מִכֶּ֧תֶף הַיְמָנִ֛ית קֵ֖דְמָה מִמּ֥וּל נֶֽגְבָּה׃ | true | shared verse/law/repeated passage |
| 36 | numbers/22:35#806 | numbers/22:39#810 | וַיֹּ֩אמֶר֩ מַלְאַ֨ךְ יְהֹוָ֜ה אֶל־בִּלְעָ֗ם לֵ֚ךְ עִם־הָ֣אֲנָשִׁ֔ים וְא… | וַיֵּ֥לֶךְ בִּלְעָ֖ם עִם־בָּלָ֑ק וַיָּבֹ֖אוּ קִרְיַ֥ת חֻצֽוֹת׃ | FALSE | consecutive verses sharing "וילך בלעם עם…" |
| 37 | i-kings/22:33#796 | ii-chronicles/18:32#380 | וַיְהִ֗י כִּרְאוֹת֙ שָׂרֵ֣י הָרֶ֔כֶב כִּי־לֹא־מֶ֥לֶךְ יִשְׂרָאֵ֖ל ה֑וּא … | וַיְהִ֗י כִּרְאוֹת֙ שָׂרֵ֣י הָרֶ֔כֶב כִּ֥י לֹֽא־הָיָ֖ה מֶ֣לֶךְ יִשְׂרָאֵ… | true | shared verse/law/repeated passage |
| 38 | leviticus/13:52#359 | leviticus/13:59#366 | וְשָׂרַ֨ף אֶת־הַבֶּ֜גֶד א֥וֹ אֶֽת־הַשְּׁתִ֣י ׀ א֣וֹ אֶת־הָעֵ֗רֶב בַּצֶּ֙… | זֹ֠את תּוֹרַ֨ת נֶֽגַע־צָרַ֜עַת בֶּ֥גֶד הַצֶּ֣מֶר ׀ א֣וֹ הַפִּשְׁתִּ֗ים א… | true | shared verse/law/repeated passage |
| 39 | leviticus/24:15#716 | leviticus/9:3#211 | וְאֶל־בְּנֵ֥י יִשְׂרָאֵ֖ל תְּדַבֵּ֣ר לֵאמֹ֑ר אִ֥ישׁ אִ֛ישׁ כִּֽי־יְקַלֵּ… | וְאֶל־בְּנֵ֥י יִשְׂרָאֵ֖ל תְּדַבֵּ֣ר לֵאמֹ֑ר קְח֤וּ שְׂעִיר־עִזִּים֙ לְח… | FALSE | stock speech formula "ואל בני ישראל תדבר לאמר" |
| 40 | genesis/10:15#250 | i-chronicles/1:13#13 | וּכְנַ֗עַן יָלַ֛ד אֶת־צִידֹ֥ן בְּכֹר֖וֹ וְאֶת־חֵֽת׃ | וּכְנַ֗עַן יָלַ֛ד אֶת־צִיד֥וֹן בְּכֹר֖וֹ וְאֶת־חֵֽת׃ | true | shared verse/law/repeated passage |


Additional Tanakh check (sample B, 30 pairs; false entries are the formula/name-only ones):

| # | from | to | verdict | note |
|---|---|---|---|---|
| 1 | deuteronomy/3:10#93 | deuteronomy/3:13#96 | FALSE | geographic name list |
| 2 | i-chronicles/17:23#635 | ii-samuel/7:25#183 | true |  |
| 3 | exodus/25:20#680 | exodus/37:9#1078 | true |  |
| 4 | ii-chronicles/34:25#764 | ii-kings/22:17#629 | true |  |
| 5 | i-chronicles/17:17#629 | ii-samuel/7:19#177 | true |  |
| 6 | exodus/28:26#784 | exodus/39:19#1148 | true |  |
| 7 | deuteronomy/22:1#576 | deuteronomy/22:4#579 | true |  |
| 8 | i-samuel/19:19#513 | i-samuel/20:1#519 | FALSE | consecutive narrative sharing place name |
| 9 | joshua/18:1#443 | joshua/22:12#587 | FALSE | stock assembly formula "ויקהלו כל עדת…" |
| 10 | leviticus/14:51#417 | leviticus/14:6#372 | true |  |
| 11 | i-kings/1:20#20 | i-kings/1:27#27 | true |  |
| 12 | i-kings/22:27#790 | ii-chronicles/18:26#374 | true |  |
| 13 | deuteronomy/34:4#948 | exodus/33:1#939 | true |  |
| 14 | ezekiel/28:12#705 | ezekiel/32:2#786 | FALSE | lament intro formula |
| 15 | exodus/39:13#1142 | ezekiel/28:13#706 | true |  |
| 16 | i-kings/22:15#778 | ii-chronicles/18:14#362 | true |  |
| 17 | leviticus/14:25#391 | leviticus/14:28#394 | true |  |
| 18 | i-kings/20:1#692 | ii-kings/6:24#165 | true |  |
| 19 | i-chronicles/11:11#432 | ii-samuel/23:18#649 | true |  |
| 20 | ezekiel/33:7#823 | ezekiel/3:17#55 | true |  |
| 21 | amos/1:2#2 | joel/4:16#68 | true |  |
| 22 | ii-kings/20:1#566 | isaiah/38:1#737 | true |  |
| 23 | exodus/25:23#683 | exodus/37:1#1070 | FALSE | table vs ark, shares dimension formula |
| 24 | numbers/18:6#659 | numbers/3:12#100 | true |  |
| 25 | i-samuel/17:26#432 | i-samuel/17:36#442 | true |  |
| 26 | esther/6:11#102 | esther/6:7#98 | true |  |
| 27 | daniel/2:25#46 | daniel/5:13#150 | FALSE | Aramaic court formula "מן בני גלותא די יהוד" |
| 28 | i-kings/12:2#436 | ii-chronicles/10:2#203 | true |  |
| 29 | ii-kings/25:3#692 | jeremiah/52:6#1336 | true |  |
| 30 | exodus/27:11#748 | exodus/38:10#1108 | true |  |


Mishnah/Tosefta/Bavli sample with words:

| # | from | to | words in from | words in to | verdict | note |
|---|---|---|---|---|---|---|
| 1 | bavli/kiddushin/69a:3#1986 | mishnah-kiddushin/3:13#33 | מַתְנִי׳ רַבִּי טַרְפוֹן אוֹמֵר: יְכוֹלִין מַמְזֵרִין לִיטָּהֵר. כֵּיצַד… | רַבִּי טַרְפוֹן אוֹמֵר, יְכוֹלִין מַמְזֵרִים לִטַּהֵר. כֵּיצַד. מַמְזֵר … | true | Bavli quotes Mishnah/Tosefta or repeats a sugya |
| 2 | bavli/berakhot/23a:5#1034 | bavli/berakhot/51b:8#2186 | אָמַר רַבִּי שְׁמוּאֵל בַּר נַחְמָנִי אָמַר רַבִּי יוֹנָתָן: הַנִּצְרָךְ… | אָמַר רַב אַסִּי: אֵין מַסִּיחִין עַל כּוֹס שֶׁל בְּרָכָה. וְאָמַר רַב א… | FALSE | shared quoted verse/idiom in different topic |
| 3 | bavli/makkot/5a:16#95 | bavli/makkot/5a:19#98 | סֵיפָא, ״מַה שֶּׁאֵין כֵּן בִּגְמַר דִּין״, אִיצְטְרִיכָא לֵיהּ: בָּאוּ … | בָּאוּ שְׁנַיִם וְאָמְרוּ ״בְּחַד בְּשַׁבְּתָא גָּנַב וְטָבַח וּמָכַר וְ… | true | Bavli quotes Mishnah/Tosefta or repeats a sugya |
| 4 | bavli/sukkah/23a:7#564 | bavli/sukkah/24a:2#575 | עֲשָׂאָהּ לִבְהֵמָה דּוֹפֶן לְסוּכָּה — רַבִּי מֵאִיר פּוֹסֵל וְרַבִּי י… | אֵיפוֹךְ: רַבִּי מֵאִיר חָיֵישׁ לְמִיתָה, וְרַבִּי יְהוּדָה לָא חָיֵישׁ … | true | Bavli quotes Mishnah/Tosefta or repeats a sugya |
| 5 | bavli/megillah/18b:7#686 | bavli/sukkah/36a:1#886 | מֵיתִיבִי: הָיוּ בָּהּ אוֹתִיּוֹת מְטוּשְׁטָשׁוֹת אוֹ מְקוֹרָעוֹת, אִם ר… | הָא בְּכוּלַּהּ, הָא בְּמִקְצָתַהּ. | FALSE | stock phrase "הא בכולה הא במקצתה" in unrelated topics |
| 6 | bavli/sukkah/32a:2#766 | bavli/taanit/29b:8#852 | עָקוֹם דּוֹמֶה לְמַגָּל, אָמַר רָבָא: לָא אֲמַרַן אֶלָּא לְפָנָיו, אֲבָל… | אָמַר רַב: לֹא שָׁנוּ אֶלָּא לְפָנָיו, אֲבָל לְאַחֲרָיו — מוּתָּר. וּשְׁ… | FALSE | stock argument phrase "לא אמרו אלא לפניו אבל לאחריו" |
| 7 | bavli/kiddushin/65a:19#1881 | mishnah-kiddushin/3:10#30 | אֵיתִיבֵיהּ רָבָא לְרַב נַחְמָן: הָאוֹמֵר לְאִשָּׁה ״קִדַּשְׁתִּיךְ״ וְה… | הָאוֹמֵר לְאִשָּׁה, קִדַּשְׁתִּיךְ, וְהִיא אוֹמֶרֶת לֹא קִדַּשְׁתָּנִי, … | true | Bavli quotes Mishnah/Tosefta or repeats a sugya |
| 8 | bavli/kiddushin/29a:11#835 | bavli/kiddushin/29b:8#851 | ״לְמוּלוֹ״ מְנָלַן? דִּכְתִיב: ״וַיָּמׇל אַבְרָהָם אֶת יִצְחָק בְּנוֹ״. … | לְלַמְּדוֹ תּוֹרָה. מְנָלַן? דִּכְתִיב: ״וְלִמַּדְתֶּם אֹתָם אֶת בְּנֵיכ… | FALSE | same argument template with different verse |
| 9 | bavli/megillah/5b:14#154 | bavli/megillah/5b:5#145 | גּוּפָא: חִזְקִיָּה קָרֵי בִּטְבֶרְיָא בְּאַרְבֵּיסַר וּבַחֲמֵיסַר, מְסַ… | וּמִי פְּשִׁיטָא לֵיהּ דִּטְבֶרְיָא מוּקֶּפֶת חוֹמָה מִימוֹת יְהוֹשֻׁעַ … | true | Bavli quotes Mishnah/Tosefta or repeats a sugya |
| 10 | bavli/makkot/11b:7#316 | mishnah-makkot/2:7#17 | וְאֵינוֹ יוֹצֵא לֹא לְעֵדוּת מִצְוָה, וְלֹא לְעֵדוּת מָמוֹן, וְלֹא לְעֵד… | נִגְמַר דִּינוֹ בְלֹא כֹהֵן גָּדוֹל, הַהוֹרֵג כֹּהֵן גָּדוֹל, וְכֹהֵן גּ… | true | Bavli quotes Mishnah/Tosefta or repeats a sugya |
| 11 | bavli/makkot/13b:16#386 | bavli/makkot/13b:9#379 | קַבְּלַהּ מִינֵּיהּ רַבִּי שְׁמוּאֵל בַּר רַב יִצְחָק: ״כְּדֵי רִשְׁעָתו… | וְרַבִּי עֲקִיבָא מַאי טַעְמָא? ״כְּדֵי רִשְׁעָתוֹ״ – מִשּׁוּם רִשְׁעָה … | true | Bavli quotes Mishnah/Tosefta or repeats a sugya |
| 12 | bavli/sukkah/9b:1#223 | mishnah-sukkah/1:2#2 | מַתְנִי׳ הָעוֹשֶׂה סוּכָּתוֹ תַּחַת הָאִילָן — כְּאִילּוּ עֲשָׂאָהּ בְּת… | הָעוֹשֶׂה סֻכָּתוֹ תַחַת הָאִילָן, כְּאִלּוּ עֲשָׂאָהּ בְּתוֹךְ הַבָּיִת… | true | Bavli quotes Mishnah/Tosefta or repeats a sugya |
| 13 | bavli/berakhot/16b:1#788 | bavli/sukkah/25a:8#607 | אִי הָכִי מַאי אִירְיָא הַכּוֹנֵס אֶת הַבְּתוּלָה? אֲפִילּוּ כּוֹנֵס אֶת… | אִי הָכִי, אֲפִילּוּ כּוֹנֵס אֶת הָאַלְמָנָה נָמֵי? כּוֹנֵס אֶת הַבְּתוּ… | true | Bavli quotes Mishnah/Tosefta or repeats a sugya |
| 14 | bavli/makkot/23b:3#656 | mishnah-makkot/3:16#34 | רַבִּי חֲנַנְיָא בֶּן עֲקַשְׁיָא אוֹמֵר: רָצָה הַקָּדוֹשׁ בָּרוּךְ הוּא … | רַבִּי חֲנַנְיָא בֶּן עֲקַשְׁיָא אוֹמֵר, רָצָה הַקָּדוֹשׁ בָּרוּךְ הוּא … | true | Bavli quotes Mishnah/Tosefta or repeats a sugya |
| 15 | bavli/taanit/26a:5#739 | mishnah-taanit/4:2#28 | הִתְקִינוּ נְבִיאִים הָרִאשׁוֹנִים עֶשְׂרִים וְאַרְבָּעָה מִשְׁמָרוֹת, ע… | אֵלּוּ הֵן מַעֲמָדוֹת, לְפִי שֶׁנֶּאֱמַר (במדבר כח), צַו אֶת בְּנֵי יִשׂ… | true | Bavli quotes Mishnah/Tosefta or repeats a sugya |
| 16 | bavli/berakhot/13a:7#603 | tosefta-berakhot/1:14#14 | בַּתְּחִלָּה נַעֲשֵׂית שָׂרַי לְאוּמָּתָהּ, וּלְבַסּוֹף נַעֲשֵׂית שָׂרָה… | כיוצא בו (בראשית יז) שרי אשתך לא תקרא את שמה שרי כי שרה שמה בתחלה היא שר… | true | Bavli quotes Mishnah/Tosefta or repeats a sugya |
| 17 | bavli/berakhot/33b:13#1546 | bavli/sukkah/45a:1#1074 | דְּאָמַר רַחֲבָא אָמַר רַבִּי יְהוּדָה: הַר הַבַּיִת סְטָיו כָּפוּל הָיָ… | וְכִי לְיַיבְּשָׁן הוּא צָרִיךְ? אֶלָּא אֵימָא: עַל גַּב הָאִיצְטְבָא. א… | true | Bavli quotes Mishnah/Tosefta or repeats a sugya |
| 18 | bavli/berakhot/10a:21#438 | bavli/megillah/14a:19#508 | רַב שִׁימִי בַּר עוּקְבָא וְאָמְרִי לַהּ מָר עוּקְבָא, הֲוָה שְׁכִיחַ קַ… | ״אֵין קָדוֹשׁ כַּה׳ כִּי אֵין בִּלְתֶּךָ״, אָמַר רַב יְהוּדָה בַּר מְנַש… | FALSE | reused aggadic phrasing |
| 19 | bavli/kiddushin/32a:15#943 | bavli/kiddushin/32b:4#948 | אָמַר רַב יִצְחָק בַּר שֵׁילָא אָמַר רַב מַתְנָה אָמַר רַב חִסְדָּא: הָא… | אָמַר רַב אָשֵׁי: אֲפִילּוּ לְמַאן דְּאָמַר: הָרַב שֶׁמָּחַל עַל כְּבוֹד… | true | Bavli quotes Mishnah/Tosefta or repeats a sugya |
| 20 | bavli/megillah/27a:10#995 | tosefta-megillah/3:12#37 | תָּא שְׁמַע: מַנִּיחִין סֵפֶר תּוֹרָה עַל גַּבֵּי תּוֹרָה, וְתוֹרָה עַל … | [מכרכין תורה במטפחות תורה וחומשין במטפחות חומשין תורה וחומשים במטפחות נב… | true | Bavli quotes Mishnah/Tosefta or repeats a sugya |
| 21 | bavli/sukkah/19b:7#485 | mishnah-sukkah/1:11#11 | אֲמַר לֵיהּ: מַתְנִיתִין יְחִידָאָה הִיא. דְּתַנְיָא: הָעוֹשֶׂה סוּכָּתו… | הָעוֹשֶׂה סֻכָּתוֹ כְּמִין צְרִיף, אוֹ שֶׁסְּמָכָהּ לְכֹתֶל, רַבִּי אֱלִ… | true | Bavli quotes Mishnah/Tosefta or repeats a sugya |
| 22 | bavli/berakhot/11a:6#496 | bavli/sukkah/25a:6#605 | אָמַר רַב פָּפָּא: כִּי דֶרֶךְ. מָה דֶּרֶךְ רְשׁוּת, אַף כֹּל רְשׁוּת. | מַאי מַשְׁמַע? אָמַר רַב הוּנָא: כְּדֶרֶךְ. מָה דֶּרֶךְ רְשׁוּת, אַף כֹּ… | FALSE | stock derasha phrase "מה דרך רשות אף כל רשות" |
| 23 | bavli/kiddushin/57b:6#1631 | bavli/taanit/17a:12#459 | בִּשְׂעַר נָזִיר. מְנָלַן? דְּאָמַר קְרָא ״קָדֹשׁ יִהְיֶה גַּדֵּל פֶּרַע… | כֹּהֵן הֶדְיוֹט אַחַת לִשְׁלשִׁים יוֹם — מְנָלַן? אָתְיָא ״פֶּרַע״ ״פֶּר… | true | Bavli quotes Mishnah/Tosefta or repeats a sugya |
| 24 | bavli/sukkah/31a:16#747 | bavli/sukkah/36b:9#904 | לָא, דְּהָא אָמַר רָבָא: אֲפִילּוּ בְּסִיב, וַאֲפִילּוּ בְּעִיקָּרָא דְּ… | גְּמָ׳ אָמַר רָבָא: אֲפִילּוּ בְּסִיב, אֲפִילּוּ בְּעִיקָּרָא דְּדִיקְלָ… | true | Bavli quotes Mishnah/Tosefta or repeats a sugya |
| 25 | bavli/makkot/4a:12#67 | mishnah-makkot/1:3#3 | ״מְעִידִין אָנוּ בְּאִישׁ פְּלוֹנִי שֶׁהוּא חַיָּיב מַלְקוֹת אַרְבָּעִים… | מְעִידִין אָנוּ בְאִישׁ פְּלוֹנִי שֶׁהוּא חַיָּב מַלְקוּת אַרְבָּעִים, ו… | true | Bavli quotes Mishnah/Tosefta or repeats a sugya |
| 26 | bavli/kiddushin/18b:1#513 | bavli/kiddushin/18b:4#516 | כֵּיוָן שֶׁפֵּירַשׂ טַלִּיתוֹ עָלֶיהָ, שׁוּב אֵין רַשַּׁאי לְמוֹכְרָהּ, … | תָּא שְׁמַע: ״בְּבִגְדוֹ בָּהּ״ – כֵּיוָן שֶׁפֵּירַשׂ טַלִּיתוֹ עָלֶיהָ … | true | Bavli quotes Mishnah/Tosefta or repeats a sugya |
| 27 | bavli/kiddushin/20b:21#597 | bavli/kiddushin/21a:4#602 | מָה לְמוֹכֵר שְׂדֵה אֲחוּזָּה, שֶׁכֵּן הוֹרַע כֹּחוֹ לִיגָּאֵל מִיָּד, ת… | אֲמַר לֵיהּ רַב אַחָא בְּרֵיהּ דְּרָבָא לְרַב אָשֵׁי: אִיכָּא לְמִיפְרַך… | true | Bavli quotes Mishnah/Tosefta or repeats a sugya |
| 28 | bavli/megillah/9b:7#313 | mishnah-megillah/1:9#9 | אֵין בֵּין כֹּהֵן מְשַׁמֵּשׁ לְכֹהֵן שֶׁעָבַר אֶלָּא פַּר יוֹם הַכִּפּוּ… | אֵין בֵּין כֹּהֵן מָשׁוּחַ בְּשֶׁמֶן הַמִּשְׁחָה לִמְרֻבֶּה בְגָדִים אֶל… | true | Bavli quotes Mishnah/Tosefta or repeats a sugya |
| 29 | bavli/megillah/6b:13#190 | tosefta-megillah/1:7#7 | מַתְנִי׳ קָרְאוּ אֶת הַמְּגִילָּה בַּאֲדָר הָרִאשׁוֹן וְנִתְעַבְּרָה הַש… | קראו את המגילה באדר הראשון ונתעברה [שנה צריכין לקרותה] באדר השני שכל מצו… | true | Bavli quotes Mishnah/Tosefta or repeats a sugya |
| 30 | bavli/kiddushin/74a:11#2149 | tosefta-kiddushin/5:1#45 | רַבִּי אֱלִיעֶזֶר אוֹמֵר: וַדָּאָן בְּוַדָּאָן – מוּתָּר, וַדָּאָן בִּסְ… | גירי וחרורי ממזרי ונתיני שתוקי ואסופי וכל האסורין לבא בקהל מותרים לבא זה… | true | Bavli quotes Mishnah/Tosefta or repeats a sugya |


### 4.4 Mishnah / Tosefta / Bavli sample results

| run | works | passages | findings | wall | max RSS | notes |
|---|---:|---:|---:|---:|---:|---|
| Tanakh 39 books | 39 | 23,206 | 2,697 | 1.79s | 48,752 KB | 226/262 GT (86.3%) |
| 6-tractate MTBav sample | 18 | 9,950 | 2,851 | 1.46s | 41,036 KB | Mishnah-in-Talmud 79/79 (100%); hand Mishnah-Tosefta 15/21 (71.4%) |
| all Mishnah + Tosefta | 157 | 11,820 | 6,843 | 4.75s | 72,444 KB | hand Mishnah-Tosefta 17/21 (81.0%) |

- **Bavli↔Mishnah recall is 100% (79/79)** on the explicit `mishnah in talmud` edges in
  the six-tractate sample — including span edges expanded to the exact matching segments —
  because those are near-verbatim quotations, exactly what word overlap is good at.
  The whole corpus carries 1,108 such edges.
- **Mishnah↔Tosefta is 15/21 (71.4%) in the mixed six-tractate run and 17/21 (81.0%) when
  only Mishnah+Tosefta is loaded.** The difference is the global `max_df=4` cap: Bavli's
  many occurrences of a Mishnah phrase push a shingle over the cap and drop it from the
  Mishnah/Tosefta pair too. The remaining misses are paraphrases (Mishnah Berakhot 1:1 vs
  Tosefta Berakhot 1:1 has matched=13/45 = 0.289 coverage; Kiddushin 1:1 0.333; Sukkah 1:1
  0.245 — all below the 0.4 coverage threshold; at coverage 0.25 those reworded openings
  come back at the cost of many more false positives).
- The corpus's 268 Mishnah↔Tosefta seeded links in the sample are mostly topical
  cross-references (`related` 166, blank 40, `mesorat hashas` 62); the detector finds
  53.2% of the `mesorat hashas` links, 7.8% of `related` and 5.0% of blanks. That is
  expected: those links are citations, not word parallels.

## 5. Where it fails, plainly

1. **Paraphrase / reworded parallels.** Different words for the same idea score near
   zero: Deut 5:15's Shabbat rationale vs Ex 20:11 (only the opening formula overlaps),
   II Sam 22:2 vs Ps 18:2 (ארחמך vs ויאמר), Isa 38:4 vs II Kings 20:4, and the
   Mishnah-Tosefta openings above. The detector only compares words; a semantic
   paraphrase is invisible unless enough exact words remain.
2. **Short quotes.** With `min_words=4` and `min_matched=4`, a two- or three-word quote
   cannot pass; the unit test `a_short_quote_below_the_floor_is_not_found` ("שמע ישראל")
   records this by design. Short verses also fall out via `min_words` or coverage.
3. **Stock phrases.** Before the fix, max_df capped posting-list growth but kept pair
   evidence from the first max_df occurrences; a repeated royal-summary formula could
   generate hundreds of pairs. The two-pass fix drops all occurrences of a shingle over
   the cap. With max_df 4 most formulas are gone, but remaining false positives are
   precisely those whose shingles individually stay under the cap: regnal synchronisms,
   "בן עשרים וחמש שנה במלכו…", date formulas (Haggai/Zechariah), Amos oracle formulas,
   repeated legal/narrative formulas ("ויאמרו אל בני ישראל תדבר לאמר", "ויקהלו כל עדת…"),
   and shared names in genealogies or lists. Raising max_df brings these back; the report
   grid shows the trade-off.
4. **Same-work repetitions.** Long repeated passages (Numbers 7's identical offering
   formulas, the tabernacle accounts in Ex 25-39) are found as true text repeats. Whether
   a reader wants a link between every copy is a judgment the UI's reject action leaves to
   the reader; `neighbours=2` only suppresses immediately adjacent passages.
5. **Global document-frequency cap is corpus-dependent.** A shingle frequent in Bavli can
   suppress a Mishnah-Tosefta link (15/21 vs 17/21 above); conversely running a smaller
   subset can recover pairs that the whole tree drops. The cap is a corpus-wide knob, not
   a per-pair statistic.
6. **Not attempted:** no semantic embeddings, no language model, no cross-language
   matching, no network, no downloaded models. The module's tests and the measurements
   above are the whole method.

## 6. What was run and what was not

- Ran: `cargo build --release -p girsa-link --bin girsa-link-parallels`; `cargo test
  --release -p girsa-link --lib` (101 passed); the detector over 39 Tanakh books, the
  6-tractate Mishnah/Tosefta/Bavli sample, and all Mishnah+Tosefta works; scoring against
  the 262-pair Tanakh ground truth and the 79 `mishnah in talmud` edges; the CLI `--write`
  round trip on a synthetic fixture with a rejection record.
- Did not run: the whole 8.86M-segment corpus in one process (it would not fit comfortably
  in this machine's memory and was not needed to answer the recall/precision question);
  clippy on the whole workspace (only the crate's release build and unit tests were run;
  the crate compiled with no warnings); no UI change was made, as instructed.
