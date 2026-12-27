//! A coverage report against a catalogue from elsewhere (A2).
//!
//! The review asked for a diff before any ingestion: *normalise titles and
//! authors, mark works present/absent, and resolve each absent work to an
//! upstream open source*. This module is that diff, and nothing more. It adds
//! no work to the shelf and fetches nothing — the other catalogue is a file the
//! reader already has, in the columns [`COLUMNS`] names.
//!
//! # The format
//!
//! CSV with a header row. `title`, `category` and `kind` are required; `id`,
//! `author` and `licence` are read where the file carries them. Columns this
//! module does not know are ignored, so a spreadsheet can keep its own notes
//! beside the fields the diff reads. A line break in a field is allowed inside
//! quotes? No: [`crate::csv::fields`] reads one line at a time, and the same
//! rule as the link lists applies — a row is one line.
//!
//! # Matching is on the same key the catalogue already uses
//!
//! Titles are compared with [`match_key`] — the normalisation that makes
//! `שולחן ערוך, אורח חיים` and `שולחן ערוך אורח חיים` one title — against both
//! the Hebrew and the English title of every work on the shelf. A row whose
//! title matches and whose author *disagrees*, when both sides state one, is
//! **not** a match: two seforim can share a name, and a title-only test would
//! report the rishon as present when the shelf holds a different later sefer
//! with the same name. A row that states no author is matched on the title
//! alone.
//!
//! # Resolution is not invention
//!
//! An absent work is resolved when an upstream file names a source *and* a
//! licence for it. The file is the same CSV shape with columns `title`,
//! `upstream` and `licence`; a row that states only one of the two is carried
//! as unresolved, because a source with no licence is not something to ingest
//! and a licence with no source names nothing. Nothing here fills in a fact
//! about a book that nobody wrote down.

use std::collections::BTreeMap;

use crate::csv;
use crate::work::{match_key, Work};

/// The columns this reads, in the order the example and the docs use.
pub const COLUMNS: [&str; 6] = ["id", "title", "author", "category", "kind", "licence"];

/// The columns of an upstream file.
pub const UPSTREAM_COLUMNS: [&str; 3] = ["title", "upstream", "licence"];

/// One row of a catalogue from elsewhere.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Elsewhere {
    pub id: String,
    pub title: String,
    pub author: Option<String>,
    pub category: String,
    pub kind: String,
}

/// One source an absent work could be taken from, with the terms it is under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolution {
    pub upstream: String,
    pub licence: String,
}

/// Why a catalogue could not be read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Refused {
    #[error("the catalogue has no header row")]
    NoHeader,
    #[error("the catalogue has no {0} column")]
    NoColumn(&'static str),
    #[error("the catalogue's row {row} has {found} fields, and the header has {want}")]
    ShortRow {
        row: usize,
        found: usize,
        want: usize,
    },
}

/// One category's coverage: how many it has elsewhere, and how many of those
/// stand on this shelf.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryCoverage {
    pub category: String,
    pub elsewhere: usize,
    pub present: usize,
    pub absent: usize,
}

/// One work the other catalogue has and this shelf does not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Missing {
    pub id: String,
    pub title: String,
    pub author: Option<String>,
    pub category: String,
    pub kind: String,
    /// Present only where an upstream file names both a source and a licence.
    pub resolution: Option<Resolution>,
}

/// The report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coverage {
    pub elsewhere: usize,
    pub present: usize,
    pub absent: usize,
    /// Resolved absent works: an upstream source and a licence both stated.
    pub resolved: usize,
    /// Every category the other catalogue names, in the order it was met.
    pub categories: Vec<CategoryCoverage>,
    /// The absent works, in the order the other catalogue listed them.
    pub missing: Vec<Missing>,
}

impl Coverage {
    /// True when every work the other catalogue has is also on this shelf.
    #[must_use]
    pub fn complete(&self) -> bool {
        self.absent == 0
    }
}

fn wanted(header: &[String], name: &str) -> Option<usize> {
    header.iter().position(|column| {
        column
            .trim()
            .trim_start_matches('\u{feff}')
            .eq_ignore_ascii_case(name)
    })
}

fn columns(
    header: &[String],
    names: &[&'static str],
) -> Result<BTreeMap<&'static str, usize>, Refused> {
    names
        .iter()
        .map(|name| {
            wanted(header, name)
                .map(|at| (*name, at))
                .ok_or(Refused::NoColumn(name))
        })
        .collect()
}

fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .map(str::trim_end)
        .filter(|line| !line.is_empty())
}

/// Read a catalogue from elsewhere.
///
/// # Errors
///
/// If the header lacks a required column, or a row has fewer fields than the
/// header. Nothing is silently dropped: a row this cannot read is a row the
/// report would otherwise claim nothing about.
pub fn read(text: &str) -> Result<Vec<Elsewhere>, Refused> {
    let mut lines = lines(text);
    let header_line = lines.next().ok_or(Refused::NoHeader)?;
    let header = csv::fields(header_line);
    let required_at = columns(&header, &["title", "category", "kind"])?;
    let optional = |name: &str| wanted(&header, name);
    let id_at = optional("id");
    let author_at = optional("author");
    let get = |fields: &[String], at: Option<usize>| -> String {
        at.and_then(|i| fields.get(i))
            .map(|v| v.trim().to_string())
            .unwrap_or_default()
    };
    let required =
        |fields: &[String], name: &str| -> String { get(fields, required_at.get(name).copied()) };
    let mut out = Vec::new();
    for (index, line) in lines.enumerate() {
        let fields = csv::fields(line);
        if fields.len() < header.len() {
            return Err(Refused::ShortRow {
                row: index + 2,
                found: fields.len(),
                want: header.len(),
            });
        }
        let title = required(&fields, "title");
        if title.is_empty() {
            continue;
        }
        let author = {
            let value = get(&fields, author_at);
            (!value.is_empty()).then_some(value)
        };
        out.push(Elsewhere {
            id: get(&fields, id_at),
            title,
            author,
            category: required(&fields, "category"),
            kind: required(&fields, "kind"),
        });
    }
    Ok(out)
}

/// Read an upstream file: a source and a licence for works that are absent.
///
/// A row is keyed by its title under [`match_key`]. It resolves only when both
/// `upstream` and `licence` are stated.
///
/// # Errors
///
/// As [`read`].
pub fn read_upstream(text: &str) -> Result<BTreeMap<String, Resolution>, Refused> {
    let mut lines = lines(text);
    let header_line = lines.next().ok_or(Refused::NoHeader)?;
    let header = csv::fields(header_line);
    let at = columns(&header, &["title", "upstream", "licence"])?;
    let mut out = BTreeMap::new();
    for (index, line) in lines.enumerate() {
        let fields = csv::fields(line);
        if fields.len() < header.len() {
            return Err(Refused::ShortRow {
                row: index + 2,
                found: fields.len(),
                want: header.len(),
            });
        }
        let get = |name: &str| -> String {
            at.get(name)
                .and_then(|i| fields.get(*i))
                .map(|v| v.trim().to_string())
                .unwrap_or_default()
        };
        let title = get("title");
        let upstream = get("upstream");
        let licence = get("licence");
        if title.is_empty() || upstream.is_empty() || licence.is_empty() {
            continue;
        }
        out.insert(match_key(&title), Resolution { upstream, licence });
    }
    Ok(out)
}

fn title_keys(work: &Work) -> [String; 2] {
    [match_key(&work.he_title), match_key(&work.en_title)]
}

/// Compare the other catalogue with the shelf, and report what is missing.
///
/// `upstream` is whatever [`read_upstream`] returned; an empty map is an
/// unresolved report, not a failure.
#[must_use]
pub fn compare(
    elsewhere: &[Elsewhere],
    works: &[Work],
    upstream: &BTreeMap<String, Resolution>,
) -> Coverage {
    // Title key → the works on the shelf with that key.
    let mut by_title: BTreeMap<String, Vec<&Work>> = BTreeMap::new();
    for work in works {
        for key in title_keys(work) {
            if !key.is_empty() {
                by_title.entry(key).or_default().push(work);
            }
        }
    }
    let mut categories: Vec<CategoryCoverage> = Vec::new();
    let mut missing = Vec::new();
    let mut present = 0usize;
    let mut resolved = 0usize;

    for row in elsewhere {
        let key = match_key(&row.title);
        let candidates = by_title.get(&key).map(Vec::as_slice).unwrap_or(&[]);
        let shelf_author = row.author.as_deref().map(match_key);
        let found = candidates.iter().any(|work| {
            match (
                work.author.as_deref().map(match_key),
                shelf_author.as_deref(),
            ) {
                (Some(on_shelf), Some(elsewhere)) => on_shelf == elsewhere,
                // One side states no author: the title is all there is to go on.
                _ => true,
            }
        });
        if let Some(category) = categories.iter_mut().find(|c| c.category == row.category) {
            category.elsewhere += 1;
            if found {
                category.present += 1;
            } else {
                category.absent += 1;
            }
        } else {
            categories.push(CategoryCoverage {
                category: row.category.clone(),
                elsewhere: 1,
                present: if found { 1 } else { 0 },
                absent: if found { 0 } else { 1 },
            });
        }
        if found {
            present += 1;
            continue;
        }
        let resolution = upstream.get(&key).cloned();
        if resolution.is_some() {
            resolved += 1;
        }
        missing.push(Missing {
            id: row.id.clone(),
            title: row.title.clone(),
            author: row.author.clone(),
            category: row.category.clone(),
            kind: row.kind.clone(),
            resolution,
        });
    }

    Coverage {
        elsewhere: elsewhere.len(),
        present,
        absent: missing.len(),
        resolved,
        categories,
        missing,
    }
}

