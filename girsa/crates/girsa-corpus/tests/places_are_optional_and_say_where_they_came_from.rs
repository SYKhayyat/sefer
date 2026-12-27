//! #46 — a commentator's place is optional data, with provenance when it is
//! there and an honest absence when it is not.
//!
//! The corpus carries no geography. So this is a schema and a loader over a
//! file, exercised here with clearly fake names and places: the test is what
//! the loader refuses and what it carries, not real biography.

// A panic in a test is a failure report.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use girsa_corpus::places::{self, Answer, Coordinates, Places, Refused};

const TWO_PEOPLE: &str = r#"{
    "version": "2026-12-22",
    "source": "a fake registry for this test",
    "people": [
        {"name": "Test Person", "place": "Exampleville", "latitude": 12.5, "longitude": -34.25},
        {"name": "Another Person", "place": "Nowhere", "source": "another fake registry"}
    ]
}"#;

fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("places-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a directory for the shelf");
    dir
}

#[test]
fn a_place_carries_its_source_and_edition_and_coordinates_are_optional() {
    let file = Places::read(TWO_PEOPLE).expect("the file reads");
    assert_eq!(file.len(), 2);

    let first = file.of("Test Person").expect("in the file");
    assert_eq!(first.place, "Exampleville");
    assert_eq!(
        first.coordinates,
        Some(Coordinates {
            latitude: 12.5,
            longitude: -34.25,
        })
    );
    assert_eq!(first.source, "a fake registry for this test");
    assert_eq!(first.version, "2026-12-22");

    let second = file.of("Another Person").expect("in the file");
    assert_eq!(second.place, "Nowhere");
    assert_eq!(second.coordinates, None, "no coordinates is a state");
    assert_eq!(second.source, "another fake registry");
    assert_eq!(second.version, "2026-12-22");
}

#[test]
fn the_join_is_the_registers_key_and_no_nearer_name() {
    // The fake name carries a gershayim in one spelling and an ASCII quote in
    // the other, the way the register's own names do.
    let file = Places::read(
        r#"{"version":"1","source":"a fake registry","people":[
            {"name":"אב״ג","place":"Nowhere"}
        ]}"#,
    )
    .expect("reads");
    assert!(file.of("אב\"ג").is_some(), "one man, two spellings");
    assert!(file.of("אב").is_none(), "no fuzzy match");
    assert!(file.of("Nobody").is_none());
}

#[test]
fn a_file_that_cannot_say_where_it_came_from_is_refused() {
    let no_version = r#"{"source": "x", "people": [{"name": "A", "place": "B"}]}"#;
    assert_eq!(Places::read(no_version).unwrap_err(), Refused::NoVersion);

    let no_source = r#"{"version": "1", "people": [{"name": "A", "place": "B"}]}"#;
    assert_eq!(
        Places::read(no_source).unwrap_err(),
        Refused::NoSource { at: 1 }
    );

    let placeless = r#"{"version": "1", "source": "x", "people": [{"name": "A"}]}"#;
    assert_eq!(
        Places::read(placeless).unwrap_err(),
        Refused::Placeless { at: 1 }
    );

    let nameless = r#"{"version": "1", "source": "x", "people": [{"name": " ", "place": "B"}]}"#;
    assert_eq!(
        Places::read(nameless).unwrap_err(),
        Refused::Nameless { at: 1 }
    );
}

#[test]
fn half_a_coordinate_is_refused_and_two_places_under_one_name_are_both_named() {
    let half = r#"{"version":"1","source":"x","people":[
        {"name":"A","place":"B","latitude":10.0}
    ]}"#;
    assert_eq!(
        Places::read(half).unwrap_err(),
        Refused::HalfCoordinates { at: 1 }
    );

    let off = r#"{"version":"1","source":"x","people":[
        {"name":"A","place":"B","latitude":91.0,"longitude":0.0}
    ]}"#;
    assert_eq!(
        Places::read(off).unwrap_err(),
        Refused::OffTheMap {
            at: 1,
            latitude: 91.0,
            longitude: 0.0
        }
    );

    let twice = r#"{"version":"1","source":"x","people":[
        {"name":"אב״ג","place":"One"},
        {"name":"אב\"ג","place":"Two"}
    ]}"#;
    let refused = Places::read(twice).unwrap_err();
    assert!(matches!(refused, Refused::Twice { .. }), "{refused:?}");
    assert!(refused.to_string().contains("Two"));
}

