//! #50 — a daf has three lanes beside its own words, kept apart.
//!
//! 1. **Textual variants** and **content notes** are two lanes, not one list:
//!    a variant carries its witnesses and provenance, a note is your own
//!    writing, and nothing here applies a variant to the base text or writes a
//!    correction patch.
//! 2. A **witness** is opened as a class over the units of a sefer, and *"show
//!    me what this daf looks like in witness X"* is asked through the same
//!    `Standing` the base text has.
//! 3. A **translation language** is a reader setting: added beside the text,
//!    shown only when side-by-side is on, hidden and brought back — and the
//!    setting is written to the personal layer, not to the corpus.
//!
//! Every fixture is obviously fake: `fake-…` ids, `FAKE-…` texts, and no text,
//! variant or translation is invented. The shelf and the place are the tree's
//! own (`girsa_fixture::linked()`), so the anchors are real segment ids.

// A panic in a test is a failure report.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

use girsa_app::lanes::{self, LanguageRow, Languages, Loaded, VariantLane, WitnessesSeen};
use girsa_app::shelf::Shelf;
use girsa_corpus::segment::SegmentId;
use girsa_corpus::translation;
use girsa_corpus::variant;
use girsa_corpus::witness::{self, Answer as WitnessAnswer, Kind};
use serde_json::json;

const MISHNAH: &str = "mishnah-berakhot";

fn corpus() -> &'static Path {
    girsa_fixture::linked().root()
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("girsa-lanes-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a scratch directory");
    dir
}

fn write(root: &Path, name: &str, value: &serde_json::Value) {
    std::fs::write(root.join(name), serde_json::to_string(value).expect("json"))
        .expect("the registry is written");
}

/// The first place of the fixture's Mishnah Berakhot, and its words.
fn first_segment(shelf: &Shelf) -> (SegmentId, String) {
    let open = shelf
        .read(MISHNAH)
        .expect("the fixture has Mishnah Berakhot");
    let segment = open.segments.first().expect("it has a segment");
    (segment.id.clone(), segment.text.clone())
}

fn witness_register(at: &SegmentId) -> serde_json::Value {
    json!({
        "version": "fake-witnesses-1",
        "source": "a fake witness register, for tests",
        "witnesses": [{
            "id": "fake-witness-a",
            "he_title": "עדות בדויה א",
            "kind": "manuscript",
            "units": [{ "at": at.to_string(), "text": "FAKE-WITNESS-TEXT" }]
        }]
    })
}

fn variant_sheet(at: &SegmentId, was: &str) -> serde_json::Value {
    json!({
        "version": "fake-variants-1",
        "source": "a fake variant sheet, for tests",
        "rows": [{
            "id": "fake-variant-1",
            "at": at.to_string(),
            "from_char": 0,
            "to_char": was.chars().count(),
            "was": was,
            "reads": "FAKE-READING-A",
            "witnesses": ["fake-witness-a"],
            "source": "the fake sheet's first row"
        }]
    })
}

fn translation_register(at: &SegmentId) -> serde_json::Value {
    json!({
        "version": "fake-translations-1",
        "source": "a fake translation register, for tests",
        "license": "fake-licence",
        "languages": [
            { "code": "en", "name": "English" },
            { "code": "arc", "name": "Aramaic" }
        ],
        "translations": [
            {
                "id": "fake-translation-en",
                "language": "en",
                "he_title": "תרגום בדוי",
                "translator": "a fake translator",
                "units": [{ "at": at.to_string(), "text": "FAKE-TRANSLATION-TEXT-EN" }]
            },
            {
                "id": "fake-translation-arc",
                "language": "arc",
                "he_title": "תרגום בדוי ארמי",
                "source": "a fake Aramaic sheet, for tests",
                "units": [{ "at": at.to_string(), "text": "FAKE-TRANSLATION-TEXT-ARC" }]
            }
        ]
    })
}

// ------------------------------------------------- the two text lanes

