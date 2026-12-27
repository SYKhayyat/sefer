//! Declared twins: the same sefer in another form (A3).
//!
//! The relation is data. A work on the shelf carries [`Representation`]s, each
//! pointing at another work by slug and saying what form it is — `text` or
//! `scan`. Scans the reader paged declare their own relation in the personal
//! layer (`girsa_scan::Paging::of`); this module reads the other half, a file
//! at the corpus root that names twins the catalogue already knows about, and
//! writes both directions onto the works in memory.
//!
//! # The file
//!
//! `representations.json` at the corpus root, next to `witnesses.json`:
//!
//! ```json
//! {
//!   "version": "representations-1",
//!   "source": "where this list came from",
//!   "rows": [
//!     { "work": "bavli/berakhot", "twin": "mine/berakhot-scan", "form": "scan" }
//!   ]
//! }
//! ```
//!
//! `form` is the twin's form relative to `work`: `scan` says the twin is a
//! scan of the work. The reverse edge is written as `text` — the work is the
//! text form of its scan. A row naming a work twice, an unknown form, or a file
//! with no version is refused whole, so a typo cannot silently make a sefer
//! look like its own twin.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::work::{Form, Representation, Work};

/// The file's name under the corpus root.
pub const FILE: &str = "representations.json";

/// One declared edge, as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Declared {
    /// The base work.
    pub work: String,
    /// Its other form.
    pub twin: String,
    /// What kind of form the twin is.
    pub form: Form,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Refused {
    #[error("{FILE} could not be read: {0}")]
    Unreadable(String),
    #[error("{FILE} is not the shape this reads: {0}")]
    Shape(String),
    #[error("{FILE} states no version")]
    NoVersion,
    #[error("{FILE} states no source")]
    NoSource,
    #[error("{FILE} row {row} names no work")]
    NoWork { row: usize },
    #[error("{FILE} row {row} names no twin")]
    NoTwin { row: usize },
    #[error("{FILE} row {row} makes {slug} its own twin")]
    SelfTwin { row: usize, slug: String },
}

#[derive(serde::Deserialize)]
struct OnDisk {
    #[serde(default)]
    version: String,
    #[serde(default)]
    source: String,
    #[serde(default)]
    rows: Vec<Row>,
}

#[derive(serde::Deserialize)]
struct Row {
    #[serde(default)]
    work: String,
    #[serde(default)]
    twin: String,
    #[serde(default)]
    form: Option<Form>,
}

/// Read what the file says, refusing it whole when it is not trustworthy.
///
/// # Errors
///
/// See [`Refused`]. A missing file is not an error: it is a shelf with no
/// declared twins yet.
pub fn read(text: &str) -> Result<Vec<Declared>, Refused> {
    let file: OnDisk = serde_json::from_str(text).map_err(|e| Refused::Shape(e.to_string()))?;
    if file.version.trim().is_empty() {
        return Err(Refused::NoVersion);
    }
    if file.source.trim().is_empty() {
        return Err(Refused::NoSource);
    }
    let mut out = Vec::with_capacity(file.rows.len());
    for (at, row) in file.rows.into_iter().enumerate() {
        let work = row.work.trim().to_string();
        let twin = row.twin.trim().to_string();
        if work.is_empty() {
            return Err(Refused::NoWork { row: at + 1 });
        }
        if twin.is_empty() {
            return Err(Refused::NoTwin { row: at + 1 });
        }
        if work == twin {
            return Err(Refused::SelfTwin {
                row: at + 1,
                slug: work,
            });
        }
        let Some(form) = row.form else {
            return Err(Refused::Shape(format!(
                "row {} names no form for {twin}",
                at + 1
            )));
        };
        out.push(Declared { work, twin, form });
    }
    Ok(out)
}

/// The file under the corpus root, read through [`read`].
///
/// A missing file is an empty list with no trouble. A file that is there and
/// will not read is an empty list and a sentence naming it, the same shape
/// every other damaged file in the corpus takes.
#[must_use]
pub fn open(root: &Path) -> (Vec<Declared>, Option<String>) {
    let path: PathBuf = root.join(FILE);
    let body = match std::fs::read_to_string(&path) {
        Ok(body) => body,
        // No file yet is a shelf with no declared twins; a file that is there
        // and will not be read is reported, not silently read as nothing.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (Vec::new(), None),
        Err(e) => {
            return (
                Vec::new(),
                Some(format!(
                    "{}: {}",
                    path.display(),
                    Refused::Unreadable(e.to_string())
                )),
            );
        }
    };
    match read(&body) {
        Ok(rows) => (rows, None),
        Err(e) => (Vec::new(), Some(format!("{}: {e}", path.display()))),
    }
}