#[test]
fn a_shelf_without_the_file_is_no_file_and_a_silent_file_is_not_that() {
    let root = scratch("answers");
    assert_eq!(places::answer(&root, "Test Person"), Answer::NoFile);

    std::fs::write(root.join(places::FILE), TWO_PEOPLE).expect("the fake file writes");
    assert!(matches!(
        places::answer(&root, "Test Person"),
        Answer::Told(_)
    ));
    assert_eq!(
        places::answer(&root, "Nobody"),
        Answer::Silent {
            version: "2026-12-22".to_string(),
            people: 2
        }
    );

    // A refused file is its own state, not an empty answer.
    std::fs::write(root.join(places::FILE), r#"{"people": []}"#).expect("the bad file writes");
    assert!(matches!(
        places::answer(&root, "Test Person"),
        Answer::Unread { .. }
    ));

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_replaced_places_file_is_read_again_on_the_next_question() {
    let root = scratch("cache");
    std::fs::write(root.join(places::FILE), TWO_PEOPLE).expect("the first edition");
    let Answer::Told(first) = places::answer(&root, "Test Person") else {
        panic!("the first edition is read");
    };
    assert_eq!(first.place, "Exampleville");
    assert_eq!(first.version, "2026-12-22");

    // A second question against the same file does not change the answer.
    let Answer::Told(again) = places::answer(&root, "Test Person") else {
        panic!("the first edition is read again");
    };
    assert_eq!(again, first);

    // Replacing the file must not leave the cached edition answering.
    let next = r#"{
        "version": "2026-12-23",
        "source": "a fake registry for this test",
        "people": [{"name": "Test Person", "place": "Elsewhere"}]
    }"#;
    std::fs::write(root.join(places::FILE), next).expect("the second edition");
    let Answer::Told(told) = places::answer(&root, "Test Person") else {
        panic!("the next edition is read");
    };
    assert_eq!(told.place, "Elsewhere");
    assert_eq!(told.version, "2026-12-23");

    // And removing it turns the answer back into *there is no file*, not the
    // last edition the process saw.
    std::fs::remove_file(root.join(places::FILE)).expect("the file goes");
    assert_eq!(places::answer(&root, "Test Person"), Answer::NoFile);
}

#[test]
fn the_places_file_this_tree_ships_is_read_by_the_lookup_with_its_source() {
    // The one real file in `open-data/`, read through the same loader a shelf
    // reads. It is Wikidata's CC0 structured data (see open-data/README.md);
    // the test is that it reads at all, carries its source and edition on every
    // row, and joins by the register's key — not that anyone was anywhere.
    let file = Places::read(include_str!("../../../open-data/places.json"))
        .expect("the shipped places file reads");
    assert_eq!(file.version(), "2026-12-27 wikidata");
    assert_eq!(
        file.len(),
        20,
        "twenty commentators; two left out as unplaceable"
    );
    // The label carries an ASCII quote and the register's spelling a gershayim:
    // one man, two spellings, one entry.
    for spelling in ["רש\u{05f4}י", "רש\"י"] {
        let rashi = file
            .of(spelling)
            .expect("Rashi is in the shipped file by either spelling");
        assert_eq!(rashi.place, "טרואה");
        assert!(rashi.source.contains("Q26456"), "{}", rashi.source);
        assert!(rashi.coordinates.is_some(), "Rashi was given coordinates");
        assert_eq!(rashi.version, "2026-12-27 wikidata");
    }
    // The two people Wikidata could not place are silent, not given a
    // neighbouring place: Chizkuni has no place at all there, and the Alshich
    // has two.
    assert!(file.of("חזקיה בן מנוח").is_none());
    assert!(file.of("משה אלשיך").is_none());
    // Nothing is plotted without both coordinates.
    for person in ["שמואל בן מאיר", "אברהם אבן עזרא", "רמב\"ן", "רד\"ק"]
    {
        assert!(
            file.of(person)
                .is_some_and(|place| place.coordinates.is_some()),
            "{person} was in the table with a place and no map point"
        );
    }
}