#[test]
fn the_variants_lane_and_the_notes_lane_are_two_lanes() {
    let root = scratch("variants-root");
    let personal = scratch("variants-personal");
    let mut shelf = Shelf::open(corpus(), &personal).expect("the fixture shelf opens");
    let (at, text) = first_segment(&shelf);
    let was: String = text.chars().take(4).collect();
    assert_eq!(was.chars().count(), 4, "the fixture's first line has words");
    write(&root, witness::FILE, &witness_register(&at));
    write(&root, variant::FILE, &variant_sheet(&at, &was));
    girsa_app::note_here(
        &mut shelf,
        &at,
        Some("fake note title"),
        "FAKE-NOTE-TEXT-1",
        "the test",
    )
    .expect("the note writes");

    let open = shelf.read(MISHNAH).expect("the sefer opens");
    let standing = open.standing(&at);
    let lanes = lanes::at_with(&root, shelf.notes(), &standing, &text);

    let VariantLane::Read {
        version,
        landed,
        stale,
        unheld,
        checked_against,
    } = &lanes.variants
    else {
        panic!("the variant sheet reads: {:?}", lanes.variants);
    };
    assert_eq!(version, "fake-variants-1");
    assert_eq!(landed.len(), 1);
    assert_eq!(landed[0].variant.id, "fake-variant-1");
    assert_eq!(landed[0].variant.reads, "FAKE-READING-A");
    assert_eq!(landed[0].variant.witnesses, ["fake-witness-a"]);
    assert_eq!((landed[0].from_char, landed[0].to_char), (0, 4));
    assert!(!landed[0].moved, "the anchor's words are where they were");
    assert!(stale.is_empty());
    assert!(unheld.is_empty());
    assert_eq!(
        checked_against,
        &WitnessesSeen::Checked {
            version: "fake-witnesses-1".to_string()
        }
    );

    assert_eq!(lanes.notes.len(), 1);
    assert_eq!(lanes.notes[0].title, "fake note title");
    assert!(lanes.notes[0].note.starts_with("note/"));
    assert_eq!(lanes.notes[0].on.as_slice(), std::slice::from_ref(&at));

    // Two lanes and not one list: the note is in `notes` only, the variant is
    // in `variants` only.
    assert!(lanes
        .notes
        .iter()
        .all(|row| !row.title.contains("FAKE-READING") && !row.note.contains("fake-variant")));
    assert!(landed
        .iter()
        .all(|row| row.variant.reads != "FAKE-NOTE-TEXT-1"));

    // And a variant is a candidate, not an edit: the text is as it was and no
    // correction patch was minted from the reading.
    let again = shelf.read(MISHNAH).expect("the sefer opens again");
    assert_eq!(
        again.segments.first().map(|s| s.text.as_str()),
        Some(text.as_str()),
        "nothing applied a variant to the base text"
    );
    assert_eq!(
        shelf.fixes().all().count(),
        0,
        "a variant is not a correction patch"
    );
}

#[test]
fn a_variant_whose_witness_registry_is_missing_says_the_names_were_not_checked() {
    let root = scratch("variants-no-witnesses");
    let personal = scratch("variants-no-witnesses-personal");
    let shelf = Shelf::open(corpus(), &personal).expect("the fixture shelf opens");
    let (at, text) = first_segment(&shelf);
    let was: String = text.chars().take(4).collect();
    write(&root, variant::FILE, &variant_sheet(&at, &was));
    let open = shelf.read(MISHNAH).expect("the sefer opens");
    let standing = open.standing(&at);

    let VariantLane::Read {
        unheld,
        checked_against,
        ..
    } = lanes::variants_at(&root, &standing, &text)
    else {
        panic!("the variant sheet reads");
    };
    assert!(
        unheld.is_empty(),
        "nothing is called unheld when nothing was checked"
    );
    assert_eq!(
        checked_against,
        WitnessesSeen::NoFile,
        "the lane says the witness names were not checked"
    );
}

// ------------------------------------------------------- witnesses

#[test]
fn a_witness_is_opened_as_a_class_over_the_units_of_a_sefer() {
    let root = scratch("witness-root");
    let personal = scratch("witness-personal");
    let shelf = Shelf::open(corpus(), &personal).expect("the fixture shelf opens");
    let (at, _text) = first_segment(&shelf);
    write(&root, witness::FILE, &witness_register(&at));

    let Loaded::Read {
        version,
        held: classes,
    } = lanes::witnesses_on(&root, MISHNAH)
    else {
        panic!("the witness register reads");
    };
    assert_eq!(version, "fake-witnesses-1");
    assert_eq!(classes.len(), 1);
    assert_eq!(classes[0].class, "fake-witness-a");
    assert_eq!(classes[0].name, "עדות בדויה א");
    assert_eq!(classes[0].kind, Kind::Manuscript);
    assert_eq!(classes[0].units, 1);

    let open = shelf.read(MISHNAH).expect("the sefer opens");
    let standing = open.standing(&at);
    let Loaded::Read { held: answer, .. } = lanes::in_witness(&root, "fake-witness-a", &standing)
    else {
        panic!("the witness register reads");
    };
    let WitnessAnswer::Told { seen, .. } = &answer else {
        panic!("the witness reads this place: {answer:?}");
    };
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].text, "FAKE-WITNESS-TEXT");
    assert_eq!(seen[0].at, at);
    assert_eq!(seen[0].anchor, at);
    assert_eq!(
        seen[0].provenance.source,
        "a fake witness register, for tests"
    );
    assert_eq!(seen[0].provenance.edition, "fake-witnesses-1");

    // A place the witness has no unit for is silent; a witness nobody has is
    // NoSuchWitness.
    assert!(
        open.segments.len() > 1,
        "the fixture sefer has more than one line"
    );
    let elsewhere = open
        .segments
        .get(open.segments.len().saturating_sub(1))
        .expect("the sefer has a last segment");
    let away = open.standing(&elsewhere.id);
    let Loaded::Read { held: silent, .. } = lanes::in_witness(&root, "fake-witness-a", &away)
    else {
        panic!("the witness register reads");
    };
    assert!(
        matches!(silent, WitnessAnswer::Silent { .. }),
        "no unit of fake-witness-a is anchored at the last segment"
    );
    let Loaded::Read { held: unknown, .. } =
        lanes::in_witness(&root, "fake-witness-zzz", &standing)
    else {
        panic!("the witness register reads");
    };
    assert_eq!(unknown, WitnessAnswer::NoSuchWitness);
}