/// The report as Markdown: the counts, the categories, and the absent works.
///
/// No table is printed empty: a shelf with everything the other catalogue has
/// says so in one line rather than a heading over nothing.
#[must_use]
pub fn markdown(report: &Coverage) -> String {
    let mut out = String::new();
    out.push_str("# Library coverage\n\n");
    out.push_str(&format!(
        "{} works in the catalogue compared · **{} present** · **{} absent**\n\n",
        report.elsewhere, report.present, report.absent
    ));
    if report.absent == 0 {
        out.push_str("Every work the other catalogue names is on this shelf.\n");
        return out;
    }
    out.push_str(&format!(
        "{} of the absent works have an upstream source and a licence recorded.\n\n",
        report.resolved
    ));
    out.push_str(
        "## By category\n\n| category | elsewhere | present | absent |\n|---|---:|---:|---:|\n",
    );
    for category in &report.categories {
        out.push_str(&format!(
            "| {} | {} | {} | {} |\n",
            category.category, category.elsewhere, category.present, category.absent
        ));
    }
    out.push_str("\n## Missing\n\n| title | author | category | kind | upstream | licence |\n|---|---|---|---|---|---|\n");
    for work in &report.missing {
        let (upstream, licence) = match &work.resolution {
            Some(resolution) => (resolution.upstream.as_str(), resolution.licence.as_str()),
            None => ("", ""),
        };
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} |\n",
            escape(&work.title),
            escape(work.author.as_deref().unwrap_or("")),
            escape(&work.category),
            escape(&work.kind),
            escape(upstream),
            escape(licence),
        ));
    }
    out
}

fn escape(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ")
}

