//! #22 items 1–2 — the Aramaic–Hebrew and rashei-tevot dictionaries say where
//! their words came from, and which of four nothings an absent word is.
//!
//! **Every word in these fixtures is invented.** No dictionary ships in this
//! tree and nothing here invents a real gloss or expansion: the fixtures say so
//! in their own text, and the loader is held to the shape and the provenance
//! until a collection is chosen.

// A panic in a test is a failure report.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use serde_json::json;

use girsa_corpus::dictionary::{acronyms, aramaic, Answer, Refused};

/// Three made-up rows under two made-up headwords, the first two the same word
/// with a final kaf and its medial form. Not a dictionary.
const ARAMAIC: &str = r#"{
    "version": "fixture-edition-1",
    "source": "the fixture collection — invented for this test",
    "entries": [
        {"headword": "קקקך", "meaning": "an invented gloss, not a translation"},
        {"headword": "קקקכ", "meaning": "a second invented sense of the same made-up headword", "source": "a second invented source"},
        {"headword": "צצצ", "meaning": "a second made-up headword"}
    ]
}"#;

/// The same made-up acronym written with an ASCII quote and with gershayim.
/// Not a real acronym.
const ACRONYMS: &str = r#"{
    "version": "fixture-edition-2",
    "source": "the acronym fixture — invented for this test",
    "entries": [
        {"headword": "קק\"ק", "meaning": "an invented expansion, not a real acronym"},
        {"headword": "קק״ק", "meaning": "a second invented expansion of the same made-up acronym", "source": "another invented source"}
    ]
}"#;

/// A directory of this test's own, inside the build directory.
fn shelf(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("dictionary-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a directory for the shelf");
    dir
}

#[test]
fn the_words_come_with_their_source_and_the_edition_of_the_file() {
    let file = aramaic::read(ARAMAIC).expect("the fixture reads");
    assert_eq!(file.len(), 3, "every sense is an entry");
    assert_eq!(file.headwords(), 2, "two made-up headwords");
    assert_eq!(file.version(), "fixture-edition-1");

    // Both spellings of the made-up headword are one key, and both senses are
    // kept in the order the file wrote them.
    let senses = file.of("קקקך");
    assert_eq!(senses.len(), 2);
    assert_eq!(senses[0].headword, "קקקך");
    assert_eq!(senses[0].meaning, "an invented gloss, not a translation");
    assert_eq!(
        senses[0].source, "the fixture collection — invented for this test",
        "the file's source, when the entry has none of its own"
    );
    assert_eq!(senses[0].version, "fixture-edition-1");

    // The entry's own source wins over the file's; the edition is still the
    // file's.
    assert_eq!(senses[1].headword, "קקקכ");
    assert_eq!(senses[1].source, "a second invented source");
    assert_eq!(senses[1].version, "fixture-edition-1");
}

#[test]
fn a_word_spelled_another_way_finds_the_same_entry_and_no_nearer_one() {
    let file = aramaic::read(ARAMAIC).expect("the fixture reads");
    // The file wrote the final kaf; the medial form finds the same row.
    assert_eq!(file.of("קקקך").len(), 2);
    assert_eq!(file.of("קקקכ").len(), 2);

    let acronym_file = acronyms::read(ACRONYMS).expect("the acronym fixture reads");
    // Both spellings of gershayim fold to one key.
    assert_eq!(acronym_file.of("קק\"ק").len(), 2);
    assert_eq!(acronym_file.of("קק״ק").len(), 2);

    // One letter away is another word, and is given nothing — not the nearest.
    assert!(file.of("קקקב").is_empty());
    assert!(acronym_file.of("קקק").is_empty());
}

#[test]
fn a_file_that_cannot_say_where_its_words_came_from_is_refused() {
    let no_version = r#"{"source": "invented", "entries": [
        {"headword": "קקקא", "meaning": "an invented gloss"}
    ]}"#;
    assert_eq!(
        aramaic::read(no_version).unwrap_err(),
        Refused::NoVersion {
            file: aramaic::FILE
        }
    );

    let blank_version = r#"{"version": "   ", "source": "invented", "entries": []}"#;
    assert_eq!(
        acronyms::read(blank_version).unwrap_err(),
        Refused::NoVersion {
            file: acronyms::FILE
        }
    );

    // One entry has its own source and the other has none to fall back on.
    let no_source = r#"{"version": "fixture-1", "entries": [
        {"headword": "קקקא", "meaning": "an invented gloss", "source": "invented"},
        {"headword": "צצצ", "meaning": "another invented gloss"}
    ]}"#;
    assert_eq!(
        aramaic::read(no_source).unwrap_err(),
        Refused::NoSource {
            file: aramaic::FILE,
            headword: "צצצ".to_string()
        }
    );
}

