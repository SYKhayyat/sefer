//! Smart mode climbs the proximity rung even when no form rung changed a word.
//!
//! Smart's baseline is the *form* rungs, and the proximity rung is climbed only
//! after the widened search finds nothing. A query whose words have no other
//! form must still reach that rung: returning the literal zero early turned
//! *the engine found nothing* into *the engine did not look*.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use girsa_corpus::import::{Segment, SegmentKind};
use girsa_corpus::segment::{Ordinal, SegmentId};
use girsa_search::index::SearchIndex;
use girsa_search::ladder::Rung;
use girsa_search::smart::Smart;
use girsa_search::torat_emet::{Match, Query, Together};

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
        .add(&segment(1, "ב א"), &[])
        .expect("adding a segment");
    writer.commit().expect("committing");
    index.reload().expect("reloading");
    index
}

#[test]
fn smart_mode_widens_a_phrase_when_no_form_rung_changes_the_words() {
    let index = loaded();
    // One-letter words have no other form, no ending, no spelling and no
    // abbreviation; the baseline therefore changes nothing at all. The two
    // words are in the segment reversed, so the literal phrase is a zero and
    // the proximity rung is the one that finds them.
    let query = Query::new("א ב")
        .matching(Match::Contains)
        .together(Together::Phrase);
    let literal = index.search(&query).expect("a literal search");
    assert_eq!(literal.total, 0, "the literal phrase is not in the shelf");

    let answered = Smart::new(query).run(&index).expect("a smart search");
    assert_eq!(
        answered.found.total, 1,
        "Smart returned the literal zero without climbing proximity: {answered:?}"
    );
    assert!(
        answered.applied.contains(&Rung::Proximity),
        "the rung that found it is not reported: {:?}",
        answered.applied
    );
}
