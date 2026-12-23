//! #50 — witnesses and translations as classes over units.
//!
//! A witness is a manuscript or printing selected the way a commentary class is
//! selected, and *"show me what this daf looks like in witness X"* is a lawful
//! query through the `Standing` the base text already has. A translation is a
//! companion class, chosen a language at a time. These tests pin:
//!
//! 1. every unit is bound to an anchor (a permanent segment id) and every row
//!    carries its provenance — the file's own `version`, the row's or file's
//!    `source`, and a licence where one is stated;
//! 2. a witness answers `Told` / `Silent` / `NoSuchWitness` as three different
//!    answers, and so does a translation language;
//! 3. a unit anchored at a segment that has since been cut into pieces still
//!    speaks for its pieces;
//! 4. a registry that does not say what kind, which language, where from, or
//!    what words is refused whole.
//!
//! Everything here is obviously fake — `fake-…` ids, `FAKE-…` texts — and no
//! text, witness reading or translation is invented.

// A panic in a test is a failure report.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use girsa_corpus::segment::SegmentId;
use girsa_corpus::standing::Standing;
use girsa_corpus::translation::{
    self, Answer as TranslationAnswer, Refused as TranslationRefused, Translations,
};
use girsa_corpus::witness::{Answer as WitnessAnswer, Kind, Refused as WitnessRefused, Witnesses};

const WITNESSES: &str = r#"{
  "version": "fake-witnesses-1",
  "source": "a fake witness register, for tests",
  "license": "fake-licence",
  "witnesses": [
    {
      "id": "fake-witness-a",
      "he_title": "עדות בדויה א",
      "en_title": "Fake Witness A",
      "kind": "manuscript",
      "shelfmark": "fake shelf 1",
      "units": [
        { "at": "girsa:fake-sefer/1:1#1", "text": "FAKE-WITNESS-TEXT-A1" },
        { "at": "girsa:fake-sefer/1:1#2", "text": "FAKE-WITNESS-TEXT-A2" }
      ]
    },
    {
      "id": "fake-witness-b",
      "he_title": "דפוס בדוי ב",
      "kind": "printing",
      "source": "a fake printing sheet, for tests",
      "units": [
        { "at": "girsa:fake-sefer/1:1#1", "text": "FAKE-WITNESS-TEXT-B1" },
        { "at": "girsa:other-fake-sefer/1:1#1", "text": "FAKE-WITNESS-TEXT-B-OTHER" }
      ]
    }
  ]
}"#;

const TRANSLATIONS: &str = r#"{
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
      "units": [
        { "at": "girsa:fake-sefer/1:1#1", "text": "FAKE-TRANSLATION-TEXT-EN" }
      ]
    },
    {
      "id": "fake-translation-arc",
      "language": "arc",
      "he_title": "תרגום בדוי ארמי",
      "source": "a fake Aramaic sheet, for tests",
      "units": [
        { "at": "girsa:fake-sefer/1:1#1", "text": "FAKE-TRANSLATION-TEXT-ARC" }
      ]
    }
  ]
}"#;

fn place(path: &str) -> SegmentId {
    path.parse().expect("a segment id")
}

fn here(at: &SegmentId) -> Standing {
    Standing::just(at.clone())
}

// --------------------------------------------------------------- witnesses

#[test]
fn a_witness_is_a_class_over_the_units_of_one_sefer() {
    let file = Witnesses::read(WITNESSES).expect("the register reads");
    assert_eq!(file.version(), "fake-witnesses-1");
    let classes = file.classes_on("fake-sefer");
    assert_eq!(classes.len(), 2);
    assert_eq!(classes[0].class, "fake-witness-a");
    assert_eq!(classes[0].name, "עדות בדויה א");
    assert_eq!(classes[0].kind, Kind::Manuscript);
    assert_eq!(classes[0].shelfmark.as_deref(), Some("fake shelf 1"));
    assert_eq!(classes[0].units, 2);
    assert_eq!(classes[1].class, "fake-witness-b");
    assert_eq!(classes[1].kind, Kind::Printing);
    assert_eq!(
        classes[1].units, 1,
        "only one of its units is in this sefer"
    );
}

