//! `שוע` is how a reader writes `שו"ע` when they do not type the gershayim.
//!
//! `girsa-hebrew`'s abbreviation table says in its own header that
//! `שולחן ערוך`, `שו"ע`, `שוע` and `ש"ע` are one book. The table is keyed on
//! the normalized spelling *with* the gershayim, so the bare typing reached the
//! short form on a page through the gershayim rung and never reached the
//! written-out name, because the abbreviation rung looked it up under a key
//! that still had the marks.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use girsa_corpus::import::{Segment, SegmentKind};
use girsa_corpus::segment::{Ordinal, SegmentId};
use girsa_search::index::SearchIndex;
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
        .add(&segment(1, "כן פסק שולחן ערוך שם"), &[])
        .expect("adding a segment");
    writer.commit().expect("committing");
    index.reload().expect("reloading");
    index
}

#[test]
fn smart_mode_finds_the_written_out_name_from_a_bare_abbreviation() {
    let index = loaded();
    let answered = Smart::new(Query::new("שוע"))
        .run(&index)
        .expect("a smart search");
    assert_eq!(
        answered.found.total, 1,
        "Smart did not reach שולחן ערוך from שוע: {answered:?}"
    );
}

fn loaded_prefixed() -> SearchIndex {
    let index = SearchIndex::in_memory().expect("an index in memory");
    let mut writer = index.writer().expect("a writer");
    writer
        .add(&segment(1, "כן פסק ובשולחן ערוך שם"), &[])
        .expect("adding a segment");
    writer.commit().expect("committing");
    index.reload().expect("reloading");
    index
}

#[test]
fn smart_mode_expands_a_prefixed_abbreviation_onto_the_prefixed_form() {
    // #61: the owner ruled that a written-out name carrying prefix letters
    // expands the same way the unprefixed form does.
    let index = loaded_prefixed();
    let answered = Smart::new(Query::new("ובשוע"))
        .run(&index)
        .expect("a smart search");
    assert_eq!(
        answered.found.total, 1,
        "Smart did not reach ובשולחן ערוך from ובשוע: {answered:?}"
    );
}

#[test]
fn the_abbreviation_table_answers_a_bare_typing() {
    assert!(
        girsa_hebrew::expansions_of("שוע")
            .iter()
            .any(|form| form == "שולחן ערוך"),
        "expansions_of(\"שוע\") = {:?}",
        girsa_hebrew::expansions_of("שוע")
    );
}
