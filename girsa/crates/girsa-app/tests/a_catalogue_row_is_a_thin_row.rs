//! A catalogue row is a thin row (J4).
//!
//! The review's J4 finding: the typeset catalogue grows to a megabyte because
//! every row carries the whole record, and the shelf loads it whole. Girsa's
//! catalogue is local, so the cost is memory rather than bandwidth — but the
//! shape is the same rule: **a shelf row carries identity and status, never the
//! sefer**. Everything else — description, credits, counts, the text — is what
//! the detail panel (`book_details`, A4) asks for when a reader opens it.
//!
//! This holds the row to that shape and to a ceiling far below the full record.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use girsa_app::shelf::Shelf;
use girsa_app::view::Card;

/// The fields a shelf row is allowed to carry, sorted.
const THIN: &[&str] = &[
    "author",
    "categories",
    "en_title",
    "era",
    "he_title",
    "proof",
    "representations",
    "scan",
    "slug",
    "source",
    "status",
];

/// Fields that would make a row the whole sefer, and must never appear on it.
const NOT_ON_A_ROW: &[&str] = &[
    "credits",
    "description",
    "edition",
    "lines",
    "licence",
    "license",
    "links",
    "note",
    "segments",
    "text",
];

#[test]
fn a_catalogue_row_carries_identity_and_status_and_nothing_heavy() {
    let fixture = girsa_fixture::shelf();
    let shelf = Shelf::open(fixture.root(), fixture.personal()).expect("the shelf opens");
    let works = shelf.works();
    assert!(works.len() > 20, "only {} works to check", works.len());

    let mut largest = 0usize;
    for work in works {
        let value = serde_json::to_value(Card::of(work)).expect("a card serialises");
        let row = value.as_object().expect("a card is an object");
        let mut keys: Vec<&str> = row.keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(
            keys, THIN,
            "{} carries a field a shelf row should not",
            work.slug
        );
        for heavy in NOT_ON_A_ROW {
            assert!(
                !row.contains_key(*heavy),
                "{} carries {heavy} on its row",
                work.slug
            );
        }
        let bytes = serde_json::to_vec(&Card::of(work))
            .expect("a card serialises")
            .len();
        largest = largest.max(bytes);
    }
    // A row is a few hundred bytes at most: three titles, a category path, an
    // author and a status. Anything near a kilobyte would mean a record crept
    // back onto the row.
    assert!(
        largest < 1024,
        "the largest catalogue row is {largest} bytes; a thin row stays under 1024"
    );
}
