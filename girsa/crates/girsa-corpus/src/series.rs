//! Series and multi-volume sets, suggested from the catalogue (A7).
//!
//! A shelf can already be a branch and a branch can already be renamed, moved
//! and split by the reader. What it did not do was **notice** that a run of
//! seforim is one work in volumes. This module is that notice: a suggestion,
//! never an edit. It names the works that share a series prefix and the volume
//! each one is, and the reader decides whether to collect them into a shelf.
//!
//! # What counts as a series
//!
//! Not a shared word. *Rashi on Berakhot* and *Rashi on Shabbat* share two, and
//! they are a commentary and its sibling, not volumes. A series here is an
//! explicit prefix followed by a separator the catalogue itself printed — the
//! comma in `Shulchan Arukh, Orach Chayim` or the colon in `Tur: Orach Chayim` —
//! and it needs at least two works with **different** remainders. That makes
//! the title's own punctuation the evidence, and it means a sefer with no
//! separator is never guessed into a set.
//!
//! # What it does not claim
//!
//! The order of the volumes is [`Work::by_order`], the same comparator every
//! other shelf uses; where the corpus has said nothing the order is the title,
//! which is the honest last resort and not a claim that this is volume one.

use std::collections::BTreeMap;

use crate::work::{match_key, Work};

/// The separator between a series and a volume's own name.
///
/// Checked in this order, and the first one that splits a title with something
/// on both sides wins. The comma is what Sefaria prints; the colon is what a
/// few Hebrew titles carry. A slash is deliberately not here: it is part of a
/// shelf path, not a title in this corpus.
const SEPARATORS: [&str; 2] = [", ", ": "];

/// One work in a suggested series.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    pub slug: String,
    /// The part of the title after the series prefix — the volume's own name.
    pub volume: String,
    /// The title the split came from, for display.
    pub title: String,
}

/// A group of works that look like one series, and the reader may collect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Series {
    /// The normalised prefix: what two suggestions are the same suggestion by.
    pub key: String,
    /// The prefix as the catalogue wrote it.
    pub title: String,
    /// Members in [`Work::by_order`].
    pub members: Vec<Member>,
}

/// Split a title into series prefix and volume, on the first explicit
/// separator with something on both sides.
#[must_use]
pub fn split(title: &str) -> Option<(&str, &str)> {
    let title = title.trim();
    SEPARATORS.iter().find_map(|separator| {
        let (head, tail) = title.split_once(separator)?;
        let head = head.trim();
        let tail = tail.trim();
        (!head.is_empty() && !tail.is_empty()).then_some((head, tail))
    })
}

