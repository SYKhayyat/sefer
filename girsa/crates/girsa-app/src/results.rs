//! How a page of search results is arranged for the window.
//!
//! Three decisions used to live in `app/src/search.ts` — which reading surface
//! comes first (F11), how the hits group by sefer (F1), and which seforim a
//! result set holds for *save these results as a folder* (F5). They are
//! decisions about the answer and not about drawing it, so they are made here
//! and the window applies the order it is given.
//!
//! Every index in this module is an index into the hits as they arrived. The
//! window keeps the rows in that order and draws `hits[index]`, so an
//! arrangement never copies a hit or moves its text.

use std::collections::{HashMap, HashSet};

use serde::Serialize;

use crate::view::HitRow;

/// One sefer's rows in a grouping, as indices into the hits as answered.
///
/// `hits` is in the order the grouping was asked for, which is the engine's
/// order or the best-form order — the same order the rows would be drawn in
/// ungrouped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GroupSpan {
    pub work: String,
    pub title: String,
    /// How many hits this sefer has in **the whole result set** (F1), where the
    /// answer said so (`Arranged::over` with the engine's per-sefer totals) —
    /// not only the rows of it on this page. Equal to `hits.len()` when the
    /// answer carried no totals, and on any group whose sefer the totals do
    /// not name.
    ///
    /// The count on a group head was the page's rows, so a sefer with 132 hits
    /// read `3` on page one and `3` on page two, and *how much does this sefer
    /// say about it* had no answer anywhere in the grouped view.
    pub count: usize,
    pub hits: Vec<usize>,
}

/// One sefer in a result set, for saving the set as a folder (F5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WorkRef {
    pub work: String,
    pub title: String,
}

/// What the whole result set holds for one sefer, when the answer says so.
///
/// The engine's facets count every hit in the result set by its sefer
/// (`girsa_search::facets::Facets::sefer`) — not only the twenty rows on the
/// page in hand. `Arranged` reads that so *these results* means the result set
/// in the two answers that are about it: which seforim *save these results as a
/// folder* saves (F5) and, later, how many hits each of them has (F1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeferTotal {
    pub work: String,
    pub title: String,
    pub hits: usize,
}

/// One word form the search actually matched, and how many rows it answered.
///
/// The disclosure F7 asks for: a *part of a word* search returns rows that do
/// not contain what was typed, and a reader is owed the words that did answer
/// rather than a count of rows they cannot explain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FormRow {
    pub text: String,
    pub count: usize,
}

/// How many distinct matched forms the header names before counting the rest.
pub const FORMS_NAMED: usize = 8;

/// The arrangements of one page of hits.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Arranged {
    /// Hit indices by reading surface, best first, keeping the engine's order
    /// within one kind (F11).
    pub best_form: Vec<usize>,
    /// The hits grouped by sefer, in the order each sefer first answered (F1).
    pub groups: Vec<GroupSpan>,
    /// The same grouping over [`Arranged::best_form`] — because a reader who
    /// turned *best form first* on and then grouped is looking at groups whose
    /// first row is the best form of that sefer, not whichever row the score
    /// happened to put first.
    pub best_groups: Vec<GroupSpan>,
    /// The distinct seforim in the result set, in first-appearance order.
    pub works: Vec<WorkRef>,
    /// The forms that actually answered, most frequent first (F7).
    pub forms: Vec<FormRow>,
    /// Distinct forms beyond the named ones, counted and not dropped.
    pub forms_more: usize,
}

impl Arranged {
    /// Work out every arrangement of one page of hits.
    ///
    /// The seforim and the counts are of **this page**, which is all `hits`
    /// knows. Where the answer also says what the whole result set holds, use
    /// [`Arranged::over`].
    #[must_use]
    pub fn of(hits: &[HitRow]) -> Self {
        Self::over(hits, &[])
    }

