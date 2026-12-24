//! The gershayim rung's other direction reaches a trailing geresh too.
//!
//! Its rule for highlighting already accepted any term whose geresh or
//! gershayim were bare — `תוספ'` and `תוספ` are the same word to it — while
//! the pattern the index was asked matched a quote only *between* letters.
//! The two descriptions of one rule disagreed, and the search missed the word
//! the highlighter would have marked.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use girsa_corpus::import::{Segment, SegmentKind};
use girsa_corpus::segment::{Ordinal, SegmentId};
use girsa_hebrew::VariantKind;
use girsa_search::index::SearchIndex;
use girsa_search::ladder::{Rung, Widened};
use girsa_search::torat_emet::Query;

fn segment(n: u32, text: &str) -> Segment {
    Segment {
        id: SegmentId::new(
            "shas",
            vec![n.to_string(), "1".to_string()],
            Ordinal::root(n),
        ),
        kind: SegmentKind::Text,
        text: text.to_string(),
        anchors: Vec::new(),
    }
}

fn loaded() -> SearchIndex {
    let index = SearchIndex::in_memory().expect("an index in memory");
    let mut writer = index.writer().expect("a writer");
    writer
        .add(&segment(1, "תוספ' שם"), &[])
        .expect("adding a segment");
    writer.commit().expect("committing");
    index.reload().expect("reloading");
    index
}

#[test]
fn a_trailing_geresh_is_reached_by_the_rule_that_would_mark_it() {
    let index = loaded();
    let widened = Widened::new(
        Query::new("תוספ"),
        [Rung::Forms(VariantKind::GershayimDropped)],
    );
    let found = index.search_widened(&widened).expect("a widened search");
    assert_eq!(
        found.total, 1,
        "the trailing geresh was not reached by the pattern: {found:?}"
    );
    let hit = found.hits.first().expect("the hit");
    let marks = found.marks(hit);
    assert!(
        marks
            .iter()
            .any(|(start, end)| &hit.text[*start..*end] == "תוספ'"),
        "the word that answered is not the one marked: {marks:?}"
    );
}