/// Suggest the series the catalogue itself spells out, in title order.
///
/// Each work is offered under its Hebrew title first and its English title
/// second; a series found in either is one suggestion. A title is used once
/// per work — `Shulchan Arukh, Orach Chayim` and its English rendering are the
/// same split and produce one entry, not two.
#[must_use]
pub fn suggest(works: &[Work]) -> Vec<Series> {
    // Key → prefix, members. A BTreeMap keeps the result stable.
    let mut groups: BTreeMap<String, (String, Vec<&Work>, Vec<String>)> = BTreeMap::new();
    for work in works {
        // The Hebrew title first; the English one is a fallback for a work whose
        // Hebrew title carries no separator. One work gives at most one title to
        // the grouping, so a bilingual pair of titles cannot make two series.
        let split = [&work.he_title, &work.en_title]
            .into_iter()
            .find_map(|title| split(title).map(|(prefix, volume)| (title, prefix, volume)));
        if let Some((_, prefix, volume)) = split {
            let key = match_key(prefix);
            if key.is_empty() {
                continue;
            }
            let entry = groups
                .entry(key)
                .or_insert_with(|| (prefix.to_string(), Vec::new(), Vec::new()));
            if !entry.1.iter().any(|seen| seen.slug == work.slug) {
                entry.1.push(work);
                entry.2.push(volume.to_string());
            }
        }
    }

    let mut out: Vec<Series> = groups
        .into_iter()
        .filter_map(|(key, (title, members, volumes))| {
            // Two works that split identically are two copies of one volume,
            // not a series (that is a duplicate — A8, not A7).
            let distinct: std::collections::BTreeSet<String> = volumes
                .iter()
                .map(|volume| match_key(volume))
                .filter(|volume| !volume.is_empty())
                .collect();
            if members.len() < 2 || distinct.len() < 2 {
                return None;
            }
            let mut paired: Vec<(&Work, String)> = members.into_iter().zip(volumes).collect();
            paired.sort_by(|(a, _), (b, _)| Work::by_order(a, b));
            let members = paired
                .into_iter()
                .map(|(work, volume)| Member {
                    slug: work.slug.clone(),
                    volume,
                    title: work.he_title.clone(),
                })
                .collect();
            Some(Series {
                key,
                title,
                members,
            })
        })
        .collect();
    out.sort_by(|a, b| a.title.cmp(&b.title).then_with(|| a.key.cmp(&b.key)));
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    fn work(slug: &str, he: &str, en: &str, order: &[i32]) -> Work {
        Work {
            slug: slug.to_string(),
            he_title: he.to_string(),
            en_title: en.to_string(),
            categories: vec!["Halakhah".into()],
            order: order.to_vec(),
            source: crate::work::Source::Sefaria,
            origin: std::path::PathBuf::from("/corpus/x.txt"),
            schema: None,
            he_sections: Vec::new(),
            author: None,
            era: None,
            comp_date: None,
            version: None,
            commentary_on: Vec::new(),
            representations: Vec::new(),
        }
    }

    #[test]
    fn two_volumes_with_the_same_prefix_are_one_series_and_keep_their_order() {
        let works = vec![
            work(
                "sa/yoreh",
                "שולחן ערוך, יורה דעה",
                "Shulchan Arukh, Yoreh De'ah",
                &[2],
            ),
            work(
                "sa/orach",
                "שולחן ערוך, אורח חיים",
                "Shulchan Arukh, Orach Chayim",
                &[1],
            ),
            work("other", "ספר אחר", "Another Sefer", &[]),
        ];
        let found = suggest(&works);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].title, "שולחן ערוך");
        let slugs: Vec<&str> = found[0].members.iter().map(|m| m.slug.as_str()).collect();
        assert_eq!(
            slugs,
            ["sa/orach", "sa/yoreh"],
            "the corpus's own volume order"
        );
        assert_eq!(found[0].members[0].volume, "אורח חיים");
    }

    #[test]
    fn a_single_shared_word_is_not_a_series() {
        // Rashi on Berakhot and Rashi on Shabbat share two words and have no
        // separator: the comma is evidence and a shared prefix is not.
        let works = vec![
            work("rashi/berakhot", "רש\"י על ברכות", "Rashi on Berakhot", &[]),
            work("rashi/shabbat", "רש\"י על שבת", "Rashi on Shabbat", &[]),
        ];
        assert!(suggest(&works).is_empty());
    }

    #[test]
    fn two_copies_of_one_volume_are_not_a_series() {
        let works = vec![
            work(
                "a",
                "שולחן ערוך, אורח חיים",
                "Shulchan Arukh, Orach Chayim",
                &[],
            ),
            work(
                "b",
                "שולחן ערוך, אורח חיים",
                "Shulchan Arukh, Orach Chayim",
                &[],
            ),
        ];
        assert!(suggest(&works).is_empty());
    }

    #[test]
    fn a_colon_or_a_comma_splits_and_an_empty_side_does_not() {
        assert_eq!(split("Tur: Orach Chayim"), Some(("Tur", "Orach Chayim")));
        assert_eq!(
            split("שולחן ערוך, אורח חיים"),
            Some(("שולחן ערוך", "אורח חיים"))
        );
        assert_eq!(split("ברכות, "), None);
        assert_eq!(split(", ברכות"), None);
        assert_eq!(split("ברכות"), None);
    }
}