    /// The same, with the whole result set's per-sefer totals beside the page.
    ///
    /// `totals` is the answer's own count of every hit in the result set by
    /// sefer (the facets' `sefer` rows). Where it is given, [`Arranged::works`]
    /// is every sefer the result set holds — which is what *save these results
    /// as a folder* saves (F5) — and not only the seforim that happen to appear
    /// on this page. Where it is empty (a widened rung's answer carries no
    /// facets) the page is all there is.
    #[must_use]
    pub fn over(hits: &[HitRow], totals: &[SeferTotal]) -> Self {
        let best_form = best_form_order(hits);
        let as_answered: Vec<usize> = (0..hits.len()).collect();
        let (forms, forms_more) = forms_of(hits);
        Self {
            groups: groups_of(hits, &as_answered, totals),
            best_groups: groups_of(hits, &best_form, totals),
            best_form,
            works: works_of(hits, totals),
            forms,
            forms_more,
        }
    }
}

/// Where a hit's reading surface stands (F11): typeset first, then text, then
/// OCR-read text, and the raw scan last. Kept as a sort rather than a score so
/// the engine's ranking still decides inside a kind.
#[must_use]
pub fn best_form_rank(hit: &HitRow) -> u8 {
    if hit.page.is_some() {
        3
    } else if hit.by.is_none() {
        0
    } else if hit.guessed {
        2
    } else {
        1
    }
}

/// Hit indices ordered by [`best_form_rank`], stable within one kind.
#[must_use]
pub fn best_form_order(hits: &[HitRow]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..hits.len()).collect();
    // `sort_by_key` is a stable sort: two rows of one kind keep the order the
    // engine gave them.
    order.sort_by_key(|&at| hits.get(at).map_or(u8::MAX, best_form_rank));
    order
}

/// Group `order` by the sefer each hit belongs to, keeping first-appearance
/// order of the seforim and of the rows inside each.
///
/// `totals` is the whole result set's per-sefer count when the answer has it:
/// the group's `count` is then how many hits that sefer has altogether (F1),
/// and the page's rows are what `hits` lists.
fn groups_of(hits: &[HitRow], order: &[usize], totals: &[SeferTotal]) -> Vec<GroupSpan> {
    let mut groups: Vec<GroupSpan> = Vec::new();
    for &at in order {
        let Some(hit) = hits.get(at) else {
            continue;
        };
        if let Some(group) = groups.iter_mut().find(|group| group.work == hit.at.work) {
            group.hits.push(at);
        } else {
            groups.push(GroupSpan {
                work: hit.at.work.clone(),
                title: hit.at.title.clone(),
                count: 0,
                hits: vec![at],
            });
        }
    }
    let by_work: HashMap<&str, usize> = totals
        .iter()
        .map(|one| (one.work.as_str(), one.hits))
        .collect();
    for group in &mut groups {
        group.count = by_work
            .get(group.work.as_str())
            .copied()
            .unwrap_or(group.hits.len());
    }
    groups
}

/// One row per sefer, in the order the results first named it.
///
/// Where the whole result set's totals are given they are the answer — every
/// sefer the set holds, once each, in the order the engine counted them (most
/// hits first) — and the page is only the fallback for an answer that carries
/// no totals.
fn works_of(hits: &[HitRow], totals: &[SeferTotal]) -> Vec<WorkRef> {
    let mut works: Vec<WorkRef> = Vec::new();
    // The totals are one row per sefer, but `Arranged::over` is also handed
    // arbitrary totals by a test and the first row of a sefer is the one kept.
    // A set rather than asking the list built so far: that was the square of
    // the shelf on every broad search.
    let mut seen: HashSet<&str> = HashSet::new();
    if !totals.is_empty() {
        for one in totals {
            if seen.insert(one.work.as_str()) {
                works.push(WorkRef {
                    work: one.work.clone(),
                    title: one.title.clone(),
                });
            }
        }
        return works;
    }
    for hit in hits {
        if seen.insert(hit.at.work.as_str()) {
            works.push(WorkRef {
                work: hit.at.work.clone(),
                title: hit.at.title.clone(),
            });
        }
    }
    works
}