#[test]
fn an_entry_with_no_headword_or_no_meaning_is_refused_and_not_skipped() {
    let nameless = r#"{"version": "fixture-1", "source": "invented", "entries": [
        {"headword": "קקקא", "meaning": "an invented gloss"},
        {"headword": "  ", "meaning": "another invented gloss"}
    ]}"#;
    assert_eq!(
        aramaic::read(nameless).unwrap_err(),
        Refused::Nameless {
            file: aramaic::FILE,
            at: 2
        }
    );

    let meaningless = r#"{"version": "fixture-1", "source": "invented", "entries": [
        {"headword": "קקקא", "meaning": "   "}
    ]}"#;
    assert_eq!(
        acronyms::read(meaningless).unwrap_err(),
        Refused::Meaningless {
            file: acronyms::FILE,
            headword: "קקקא".to_string()
        }
    );

    let shape = r#"{"version": "fixture-1", "entries": "not a list"}"#;
    assert!(matches!(
        aramaic::read(shape),
        Err(Refused::Shape { file, .. }) if file == aramaic::FILE
    ));
}

#[test]
fn no_file_a_refused_file_a_silent_file_and_a_told_word_are_four_answers() {
    let root = shelf("four-answers");
    assert_eq!(aramaic::answer(&root, "קקקא"), Answer::NoFile);
    assert_eq!(acronyms::answer(&root, "קקא"), Answer::NoFile);

    std::fs::write(root.join(aramaic::FILE), r#"{"entries": []}"#).expect("the refused file");
    let Answer::Unread { why } = aramaic::answer(&root, "קקקא") else {
        panic!("a refused file is not an absent one, and it is not answered from");
    };
    assert!(
        why.contains("aramaic.json") && why.contains("version"),
        "{why}"
    );
    // Each dictionary is its own file: a refused Aramaic file does not make the
    // acronym dictionary unavailable.
    assert_eq!(acronyms::answer(&root, "קקא"), Answer::NoFile);

    std::fs::write(root.join(aramaic::FILE), ARAMAIC).expect("the aramaic file");
    std::fs::write(root.join(acronyms::FILE), ACRONYMS).expect("the acronym file");

    assert_eq!(
        aramaic::answer(&root, "קקקב"),
        Answer::Silent {
            version: "fixture-edition-1".to_string(),
            entries: 3,
            headwords: 2
        }
    );

    let Answer::Told { version, entries } = aramaic::answer(&root, "קקקך") else {
        panic!("the made-up word is in its file");
    };
    assert_eq!(version, "fixture-edition-1");
    assert_eq!(entries.len(), 2);
    assert_eq!(
        entries[0].source,
        "the fixture collection — invented for this test"
    );

    let Answer::Told {
        version: acronym_version,
        entries: expansions,
    } = acronyms::answer(&root, "קק\"ק")
    else {
        panic!("the made-up acronym is in its own file");
    };
    assert_eq!(acronym_version, "fixture-edition-2");
    assert_eq!(expansions.len(), 2);
    assert_eq!(
        expansions[0].meaning,
        "an invented expansion, not a real acronym"
    );

    // What a program is handed says which of the four it is.
    let told = serde_json::to_value(aramaic::answer(&root, "צצצ")).expect("json");
    assert_eq!(told["state"], json!("told"));
    assert_eq!(told["version"], json!("fixture-edition-1"));
    assert_eq!(
        told["entries"][0]["meaning"],
        json!("a second made-up headword")
    );
    let silent = serde_json::to_value(aramaic::answer(&root, "זזזז")).expect("json");
    assert_eq!(silent["state"], json!("silent"));
    assert_eq!(silent["entries"], json!(3));
    assert_eq!(silent["headwords"], json!(2));
}

#[test]
fn a_replaced_dictionary_is_read_again_on_the_next_question() {
    let root = shelf("cache");
    std::fs::write(root.join(aramaic::FILE), ARAMAIC).expect("the first edition");
    let Answer::Told { version, .. } = aramaic::answer(&root, "צצצ") else {
        panic!("the first edition is read");
    };
    assert_eq!(version, "fixture-edition-1");

    let next = r#"{
        "version": "fixture-edition-9",
        "source": "a later invented edition",
        "entries": [{"headword": "צצצ", "meaning": "the second invented gloss"}]
    }"#;
    std::fs::write(root.join(aramaic::FILE), next).expect("the second edition");
    let Answer::Told { version, entries } = aramaic::answer(&root, "צצצ") else {
        panic!("the next edition is read");
    };
    assert_eq!(version, "fixture-edition-9");
    assert_eq!(entries[0].meaning, "the second invented gloss");

    // And removing the file turns the answer back into *there is no file*, not
    // the last edition the process saw.
    std::fs::remove_file(root.join(aramaic::FILE)).expect("the file goes");
    assert_eq!(aramaic::answer(&root, "צצצ"), Answer::NoFile);
}