// ------------------------------------------- translations and settings

fn row<'a>(rows: &'a [LanguageRow], code: &str) -> &'a LanguageRow {
    rows.iter()
        .find(|row| match row {
            LanguageRow::Hidden { language }
            | LanguageRow::BesideOff { language }
            | LanguageRow::Unknown { language }
            | LanguageRow::Silent { language, .. }
            | LanguageRow::Told { language, .. } => language == code,
        })
        .expect("a row for the language the reader chose")
}

#[test]
fn a_translation_language_is_added_side_by_side_and_hidden() {
    let root = scratch("translation-root");
    let personal = scratch("translation-personal");
    let shelf = Shelf::open(corpus(), &personal).expect("the fixture shelf opens");
    let (at, _text) = first_segment(&shelf);
    write(&root, translation::FILE, &translation_register(&at));

    // The companion classes on this sefer.
    let Loaded::Read { held: classes, .. } = lanes::translations_on(&root, MISHNAH) else {
        panic!("the translation register reads");
    };
    let ids: Vec<&str> = classes.iter().map(|class| class.id.as_str()).collect();
    assert_eq!(ids, ["fake-translation-en", "fake-translation-arc"]);
    assert_eq!(classes[0].language_name, "English");

    // Fresh reader settings: nothing chosen, side by side off.
    let (mut languages, trouble) = Languages::load(&personal);
    assert!(trouble.is_none());
    assert_eq!(languages, Languages::default());
    assert!(!languages.side_by_side);

    let open = shelf.read(MISHNAH).expect("the sefer opens");
    let standing = open.standing(&at);

    // Add English beside the text — and side-by-side is still off until the
    // reader asks for it, so the language is chosen and nothing is drawn.
    lanes::add_language(&root, &personal, &mut languages, "en")
        .expect("English is a language the register names");
    assert_eq!(languages.chosen, ["en"]);
    assert!(!languages.shows("en"));
    let Loaded::Read { held: rows, .. } = lanes::beside(&root, &languages, &standing) else {
        panic!("the translation register reads");
    };
    assert!(matches!(row(&rows, "en"), LanguageRow::BesideOff { .. }));

    // Side by side on: English is drawn beside the base text, as a unit bound
    // to the anchor with its provenance.
    lanes::set_side_by_side(&personal, &mut languages, true).expect("the setting writes");
    assert!(languages.shows("en"));
    let Loaded::Read { held: rows, .. } = lanes::beside(&root, &languages, &standing) else {
        panic!("the translation register reads");
    };
    let LanguageRow::Told {
        language_name,
        said,
        ..
    } = row(&rows, "en")
    else {
        panic!("English speaks at this place");
    };
    assert_eq!(language_name, "English");
    assert_eq!(said.len(), 1);
    assert_eq!(said[0].translation, "fake-translation-en");
    assert_eq!(said[0].text, "FAKE-TRANSLATION-TEXT-EN");
    assert_eq!(said[0].at, at);
    assert_eq!(said[0].anchor, at);
    assert_eq!(
        said[0].provenance.source,
        "a fake translation register, for tests"
    );
    assert_eq!(said[0].provenance.edition, "fake-translations-1");

    // A second language sits beside it, in the reader's order, and names its
    // own source.
    lanes::add_language(&root, &personal, &mut languages, "arc")
        .expect("Aramaic is a language the register names");
    let Loaded::Read { held: rows, .. } = lanes::beside(&root, &languages, &standing) else {
        panic!("the translation register reads");
    };
    let codes: Vec<&str> = rows
        .iter()
        .map(|row| match row {
            LanguageRow::Told { language, .. }
            | LanguageRow::Silent { language, .. }
            | LanguageRow::Hidden { language }
            | LanguageRow::BesideOff { language }
            | LanguageRow::Unknown { language } => language.as_str(),
        })
        .collect();
    assert_eq!(codes, ["en", "arc"]);
    let LanguageRow::Told { said, .. } = row(&rows, "arc") else {
        panic!("Aramaic speaks at this place");
    };
    assert_eq!(said[0].text, "FAKE-TRANSLATION-TEXT-ARC");
    assert_eq!(said[0].provenance.source, "a fake Aramaic sheet, for tests");

    // Hidden: said as hidden and nothing drawn, and it stays on the chosen list
    // so unhiding brings it back in its old place.
    lanes::hide_language(&root, &personal, &mut languages, "en").expect("hides");
    assert!(!languages.shows("en"));
    assert!(languages.is_hidden("en"));
    let Loaded::Read { held: rows, .. } = lanes::beside(&root, &languages, &standing) else {
        panic!("the translation register reads");
    };
    assert!(matches!(row(&rows, "en"), LanguageRow::Hidden { .. }));
    assert!(matches!(row(&rows, "arc"), LanguageRow::Told { .. }));
    assert!(lanes::unhide_language(&personal, &mut languages, "en").expect("unhides"));
    assert!(languages.shows("en"));
    assert_eq!(languages.chosen, ["en", "arc"], "its old place");

    // Removing a language takes its hidden entry with it.
    assert!(lanes::remove_language(&personal, &mut languages, "arc").expect("removes"));
    assert_eq!(languages.chosen, ["en"]);

    // The setting is the reader's, in their own layer, and it reads back.
    let (read_back, trouble) = Languages::load(&personal);
    assert!(trouble.is_none());
    assert_eq!(read_back, languages);
    assert!(read_back.side_by_side);

    // A language the register does not name is refused by name, with the
    // settings as they were.
    let before = languages.clone();
    let refused = lanes::add_language(&root, &personal, &mut languages, "fr")
        .expect_err("the register names no French");
    assert!(refused.starts_with("no-such"), "a coded refusal: {refused}");
    assert_eq!(languages, before);
}