#[test]
fn what_a_witness_reads_at_a_place_carries_its_provenance() {
    let file = Witnesses::read(WITNESSES).expect("the register reads");
    let at = place("girsa:fake-sefer/1:1#1");
    let WitnessAnswer::Told {
        witness,
        name,
        kind,
        seen,
    } = file.at("fake-witness-a", &here(&at))
    else {
        panic!("the witness reads this place");
    };
    assert_eq!(witness, "fake-witness-a");
    assert_eq!(name, "עדות בדויה א");
    assert_eq!(kind, Kind::Manuscript);
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].at, at);
    assert_eq!(seen[0].anchor, at);
    assert_eq!(seen[0].text, "FAKE-WITNESS-TEXT-A1");
    assert_eq!(
        seen[0].provenance.source,
        "a fake witness register, for tests"
    );
    assert_eq!(seen[0].provenance.edition, "fake-witnesses-1");
    assert_eq!(seen[0].provenance.license.as_deref(), Some("fake-licence"));

    // A witness that does not read here is silent; a witness nobody has is a
    // different answer.
    let elsewhere = place("girsa:fake-sefer/1:1#9");
    assert!(matches!(
        file.at("fake-witness-a", &here(&elsewhere)),
        WitnessAnswer::Silent { .. }
    ));
    assert_eq!(
        file.at("fake-witness-zzz", &here(&at)),
        WitnessAnswer::NoSuchWitness
    );
}

#[test]
fn a_witness_unit_anchored_at_a_cut_parent_still_speaks_for_its_pieces() {
    let register = r#"{
      "version": "fake-witnesses-1",
      "source": "a fake witness register, for tests",
      "witnesses": [
        {
          "id": "fake-witness-a",
          "he_title": "עדות בדויה א",
          "kind": "manuscript",
          "units": [
            { "at": "girsa:fake-sefer/1:1#7", "text": "FAKE-WITNESS-TEXT-7" }
          ]
        }
      ]
    }"#;
    let file = Witnesses::read(register).expect("the register reads");
    let piece = place("girsa:fake-sefer/1:1#7.1");
    let standing = Standing::derived(&piece, |id| id == &piece, |_| Vec::new());
    let WitnessAnswer::Told { seen, .. } = file.at("fake-witness-a", &standing) else {
        panic!("the cut parent's unit speaks for the piece");
    };
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].text, "FAKE-WITNESS-TEXT-7");
    assert_eq!(seen[0].at, piece, "the live place");
    assert_eq!(
        seen[0].anchor,
        place("girsa:fake-sefer/1:1#7"),
        "and the anchor as the register wrote it"
    );
}

#[test]
fn a_witness_register_that_does_not_say_what_kind_or_where_from_is_refused() {
    let no_version = r#"{"source": "a register", "witnesses": []}"#;
    assert_eq!(
        Witnesses::read(no_version).unwrap_err(),
        WitnessRefused::NoVersion
    );
    let no_kind = r#"{"version": "1", "source": "a register", "witnesses": [
        {"id": "fake-w", "he_title": "עדות בדויה", "units": []}
    ]}"#;
    assert_eq!(
        Witnesses::read(no_kind).unwrap_err(),
        WitnessRefused::KindMissing {
            id: "fake-w".to_string()
        }
    );
    let unknown_kind = r#"{"version": "1", "source": "a register", "witnesses": [
        {"id": "fake-w", "he_title": "עדות בדויה", "kind": "scroll", "units": []}
    ]}"#;
    assert_eq!(
        Witnesses::read(unknown_kind).unwrap_err(),
        WitnessRefused::UnknownKind {
            id: "fake-w".to_string(),
            kind: "scroll".to_string()
        }
    );
    let no_source = r#"{"version": "1", "witnesses": [
        {"id": "fake-w", "he_title": "עדות בדויה", "kind": "manuscript", "units": []}
    ]}"#;
    assert_eq!(
        Witnesses::read(no_source).unwrap_err(),
        WitnessRefused::NoSource {
            id: "fake-w".to_string()
        }
    );
    let bad_anchor = r#"{"version": "1", "source": "a register", "witnesses": [
        {"id": "fake-w", "he_title": "עדות בדויה", "kind": "manuscript",
         "units": [{"at": "not a segment", "text": "FAKE-WITNESS-TEXT"}]}
    ]}"#;
    assert!(matches!(
        Witnesses::read(bad_anchor),
        Err(WitnessRefused::BadAnchor { id, .. }) if id == "fake-w"
    ));
    let no_words = r#"{"version": "1", "source": "a register", "witnesses": [
        {"id": "fake-w", "he_title": "עדות בדויה", "kind": "manuscript",
         "units": [{"at": "girsa:fake-sefer/1:1#1", "text": "   "}]}
    ]}"#;
    assert!(matches!(
        Witnesses::read(no_words),
        Err(WitnessRefused::NoWords { id, .. }) if id == "fake-w"
    ));
    let two_at_one = r#"{"version": "1", "source": "a register", "witnesses": [
        {"id": "fake-w", "he_title": "עדות בדויה", "kind": "manuscript",
         "units": [
           {"at": "girsa:fake-sefer/1:1#1", "text": "FAKE-WITNESS-TEXT-1"},
           {"at": "girsa:fake-sefer/1:1#1", "text": "FAKE-WITNESS-TEXT-2"}
         ]}
    ]}"#;
    assert!(matches!(
        Witnesses::read(two_at_one),
        Err(WitnessRefused::TwoAtOnePlace { id, .. }) if id == "fake-w"
    ));
    let twice = r#"{"version": "1", "source": "a register", "witnesses": [
        {"id": "fake-w", "he_title": "עדות בדויה", "kind": "manuscript", "units": []},
        {"id": "fake-w", "he_title": "עדות בדויה", "kind": "printing", "units": []}
    ]}"#;
    assert_eq!(
        Witnesses::read(twice).unwrap_err(),
        WitnessRefused::DuplicateId {
            id: "fake-w".to_string()
        }
    );
}