/// The forms that answered, counted across the page, most frequent first and
/// first appearance on a tie. Empty words are not forms.
fn forms_of(hits: &[HitRow]) -> (Vec<FormRow>, usize) {
    let mut forms: Vec<FormRow> = Vec::new();
    for hit in hits {
        for word in &hit.marked {
            let text = word.trim();
            if text.is_empty() {
                continue;
            }
            if let Some(row) = forms.iter_mut().find(|row| row.text == text) {
                row.count += 1;
            } else {
                forms.push(FormRow {
                    text: text.to_string(),
                    count: 1,
                });
            }
        }
    }
    // Stable, so equally frequent forms keep the order they first answered in.
    forms.sort_by_key(|row| std::cmp::Reverse(row.count));
    let more = forms.len().saturating_sub(FORMS_NAMED);
    forms.truncate(FORMS_NAMED);
    (forms, more)
}

#[cfg(test)]
mod tests {
    // A panic in a test is a failure report.
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::view::AtRow;

    /// One hit with only the fields these decisions read.
    fn hit(
        work: &str,
        title: &str,
        page: Option<usize>,
        by: Option<&str>,
        guessed: bool,
    ) -> HitRow {
        HitRow {
            at: AtRow {
                id: format!("girsa:{work}#1"),
                work: work.to_string(),
                title: title.to_string(),
                address: "1".to_string(),
                written: None,
                era: None,
            },
            runs: Vec::new(),
            page,
            by: by.map(str::to_string),
            guessed,
            marked: Vec::new(),
            marked_normalized: Vec::new(),
            proof: None,
            status: None,
            representations: Vec::new(),
        }
    }

    #[test]
    fn typeset_ranks_before_text_ocr_text_and_scans() {
        let typeset = hit("w", "w", None, None, false);
        let text = hit("w", "w", None, Some("embedded"), false);
        let ocr_text = hit("w", "w", None, Some("tesseract"), true);
        let scan = hit("w", "w", Some(3), Some("tesseract"), true);
        assert_eq!(
            [scan, ocr_text, text, typeset].map(|one| best_form_rank(&one)),
            [3, 2, 1, 0]
        );
    }

    #[test]
    fn best_form_puts_the_best_reading_surface_first_and_keeps_within_kind_order() {
        let hits = vec![
            hit("w", "w", Some(3), Some("tesseract"), true),
            hit("w", "w", None, Some("embedded"), false),
            hit("w", "w", None, Some("tesseract"), true),
            hit("w", "w", None, None, false),
            hit("w", "w", None, None, false),
        ];
        assert_eq!(best_form_order(&hits), vec![3, 4, 1, 2, 0]);
    }

    #[test]
    fn one_kind_keeps_the_engine_order() {
        let hits = vec![
            hit("w", "w", None, Some("embedded"), false),
            hit("w", "w", None, Some("embedded"), false),
        ];
        assert_eq!(best_form_order(&hits), vec![0, 1]);
    }

    #[test]
    fn grouping_keeps_first_appearance_order_and_gathers_one_sefers_rows() {
        let hits = vec![
            hit("rashi", "רש״י", None, None, false),
            hit("tosafot", "תוספות", None, None, false),
            hit("rashi", "רש״י", None, None, false),
            hit("rambam", "רמב״ם", None, None, false),
        ];
        let arranged = Arranged::of(&hits);
        assert_eq!(
            arranged
                .groups
                .iter()
                .map(|group| group.work.as_str())
                .collect::<Vec<_>>(),
            ["rashi", "tosafot", "rambam"]
        );
        assert_eq!(arranged.groups[0].hits, vec![0, 2]);
        assert_eq!(arranged.groups[0].title, "רש״י");
        assert_eq!(arranged.groups[1].hits, vec![1]);
        assert_eq!(arranged.groups[2].hits, vec![3]);
    }