// --------------------------------------------- what could not be seen

#[test]
fn a_lane_with_no_registry_says_so_and_is_never_shown_as_empty() {
    let empty = scratch("no-registries");
    let personal = scratch("no-registries-personal");
    let mut shelf = Shelf::open(corpus(), &personal).expect("the fixture shelf opens");
    let (at, text) = first_segment(&shelf);

    girsa_app::note_here(
        &mut shelf,
        &at,
        Some("fake note"),
        "FAKE-NOTE-TEXT",
        "the test",
    )
    .expect("the note writes");
    let open = shelf.read(MISHNAH).expect("the sefer opens");
    let standing = open.standing(&at);

    // Through the Shelf-taking call: the notes lane has the note, the variant
    // lane has no file — two fields, two answers.
    let lanes = lanes::at(&shelf, &open, &at);
    assert_eq!(lanes.notes.len(), 1);
    assert_eq!(lanes.notes[0].title, "fake note");
    assert!(matches!(lanes.variants, VariantLane::NoFile));

    assert!(matches!(
        lanes::variants_at(&empty, &standing, &text),
        VariantLane::NoFile
    ));
    assert!(matches!(
        lanes::witnesses_on(&empty, MISHNAH),
        Loaded::NoFile
    ));
    assert!(matches!(
        lanes::translations_on(&empty, MISHNAH),
        Loaded::NoFile
    ));
    assert!(matches!(
        lanes::beside(&empty, &Languages::default(), &standing),
        Loaded::NoFile
    ));

    // A registry file that will not read is said, not shown as an empty lane.
    std::fs::write(empty.join(variant::FILE), "not a registry").expect("written");
    assert!(matches!(
        lanes::variants_at(&empty, &standing, &text),
        VariantLane::Unread { .. }
    ));
    std::fs::write(empty.join(witness::FILE), "not a registry").expect("written");
    assert!(matches!(
        lanes::witnesses_on(&empty, MISHNAH),
        Loaded::Unread { .. }
    ));
    std::fs::write(empty.join(translation::FILE), "not a registry").expect("written");
    assert!(matches!(
        lanes::translations_on(&empty, MISHNAH),
        Loaded::Unread { .. }
    ));
}