// ------------------------------------------------------------ translations

#[test]
fn a_translation_is_a_companion_class_in_a_language_the_file_names() {
    let file = Translations::read(TRANSLATIONS).expect("the register reads");
    assert_eq!(file.version(), "fake-translations-1");
    assert_eq!(
        file.languages()
            .iter()
            .map(|language| language.code.as_str())
            .collect::<Vec<_>>(),
        ["en", "arc"]
    );
    assert_eq!(file.language_name("en"), Some("English"));
    assert_eq!(file.language_name("fr"), None);
    let classes = file.classes_on("fake-sefer");
    assert_eq!(classes.len(), 2);
    assert_eq!(classes[0].id, "fake-translation-en");
    assert_eq!(classes[0].language, "en");
    assert_eq!(classes[0].language_name, "English");
    assert_eq!(classes[0].translator.as_deref(), Some("a fake translator"));
    assert_eq!(classes[1].language_name, "Aramaic");
    assert_eq!(
        file.in_language("EN").len(),
        1,
        "a code is matched in any case"
    );
}

#[test]
fn a_translation_language_at_a_place_is_told_silent_or_unknown() {
    let file = Translations::read(TRANSLATIONS).expect("the register reads");
    let at = place("girsa:fake-sefer/1:1#1");
    let TranslationAnswer::Told {
        language,
        language_name,
        said,
    } = file.at(&here(&at), "en")
    else {
        panic!("English is named and speaks here");
    };
    assert_eq!(language, "en");
    assert_eq!(language_name, "English");
    assert_eq!(said.len(), 1);
    assert_eq!(said[0].translation, "fake-translation-en");
    assert_eq!(said[0].title, "תרגום בדוי");
    assert_eq!(said[0].text, "FAKE-TRANSLATION-TEXT-EN");
    assert_eq!(said[0].at, at);
    assert_eq!(
        said[0].provenance.source,
        "a fake translation register, for tests"
    );
    assert_eq!(said[0].provenance.edition, "fake-translations-1");
    assert_eq!(said[0].provenance.license.as_deref(), Some("fake-licence"));

    // The Aramaic translation names its own source, and does not borrow the
    // file's.
    let TranslationAnswer::Told { said, .. } = file.at(&here(&at), "arc") else {
        panic!("Aramaic speaks here too");
    };
    assert_eq!(said[0].provenance.source, "a fake Aramaic sheet, for tests");

    let elsewhere = place("girsa:fake-sefer/1:1#9");
    assert!(matches!(
        file.at(&here(&elsewhere), "en"),
        TranslationAnswer::Silent { .. }
    ));
    assert_eq!(
        file.at(&here(&at), "fr"),
        TranslationAnswer::NoSuchLanguage {
            language: "fr".to_string()
        }
    );
}