    #[test]
    fn best_form_groups_follow_the_best_form_order() {
        let hits = vec![
            hit("scan", "סריקה", Some(3), Some("tesseract"), true),
            hit("text", "טקסט", None, Some("embedded"), false),
            hit("scan", "סריקה", None, None, false),
        ];
        let arranged = Arranged::of(&hits);
        assert_eq!(arranged.best_form, vec![2, 1, 0]);
        assert_eq!(
            arranged
                .best_groups
                .iter()
                .map(|group| group.work.as_str())
                .collect::<Vec<_>>(),
            ["scan", "text"]
        );
        assert_eq!(arranged.best_groups[0].hits, vec![2, 0]);
    }

    #[test]
    fn the_works_a_result_set_holds_are_each_named_once_in_order() {
        let hits = vec![
            hit("rashi", "רש״י", None, None, false),
            hit("tosafot", "תוספות", None, None, false),
            hit("rashi", "רש״י", None, None, false),
            hit("rambam", "רמב״ם", None, None, false),
        ];
        let arranged = Arranged::of(&hits);
        assert_eq!(
            arranged
                .works
                .iter()
                .map(|work| (work.work.as_str(), work.title.as_str()))
                .collect::<Vec<_>>(),
            [
                ("rashi", "רש״י"),
                ("tosafot", "תוספות"),
                ("rambam", "רמב״ם")
            ]
        );
    }

    #[test]
    fn the_works_of_a_result_set_are_the_whole_set_and_not_only_this_page() {
        // F5. The answer's per-sefer totals count the whole result set; the
        // page holds two of its rows. A folder saved from these results holds
        // every sefer the set names, once each, in the order the engine counted
        // them — not only the two on the page.
        let hits = vec![
            hit("rashi", "רש״י", None, None, false),
            hit("tosafot", "תוספות", None, None, false),
        ];
        let totals = vec![
            SeferTotal {
                work: "rashi".into(),
                title: "רש״י".into(),
                hits: 44,
            },
            SeferTotal {
                work: "rambam".into(),
                title: "רמב״ם".into(),
                hits: 12,
            },
            SeferTotal {
                work: "tosafot".into(),
                title: "תוספות".into(),
                hits: 3,
            },
        ];
        let arranged = Arranged::over(&hits, &totals);
        assert_eq!(
            arranged
                .works
                .iter()
                .map(|work| (work.work.as_str(), work.title.as_str()))
                .collect::<Vec<_>>(),
            [
                ("rashi", "רש״י"),
                ("rambam", "רמב״ם"),
                ("tosafot", "תוספות")
            ]
        );
        // Without totals the page is all there is, as before.
        assert_eq!(Arranged::of(&hits).works.len(), 2);
        // Grouping is still this page's rows: the page did not grow.
        assert_eq!(arranged.groups.len(), 2);
    }

    #[test]
    fn a_group_counts_the_sefers_hits_across_the_whole_result_set() {
        // F1. The count on a group head is how much that sefer says about the
        // query in the whole result set, not how many of its rows landed on the
        // page in hand: a sefer with 132 hits read `3` on page one and `3` on
        // page two, and *how much does this sefer say* had no answer anywhere.
        let hits = vec![
            hit("rashi", "רש״י", None, None, false),
            hit("tosafot", "תוספות", None, None, false),
            hit("rashi", "רש״י", None, None, false),
        ];
        let totals = vec![
            SeferTotal {
                work: "rashi".into(),
                title: "רש״י".into(),
                hits: 132,
            },
            SeferTotal {
                work: "tosafot".into(),
                title: "תוספות".into(),
                hits: 4,
            },
        ];
        let arranged = Arranged::over(&hits, &totals);
        assert_eq!(arranged.groups[0].hits, vec![0, 2]);
        assert_eq!(arranged.groups[0].count, 132);
        assert_eq!(arranged.groups[1].count, 4);
        // The best-form grouping counts the same way.
        assert_eq!(arranged.best_groups[0].count, 132);
        // Without totals the count is the page's rows, which is all there is.
        assert_eq!(Arranged::of(&hits).groups[0].count, 2);
        // A sefer the totals do not name falls back to its page rows.
        assert_eq!(Arranged::over(&hits, &totals[..1]).groups[1].count, 1);
    }