/// Put the declared edges onto the works in memory, both ways round.
///
/// A row naming a slug the shelf does not hold is skipped — a corpus that
/// records a twin the importer did not bring is a dangling edge, and a card
/// that offered to open nothing would be worse than a missing suggestion.
/// Returns how many edges were written onto a work.
pub fn apply(works: &mut [Work], declared: &[Declared]) -> usize {
    let at: std::collections::BTreeMap<String, usize> = works
        .iter()
        .enumerate()
        .map(|(i, work)| (work.slug.clone(), i))
        .collect();
    let mut written = 0usize;
    for row in declared {
        let (Some(&base), Some(&twin)) = (at.get(&row.work), at.get(&row.twin)) else {
            continue;
        };
        if add(&mut works[base], &row.twin, row.form) {
            written += 1;
        }
        let reverse = match row.form {
            Form::Scan => Form::Text,
            Form::Text => Form::Scan,
        };
        if add(&mut works[twin], &row.work, reverse) {
            written += 1;
        }
    }
    written
}

fn add(work: &mut Work, slug: &str, form: Form) -> bool {
    if work
        .representations
        .iter()
        .any(|one| one.slug == slug && one.form == form)
    {
        return false;
    }
    work.representations.push(Representation {
        slug: slug.to_string(),
        form,
    });
    true
}

/// Every twin a work may open, from its declared field and from the scans the
/// reader has paged to it. Kept here as the one place both sources meet.
#[must_use]
pub fn twins(work: &Work, scans: &BTreeSet<(String, Form)>) -> Vec<Representation> {
    let mut out = work.representations.clone();
    for (slug, form) in scans {
        if !out.iter().any(|one| one.slug == *slug && one.form == *form) {
            out.push(Representation {
                slug: slug.clone(),
                form: *form,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    fn work(slug: &str) -> Work {
        Work {
            slug: slug.to_string(),
            he_title: slug.to_string(),
            en_title: slug.to_string(),
            categories: Vec::new(),
            order: Vec::new(),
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

    const FILE_TEXT: &str = r#"{
        "version": "representations-1",
        "source": "a small test file",
        "rows": [
            { "work": "bavli/berakhot", "twin": "mine/berakhot-scan", "form": "scan" }
        ]
    }"#;

    #[test]
    fn a_declared_row_is_written_both_ways_and_a_dangling_twin_is_skipped() {
        let rows = read(FILE_TEXT).unwrap();
        assert_eq!(rows.len(), 1);
        let mut works = vec![work("bavli/berakhot"), work("mine/berakhot-scan")];
        assert_eq!(apply(&mut works, &rows), 2);
        assert_eq!(works[0].representations[0].slug, "mine/berakhot-scan");
        assert_eq!(works[0].representations[0].form, Form::Scan);
        assert_eq!(works[1].representations[0].slug, "bavli/berakhot");
        assert_eq!(works[1].representations[0].form, Form::Text);
        // Applying twice is not two edges.
        assert_eq!(apply(&mut works, &rows), 0);

        let mut only_one = vec![work("bavli/berakhot")];
        assert_eq!(apply(&mut only_one, &rows), 0);
        assert!(only_one[0].representations.is_empty());
    }

    #[test]
    fn a_file_without_a_version_or_a_source_is_refused_whole() {
        let no_version = r#"{"source": "x", "rows": []}"#;
        assert_eq!(read(no_version).unwrap_err(), Refused::NoVersion);
        let no_source = r#"{"version": "representations-1", "rows": []}"#;
        assert_eq!(read(no_source).unwrap_err(), Refused::NoSource);
        let self_twin = r#"{"version": "v", "source": "s", "rows": [{"work": "a", "twin": "a", "form": "scan"}]}"#;
        assert_eq!(
            read(self_twin).unwrap_err(),
            Refused::SelfTwin {
                row: 1,
                slug: "a".into()
            }
        );
        let bad_form = r#"{"version": "v", "source": "s", "rows": [{"work": "a", "twin": "b", "form": "typeset"}]}"#;
        assert!(read(bad_form).is_err());
    }

    #[test]
    fn a_representations_file_that_will_not_read_is_reported_not_taken_as_empty() {
        let dir =
            std::env::temp_dir().join(format!("girsa-representations-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(FILE)).expect("a directory where the file goes");
        let (rows, trouble) = open(&dir);
        assert!(rows.is_empty());
        assert!(
            trouble.is_some(),
            "an unreadable file is not a shelf with no twins"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_two_sources_of_a_twin_meet_without_duplication() {
        let mut base = work("bavli/berakhot");
        base.representations.push(Representation {
            slug: "mine/scan".into(),
            form: Form::Scan,
        });
        let scans = BTreeSet::from([
            ("mine/scan".to_string(), Form::Scan),
            ("mine/other-scan".to_string(), Form::Scan),
        ]);
        let twins = twins(&base, &scans);
        assert_eq!(twins.len(), 2);
        assert!(twins.iter().any(|t| t.slug == "mine/other-scan"));
    }
}