/// The absent works as the ingestion list: one CSV line each.
///
/// The same columns as [`UPSTREAM_COLUMNS`] plus what the catalogue said about
/// the work, so a reader can sort it and a spreadsheet can open it.
#[must_use]
pub fn ingestion_list(report: &Coverage) -> String {
    let mut out = csv::line(&["title", "author", "category", "kind", "upstream", "licence"]);
    out.push('\n');
    for work in &report.missing {
        let (upstream, licence) = match &work.resolution {
            Some(resolution) => (resolution.upstream.as_str(), resolution.licence.as_str()),
            None => ("", ""),
        };
        out.push_str(&csv::line(&[
            work.title.as_str(),
            work.author.as_deref().unwrap_or(""),
            work.category.as_str(),
            work.kind.as_str(),
            upstream,
            licence,
        ]));
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    fn work(he: &str, en: &str, author: Option<&str>) -> Work {
        Work {
            slug: en.to_lowercase().replace(' ', "-"),
            he_title: he.to_string(),
            en_title: en.to_string(),
            categories: vec!["Other".into()],
            order: Vec::new(),
            source: crate::work::Source::Sefaria,
            origin: std::path::PathBuf::from("/corpus/x.txt"),
            schema: None,
            he_sections: Vec::new(),
            author: author.map(ToString::to_string),
            era: None,
            comp_date: None,
            version: None,
            commentary_on: Vec::new(),
            representations: Vec::new(),
        }
    }

    const ELSEWHERE: &str = "id,title,author,category,kind,licence\n\
        1,\"שולחן ערוך, אורח חיים\",\"יוסף קארו\",Halakhah,text,public domain\n\
        2,\"Some Sefer Nobody Has\",\"פלוני\",Responsa,scan,\n\
        3,\"Same Name\",\"הראשון\",Halakhah,text,\n";

    #[test]
    fn a_catalogue_is_read_and_columns_it_does_not_know_are_ignored() {
        let rows = read(ELSEWHERE).expect("reads");
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].title, "שולחן ערוך, אורח חיים");
        let with_bom = format!("\u{feff}{ELSEWHERE}");
        assert_eq!(read(&with_bom).expect("reads the mark"), rows);
    }

    #[test]
    fn the_shelf_matches_titles_in_either_spelling_and_never_on_a_disagreeing_author() {
        let rows = read(ELSEWHERE).unwrap();
        let works = vec![
            work(
                "שולחן ערוך אורח חיים",
                "Shulchan Arukh, Orach Chayim",
                Some("יוסף קארו"),
            ),
            work("Same Name", "Same Name", Some("השני")),
        ];
        let report = compare(&rows, &works, &BTreeMap::new());
        assert_eq!(report.elsewhere, 3);
        assert_eq!(report.present, 1, "the matching title with the same author");
        assert_eq!(
            report.absent, 2,
            "the missing sefer and the same name with another author"
        );
        assert_eq!(report.missing.len(), 2);
        assert!(report
            .missing
            .iter()
            .any(|m| m.title == "Some Sefer Nobody Has"));
        assert!(report.missing.iter().any(|m| m.title == "Same Name"));
        let halakhah = report
            .categories
            .iter()
            .find(|c| c.category == "Halakhah")
            .unwrap();
        assert_eq!(
            (halakhah.elsewhere, halakhah.present, halakhah.absent),
            (2, 1, 1)
        );
        let responsa = report
            .categories
            .iter()
            .find(|c| c.category == "Responsa")
            .unwrap();
        assert_eq!(
            (responsa.elsewhere, responsa.present, responsa.absent),
            (1, 0, 1)
        );
    }

    #[test]
    fn an_upstream_row_resolves_only_when_it_states_a_source_and_a_licence() {
        let rows = read(ELSEWHERE).unwrap();
        let works = vec![work(
            "שולחן ערוך אורח חיים",
            "Shulchan Arukh, Orach Chayim",
            Some("יוסף קארו"),
        )];
        let upstream = read_upstream(
            "title,upstream,licence\n\
             Some Sefer Nobody Has,https://example.org/source.txt,CC-BY-4.0\n\
             ,https://example.org/nothing,\n\
             Same Name,https://example.org/no-licence,\n",
        )
        .unwrap();
        let report = compare(&rows, &works, &upstream);
        assert_eq!(report.resolved, 1);
        let resolved = report
            .missing
            .iter()
            .find(|m| m.title == "Some Sefer Nobody Has")
            .unwrap();
        assert_eq!(resolved.resolution.as_ref().unwrap().licence, "CC-BY-4.0");
        let unresolved = report
            .missing
            .iter()
            .find(|m| m.title == "Same Name")
            .unwrap();
        assert!(unresolved.resolution.is_none());
        let csv = ingestion_list(&report);
        assert!(csv
            .lines()
            .next()
            .unwrap()
            .starts_with("title,author,category,kind,upstream,licence"));
        assert!(csv.contains("https://example.org/source.txt,CC-BY-4.0"));
        assert!(csv.lines().count() == 1 + report.missing.len());
        let text = markdown(&report);
        assert!(text.contains("**2 absent**"));
        assert!(
            text.contains("1 of the absent works have an upstream source and a licence recorded")
        );
    }

    #[test]
    fn a_row_shorter_than_the_header_is_refused_and_not_dropped() {
        let refused = read("title,category,kind\nonly a title\n").unwrap_err();
        assert_eq!(
            refused,
            Refused::ShortRow {
                row: 2,
                found: 1,
                want: 3
            }
        );
        assert_eq!(
            read("title,category\nx,y\n").unwrap_err(),
            Refused::NoColumn("kind")
        );
        assert_eq!(read("").unwrap_err(), Refused::NoHeader);
    }

    #[test]
    fn a_shelf_with_nothing_missing_says_so_in_one_line() {
        let rows = read("title,category,kind\nOne,Other,text\n").unwrap();
        let works = vec![work("One", "One", None)];
        let report = compare(&rows, &works, &BTreeMap::new());
        assert!(report.complete());
        let text = markdown(&report);
        assert!(text.contains("Every work the other catalogue names is on this shelf"));
        assert!(!text.contains("## By category"));
    }
}