    #[test]
    fn no_hits_makes_no_arrangements() {
        let arranged = Arranged::of(&[]);
        assert_eq!(arranged, Arranged::default());
    }

    #[test]
    fn the_forms_that_answered_are_counted_most_frequent_first() {
        let one = |word: &str| {
            let mut hit = hit("w", "w", None, None, false);
            hit.marked = vec![word.to_string()];
            hit
        };
        let hits = vec![one("מקדש"), one("קדש"), one("מקדש"), one(" ")];
        let arranged = Arranged::of(&hits);
        assert_eq!(
            arranged.forms,
            vec![
                FormRow {
                    text: "מקדש".to_string(),
                    count: 2
                },
                FormRow {
                    text: "קדש".to_string(),
                    count: 1
                },
            ]
        );
        assert_eq!(arranged.forms_more, 0);
    }

    #[test]
    fn arranging_a_large_page_stays_inside_its_budget() {
        // J2: counts and arrangements must stay proportional to the page the
        // engine answered. The failure this catches is an accidental
        // quadratic grouping, and the honest measurement of that is a ratio at
        // two sizes rather than a wall clock: the 500 ms budget this used to
        // assert failed at 716 ms during a workspace test run beside other
        // builds and took 10–11 ms by itself (issue #122).
        //
        // The page is four times as large, so linear grouping costs about 4×
        // and quadratic grouping costs about 16×. The allowance is 8×: room
        // for a loaded machine to stretch one side and not the other, and far
        // below what a quadratic grouping would need.
        //
        // One arrangement of 2,000 hits takes about a millisecond, so a single
        // reading is mostly a loaded machine's noise — macOS CI once read 1 ms
        // for 2,000 and 13 ms for 8,000, 10.2× (#108). Each sample therefore
        // repeats the arrangement enough times to last tens of milliseconds,
        // and each side is the fastest of seven interleaved samples, so one
        // interruption does not become the measurement.
        const ALLOWED_QUADRUPLE: f64 = 8.0;
        // 32 arrangements of 2,000 hits is tens of milliseconds of work — long
        // enough that a few milliseconds of scheduling noise cannot be most of
        // the reading.
        const REPEATS: u32 = 32;

        fn page(n: usize) -> Vec<HitRow> {
            (0..n)
                .map(|n| {
                    let work = format!("work-{}", n % 200);
                    let mut hit = hit(&work, &work, Some(1), Some("embedded"), false);
                    hit.marked = vec![format!("צורה{}", n % 40)];
                    hit
                })
                .collect()
        }

        /// One sample: `REPEATS` arrangements, as the time one arrangement
        /// took that time divided down again.
        fn timed(hits: &[HitRow]) -> std::time::Duration {
            let began = std::time::Instant::now();
            for _ in 0..REPEATS {
                // The result is handed to `black_box` so the loop's work is
                // not optimised away.
                std::hint::black_box(Arranged::of(hits));
            }
            began.elapsed() / REPEATS
        }

        let small = page(2_000);
        let large = page(8_000);
        for hits in [&small, &large] {
            let arranged = Arranged::of(hits);
            assert_eq!(arranged.works.len(), 200);
            assert_eq!(arranged.forms.len(), FORMS_NAMED);
        }
        let mut best_small: Option<std::time::Duration> = None;
        let mut best_large: Option<std::time::Duration> = None;
        for _ in 0..7 {
            let one = timed(&small);
            let four = timed(&large);
            if best_small.is_none_or(|had| one < had) {
                best_small = Some(one);
            }
            if best_large.is_none_or(|had| four < had) {
                best_large = Some(four);
            }
        }
        let small = best_small.expect("seven small runs happened");
        let large = best_large.expect("seven large runs happened");
        let ratio = large.as_secs_f64() / small.as_secs_f64().max(f64::MIN_POSITIVE);
        println!(
            "arranging 2,000 hits took {:.3} ms, 8,000 took {:.3} ms — {ratio:.1}× for four times the page",
            small.as_secs_f64() * 1e3,
            large.as_secs_f64() * 1e3
        );
        assert!(
            ratio < ALLOWED_QUADRUPLE,
            "four times the page cost {ratio:.1}× the arrangement ({small:?} → {large:?}); \
             linear is about 4× and quadratic is 16×"
        );
    }