#[test]
fn a_translation_unit_anchored_at_a_cut_parent_still_speaks_for_its_pieces() {
    let register = r#"{
      "version": "fake-translations-1",
      "source": "a fake translation register, for tests",
      "languages": [ { "code": "en", "name": "English" } ],
      "translations": [
        {
          "id": "fake-translation-en",
          "language": "en",
          "he_title": "תרגום בדוי",
          "units": [ { "at": "girsa:fake-sefer/1:1#7", "text": "FAKE-TRANSLATION-TEXT" } ]
        }
      ]
    }"#;
    let file = Translations::read(register).expect("the register reads");
    let piece = place("girsa:fake-sefer/1:1#7.1");
    let standing = Standing::derived(&piece, |id| id == &piece, |_| Vec::new());
    let TranslationAnswer::Told { said, .. } = file.at(&standing, "en") else {
        panic!("the cut parent's unit speaks for the piece");
    };
    assert_eq!(said.len(), 1);
    assert_eq!(said[0].at, piece);
    assert_eq!(said[0].anchor, place("girsa:fake-sefer/1:1#7"));
}

#[test]
fn a_translation_register_that_does_not_say_which_language_or_where_from_is_refused() {
    let no_version = r#"{"source": "a register", "languages": [], "translations": []}"#;
    assert_eq!(
        Translations::read(no_version).unwrap_err(),
        TranslationRefused::NoVersion
    );
    let unknown_language = r#"{"version": "1", "source": "a register",
        "languages": [ { "code": "en", "name": "English" } ],
        "translations": [
          { "id": "fake-t", "language": "fr", "he_title": "תרגום בדוי", "units": [] }
        ]}"#;
    assert_eq!(
        Translations::read(unknown_language).unwrap_err(),
        TranslationRefused::UnknownLanguage {
            id: "fake-t".to_string(),
            language: "fr".to_string()
        }
    );
    let no_language = r#"{"version": "1", "source": "a register",
        "languages": [ { "code": "en", "name": "English" } ],
        "translations": [
          { "id": "fake-t", "he_title": "תרגום בדוי", "units": [] }
        ]}"#;
    assert_eq!(
        Translations::read(no_language).unwrap_err(),
        TranslationRefused::LanguageMissing {
            id: "fake-t".to_string()
        }
    );
    let duplicate_language = r#"{"version": "1", "source": "a register",
        "languages": [
           { "code": "en", "name": "English" },
           { "code": "en", "name": "Another English" }
        ],
        "translations": []}"#;
    assert_eq!(
        Translations::read(duplicate_language).unwrap_err(),
        TranslationRefused::DuplicateLanguage {
            code: "en".to_string()
        }
    );
    let no_source = r#"{"version": "1",
        "languages": [ { "code": "en", "name": "English" } ],
        "translations": [
          { "id": "fake-t", "language": "en", "he_title": "תרגום בדוי", "units": [] }
        ]}"#;
    assert_eq!(
        Translations::read(no_source).unwrap_err(),
        TranslationRefused::NoSource {
            id: "fake-t".to_string()
        }
    );
    let no_words = r#"{"version": "1", "source": "a register",
        "languages": [ { "code": "en", "name": "English" } ],
        "translations": [
          { "id": "fake-t", "language": "en", "he_title": "תרגום בדוי",
            "units": [ { "at": "girsa:fake-sefer/1:1#1", "text": "" } ] }
        ]}"#;
    assert!(matches!(
        Translations::read(no_words),
        Err(TranslationRefused::NoWords { id, .. }) if id == "fake-t"
    ));
    let bad_anchor = r#"{"version": "1", "source": "a register",
        "languages": [ { "code": "en", "name": "English" } ],
        "translations": [
          { "id": "fake-t", "language": "en", "he_title": "תרגום בדוי",
            "units": [ { "at": "not a segment", "text": "FAKE-TRANSLATION-TEXT" } ] }
        ]}"#;
    assert!(matches!(
        Translations::read(bad_anchor),
        Err(TranslationRefused::BadAnchor { id, .. }) if id == "fake-t"
    ));
    let twice = r#"{"version": "1", "source": "a register",
        "languages": [ { "code": "en", "name": "English" } ],
        "translations": [
          { "id": "fake-t", "language": "en", "he_title": "תרגום בדוי", "units": [] },
          { "id": "fake-t", "language": "en", "he_title": "תרגום בדוי", "units": [] }
        ]}"#;
    assert_eq!(
        Translations::read(twice).unwrap_err(),
        TranslationRefused::DuplicateId {
            id: "fake-t".to_string()
        }
    );
}

/// A translation is its own lane, not a commentary and not a witness.
///
/// The three registries do not read one another's rows and a translation
/// registry does not put anything on the shelf of works.
#[test]
fn the_three_registries_are_three_files() {
    assert_eq!(girsa_corpus::witness::FILE, "witnesses.json");
    assert_eq!(girsa_corpus::variant::FILE, "variants.json");
    assert_eq!(translation::FILE, "translations.json");
}
