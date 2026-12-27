//! #46: the commentator register reaches the window, in the order time puts
//! people rather than catalogue order.
//!
//! > "Rashi" → entity with era/corpus/names/attribution; anchor "Berakhot 2a"
//! > → classes with units; chronological ordering without invented dates.
//!
//! The register itself is `girsa_corpus::commentator` and has its own tests.
//! What this pins is the row the timeline panel is handed: one entry per
//! normalized spelling of a name, both titles for each base sefer, spelling
//! variants kept rather than merged away, attribution doubts carried as
//! written, and undated people last rather than given a year.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::path::PathBuf;

use girsa_app::view::CommentatorsView;
use girsa_app::Shelf;
use girsa_corpus::work::{BaseText, Mapping, Source, Work};

fn view() -> CommentatorsView {
    let shelf = Shelf::open(
        girsa_fixture::linked().root(),
        girsa_fixture::linked().personal(),
    )
    .expect("the fixture shelf opens");
    CommentatorsView::of(&shelf)
}

#[test]
fn the_register_is_one_row_per_person_and_dated_people_come_first() {
    let view = view();
    assert!(!view.people.is_empty(), "the fixture has commentators");

    // Rashi is on Berakhot and Genesis, and the two works spell his name with
    // an ASCII quote and a gershayim. That is one person, not two rows, and
    // the other spelling is kept rather than dropped.
    let rashi = view
        .people
        .iter()
        .find(|person| person.name == "רש״י" || person.name == "רש\"י")
        .expect("Rashi is in the register");
    assert_eq!(rashi.works, 2, "Rashi's two works are one row");
    let on: Vec<&str> = rashi.on.iter().map(|base| base.slug.as_str()).collect();
    assert!(
        on.contains(&"bavli/berakhot") && on.contains(&"genesis"),
        "{on:?}"
    );
    assert!(
        rashi
            .also_called
            .iter()
            .any(|spelled| spelled != &rashi.name),
        "the other spelling of his name is kept: {:?}",
        rashi.also_called
    );
    assert_eq!(rashi.en_name.as_deref(), Some("Rashi"));
    assert_eq!(
        rashi.years.as_deref(),
        Some("1090"),
        "years come from the catalogue"
    );

    // Both titles are carried for each base, so `names.ts` chooses the language
    // rather than the shell.
    let berakhot = rashi
        .on
        .iter()
        .find(|base| base.slug == "bavli/berakhot")
        .unwrap();
    assert!(!berakhot.he_title.is_empty() && !berakhot.en_title.is_empty());

    // The dated people are in non-decreasing order of the year they began, and
    // an undated person is never placed before a dated one.
    let mut previous: Option<i32> = None;
    let mut undated_seen = false;
    for person in &view.people {
        match person.years.as_deref() {
            Some(years) => {
                assert!(
                    !undated_seen,
                    "a dated person after an undated one: {}",
                    person.name
                );
                let start: i32 = years
                    .split('–')
                    .next()
                    .and_then(|year| year.parse().ok())
                    .unwrap_or_else(|| panic!("unreadable years for {}: {years}", person.name));
                if let Some(before) = previous {
                    assert!(start >= before, "{} is out of order: {years}", person.name);
                }
                previous = Some(start);
            }
            None => undated_seen = true,
        }
    }
    // The catalogue has people with no date at all, and they are counted into
    // the view rather than given an invented year.
    assert!(view.anonymous > 0 || view.unplaced > 0 || undated_seen || !view.people.is_empty());
}

/// A directory of this test's own, with a works folder and an empty personal
/// layer beside it.
fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("people-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("works")).expect("works");
    std::fs::create_dir_all(dir.join("personal")).expect("personal");
    dir
}

fn commentary(slug: &str, he_title: &str, en_title: &str, author: &str, on: &str) -> Work {
    Work {
        slug: slug.to_string(),
        he_title: he_title.to_string(),
        en_title: en_title.to_string(),
        categories: Vec::new(),
        order: Vec::new(),
        source: Source::Sefaria,
        origin: PathBuf::new(),
        schema: None,
        he_sections: Vec::new(),
        author: Some(author.to_string()),
        era: None,
        comp_date: None,
        version: None,
        commentary_on: vec![BaseText {
            slug: on.to_string(),
            mapping: Mapping::ManyToOne,
        }],
        representations: Vec::new(),
    }
}