    #[test]
    fn a_wide_result_sets_totals_do_not_cost_the_square_of_the_shelf() {
        // `works_of` kept the first row of each sefer by asking the list it had
        // built so far whether this sefer was already in it. The totals are
        // the whole result set's per-sefer counts — a broad word matches
        // thousands of seforim — and each is already one row per sefer, so
        // every broad search paid the square of that number of string compares.
        //
        // Four times the shelf is linear at about 4× and quadratic at 16×. The
        // allowance is 8×.
        //
        // One arrangement of this page takes a fraction of a millisecond, so a
        // single reading is mostly a loaded machine's noise (#108). Each sample
        // therefore repeats the arrangement enough times to last tens of
        // milliseconds, and each side is the fastest of five interleaved
        // samples, so one interruption does not become the measurement.
        const ALLOWED_QUADRUPLE: f64 = 8.0;
        // 128 arrangements of this page is tens of milliseconds of work — long
        // enough that a few milliseconds of scheduling noise cannot be most of
        // the reading.
        const REPEATS: u32 = 128;
        fn totals(n: usize) -> Vec<SeferTotal> {
            (0..n)
                .map(|n| SeferTotal {
                    work: format!("sefer-{n}"),
                    title: format!("ספר {n}"),
                    hits: 1,
                })
                .collect()
        }
        let hits = vec![
            hit("sefer-0", "ספר 0", None, None, false),
            hit("sefer-1", "ספר 1", None, None, false),
        ];
        let small = totals(1_000);
        let large = totals(4_000);
        for totals in [&small, &large] {
            let arranged = Arranged::over(&hits, totals);
            assert_eq!(arranged.works.len(), totals.len());
        }
        let timed = |totals: &[SeferTotal]| {
            let began = std::time::Instant::now();
            for _ in 0..REPEATS {
                // The result is handed to `black_box` so the loop's work is
                // not optimised away.
                std::hint::black_box(Arranged::over(&hits, totals));
            }
            began.elapsed() / REPEATS
        };
        let mut best_small: Option<std::time::Duration> = None;
        let mut best_large: Option<std::time::Duration> = None;
        for _ in 0..5 {
            let one = timed(&small);
            let four = timed(&large);
            if best_small.is_none_or(|had| one < had) {
                best_small = Some(one);
            }
            if best_large.is_none_or(|had| four < had) {
                best_large = Some(four);
            }
        }
        let small = best_small.expect("five runs happened");
        let large = best_large.expect("five runs happened");
        let ratio = large.as_secs_f64() / small.as_secs_f64().max(f64::MIN_POSITIVE);
        println!(
            "arranging 20 hits beside 1,000 totals took {small:?}, 4,000 took {large:?} — {ratio:.1}×"
        );
        assert!(
            ratio < ALLOWED_QUADRUPLE,
            "four times the shelf cost {ratio:.1}× the arrangement ({small:?} → {large:?}); \
             linear is about 4× and quadratic is 16×"
        );
    }

    #[test]
    fn forms_past_the_headline_are_counted_not_dropped() {
        let hits: Vec<HitRow> = (0..FORMS_NAMED + 3)
            .map(|n| {
                let mut hit = hit("w", "w", None, None, false);
                hit.marked = vec![format!("צורה{n}")];
                hit
            })
            .collect();
        let arranged = Arranged::of(&hits);
        assert_eq!(arranged.forms.len(), FORMS_NAMED);
        assert_eq!(arranged.forms_more, 3);
    }
}
