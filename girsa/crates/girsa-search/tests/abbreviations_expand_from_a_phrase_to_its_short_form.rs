//! The abbreviation rung runs in both directions across a written phrase.
//!
//! `girsa-hebrew`'s table is symmetric, but the index applies it one typed word
//! at a time. A phrase written out — `שולחן ערוך` — is two positions, and
//! neither word alone is in the table; the short form `שו"ע` on the page was
//! therefore unreachable from the long form that produced it.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use girsa_corpus::import::{Segment, SegmentKind};
use girsa_corpus::segment::{Ordinal, SegmentId};
use girsa_hebrew::VariantKind;
use girsa_search::index::SearchIndex;
use girsa_search::ladder::Rung;
use girsa_search::smart::Smart;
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
        .add(&segment(1, "וכן פסק שו\"ע שם"), &[])
        .expect("adding a segment");
    writer.commit().expect("committing");
    index.reload().expect("reloading");
    index
}

#[test]
fn a_written_out_abbreviation_is_offered_its_short_form() {
    let index = loaded();
    let typed = Query::new("שולחן ערוך");
    assert_eq!(
        index.search(&typed).expect("a search").total,
        0,
        "the literal phrase is not on this shelf"
    );

    let offers = index.offers(&typed);
    let abbreviation = offers
        .offers
        .iter()
        .find(|offer| offer.rung == Rung::Forms(VariantKind::AbbreviationExpanded))
        .expect("the short form is reachable from the written-out phrase");
    assert_eq!(abbreviation.count, 1);
}

#[test]
fn smart_mode_finds_the_short_form_of_a_written_out_phrase() {
    let index = loaded();
    let answered = Smart::new(Query::new("שולחן ערוך"))
        .run(&index)
        .expect("a smart search");
    assert_eq!(
        answered.found.total, 1,
        "Smart did not reach the abbreviation: {answered:?}"
    );
}