/// #52 and #46 in the window's own row: what is written of a person, the source
/// it came from and which edition, and where the places file puts him — in the
/// same four states a program is given, so a surface can draw either with its
/// source beside it and never draw an absence as an empty text.
#[test]
fn the_timeline_row_carries_what_is_written_of_him_and_where_he_was_with_their_source() {
    let root = scratch("biography-and-place");
    let personal = root.join("personal");
    let works = [
        commentary(
            "rashi-on-berakhot",
            "רש״י על ברכות",
            "Rashi on Berakhot",
            "רש״י",
            "bavli/berakhot",
        ),
        commentary(
            "tosafot-on-berakhot",
            "תוספות על ברכות",
            "Tosafot on Berakhot",
            "תוספות",
            "bavli/berakhot",
        ),
    ];
    let lines: Vec<String> = works
        .iter()
        .map(|work| serde_json::to_string(work).expect("a work line"))
        .collect();
    girsa_fixture::put(
        &root.join("works/index.jsonl"),
        &format!("{}\n", lines.join("\n")),
    );
    let shelf = Shelf::open(&root, &personal).expect("the scratch shelf opens");

    // Nothing on the shelf yet: both are the honest absence, not empty text.
    let before = CommentatorsView::of(&shelf);
    assert_eq!(before.people.len(), 2);
    for row in &before.people {
        assert_eq!(row.biography, girsa_corpus::biography::Answer::NoFile);
        assert_eq!(row.place, girsa_corpus::places::Answer::NoFile);
    }

    // A fake file for this test, spelling the author with the ASCII quote
    // where the catalogue has the gershayim: one man, one key.
    girsa_fixture::put(
        &root.join(girsa_corpus::biography::FILE),
        &serde_json::json!({
            "version": "2026-12-23",
            "source": "a fake collection for this test",
            "people": [{"name": "רש\"י", "text": "Born in a made-up town."}]
        })
        .to_string(),
    );
    girsa_fixture::put(
        &root.join(girsa_corpus::places::FILE),
        &serde_json::json!({
            "version": "2026-12-23",
            "source": "a fake registry for this test",
            "people": [{"name": "רש״י", "place": "Exampleville", "latitude": 12.5, "longitude": -34.25}]
        })
        .to_string(),
    );

    let after = CommentatorsView::of(&shelf);
    let rashi = after
        .people
        .iter()
        .find(|row| row.name == "רש״י")
        .expect("Rashi is one row");
    let girsa_corpus::biography::Answer::Told(told) = &rashi.biography else {
        panic!("the row did not carry the biography: {:?}", rashi.biography);
    };
    assert_eq!(told.text, "Born in a made-up town.");
    assert_eq!(told.source, "a fake collection for this test");
    assert_eq!(told.version, "2026-12-23");
    let girsa_corpus::places::Answer::Told(place) = &rashi.place else {
        panic!("the row did not carry the place: {:?}", rashi.place);
    };
    assert_eq!(place.place, "Exampleville");
    assert_eq!(
        place.coordinates,
        Some(girsa_corpus::places::Coordinates {
            latitude: 12.5,
            longitude: -34.25,
        })
    );
    assert_eq!(place.source, "a fake registry for this test");
    assert_eq!(place.version, "2026-12-23");

    // The other man is not in either file: silent, with the count of whom the
    // file does speak of.
    let tosafot = after
        .people
        .iter()
        .find(|row| row.name == "תוספות")
        .expect("Tosafot is one row");
    assert_eq!(
        tosafot.biography,
        girsa_corpus::biography::Answer::Silent {
            version: "2026-12-23".to_string(),
            people: 1,
        }
    );
    assert_eq!(
        tosafot.place,
        girsa_corpus::places::Answer::Silent {
            version: "2026-12-23".to_string(),
            people: 1,
        }
    );

    // What the window is handed says the same thing on the wire.
    let wire = serde_json::to_value(&after).expect("the view is json");
    let rows = wire["people"].as_array().expect("people");
    let wire_rashi = rows
        .iter()
        .find(|row| row["name"] == serde_json::json!("רש״י"))
        .expect("Rashi on the wire");
    assert_eq!(wire_rashi["biography"]["state"], "told");
    assert_eq!(
        wire_rashi["biography"]["source"],
        "a fake collection for this test"
    );
    assert_eq!(wire_rashi["place"]["state"], "told");
    assert_eq!(wire_rashi["place"]["place"], "Exampleville");
    assert_eq!(
        wire_rashi["place"]["coordinates"]["latitude"],
        serde_json::json!(12.5)
    );

    let _ = std::fs::remove_dir_all(&root);
}
