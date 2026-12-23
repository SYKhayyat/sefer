//! #50 — the textual-variant lane: candidate readings with their witnesses,
//! kept apart from content notes and never applied to the text.
//!
//! A variant's failure mode is silent: a reading placed on the wrong letters
//! looks exactly like one placed on the right ones, and a reading taken for a
//! note or an emendation is the conflation the issue is about. These tests pin:
//!
//! 1. a variant reads with its witnesses and each row's own provenance;
//! 2. it lands by its offsets, follows its words when they move, and is said
//!    **stale** — never placed — when the words are gone or there twice;
//! 3. it re-resolves through a `Standing`: a cut parent's variant still speaks
//!    for its pieces, and an insertion beside the parent does not inherit it;
//! 4. a row that does not say what it reads, replaces no words, names no
//!    witness or names no source is refused whole;
//! 5. a witness no witness registry holds is reported, not dropped.
//!
//! Every fixture here is obviously fake: ids say `fake-`, readings say
//! `FAKE-READING`, and no text, variant or translation is invented.

// A panic in a test is a failure report.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use girsa_corpus::segment::SegmentId;
use girsa_corpus::standing::Standing;
use girsa_corpus::variant::{Refused, Unheld, Variants};
use girsa_corpus::witness::Witnesses;

const SHEET: &str = r#"{
  "version": "fake-variants-1",
  "source": "a fake variant sheet, for tests",
  "rows": [
    {
      "id": "fake-variant-1",
      "at": "girsa:fake-sefer/1:1#1",
      "from_char": 0,
      "to_char": 4,
      "was": "אאאא",
      "reads": "FAKE-READING-A",
      "witnesses": ["fake-witness-a"],
      "source": "the fake sheet's first row"
    },
    {
      "id": "fake-variant-2",
      "at": "girsa:fake-sefer/1:1#1",
      "from_char": 5,
      "to_char": 7,
      "was": "בב",
      "reads": "FAKE-READING-B",
      "witnesses": ["fake-witness-a", "fake-witness-b"]
    }
  ]
}"#;

const WITNESS_REGISTER: &str = r#"{
  "version": "fake-witnesses-1",
  "source": "a fake witness register, for tests",
  "witnesses": [
    {
      "id": "fake-witness-a",
      "he_title": "עדות בדויה א",
      "kind": "manuscript",
      "units": [
        { "at": "girsa:fake-sefer/1:1#1", "text": "FAKE-WITNESS-TEXT" }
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

#[test]
fn a_variant_reads_with_its_witnesses_and_every_row_names_its_source() {
    let file = Variants::read(SHEET).expect("the variant sheet reads");
    assert_eq!(file.version(), "fake-variants-1");
    let one = file.get("fake-variant-1").expect("by id");
    assert_eq!(one.witnesses, ["fake-witness-a"]);
    assert_eq!(one.reads, "FAKE-READING-A");
    assert_eq!(one.provenance.source, "the fake sheet's first row");
    assert_eq!(one.provenance.edition, "fake-variants-1");
    let two = file.get("fake-variant-2").expect("by id");
    assert_eq!(
        two.provenance.source, "a fake variant sheet, for tests",
        "a row with no source of its own falls back to the file's"
    );
    assert_eq!(two.witnesses, ["fake-witness-a", "fake-witness-b"]);
}

#[test]
fn a_variant_lands_by_its_offsets_and_follows_its_words_when_they_move() {
    let file = Variants::read(SHEET).expect("the variant sheet reads");
    let at = place("girsa:fake-sefer/1:1#1");
    let standing = here(&at);

    let sitting = file.at(&standing, "אאאא בבב");
    assert_eq!(sitting.stale.len(), 0);
    assert_eq!(sitting.landed.len(), 2);
    let first = &sitting.landed[0];
    assert_eq!(first.variant.id, "fake-variant-1");
    assert_eq!((first.from_char, first.to_char), (0, 4));
    assert!(!first.moved, "the offsets still hold its words");

    // A word inserted in front moves every character after it. The first
    // variant's words are unique, so it is found again and says it moved; the
    // second variant's words (`בב`) are there twice now, and BUILDER.md rule 6
    // is that twice is an ambiguity and neither is taken — so it is stale
    // rather than placed on a guess.
    let moved = file.at(&standing, "מבוא אאאא בבב");
    assert_eq!(moved.landed.len(), 1);
    assert_eq!(moved.landed[0].variant.id, "fake-variant-1");
    assert_eq!((moved.landed[0].from_char, moved.landed[0].to_char), (5, 9));
    assert!(moved.landed[0].moved, "it says it had to be found again");
    assert_eq!(moved.stale.len(), 1);
    assert_eq!(moved.stale[0].id, "fake-variant-2");
}

#[test]
fn a_variant_whose_words_are_gone_is_stale_and_not_placed() {
    let file = Variants::read(SHEET).expect("the variant sheet reads");
    let at = place("girsa:fake-sefer/1:1#1");
    let sitting = file.at(&here(&at), "אאאא");
    assert_eq!(sitting.landed.len(), 1);
    assert_eq!(sitting.landed[0].variant.id, "fake-variant-1");
    assert_eq!(sitting.stale.len(), 1);
    assert_eq!(
        sitting.stale[0].id, "fake-variant-2",
        "its words are not in this text, so it is reported and not placed"
    );
}

#[test]
fn a_variant_anchored_at_a_cut_parent_speaks_for_its_pieces_and_not_the_reverse() {
    // `#7` was cut into `#7.1` and `#7.2`, so `#7` is no longer live.
    let sheet = r#"{
      "version": "fake-variants-1",
      "source": "a fake variant sheet, for tests",
      "rows": [
        {
          "id": "fake-variant-on-parent",
          "at": "girsa:fake-sefer/1:1#7",
          "from_char": 0,
          "to_char": 4,
          "was": "אאאא",
          "reads": "FAKE-READING-A",
          "witnesses": ["fake-witness-a"]
        }
      ]
    }"#;
    let file = Variants::read(sheet).expect("the variant sheet reads");
    let parent = place("girsa:fake-sefer/1:1#7");
    let piece = place("girsa:fake-sefer/1:1#7.1");
    let on_piece = Standing::derived(&piece, |id| id == &piece, |_| Vec::new());
    assert_eq!(
        file.at(&on_piece, "אאאא").landed.len(),
        1,
        "the cut parent's variant still names the piece's words"
    );

    // The opposite direction: a variant written on the piece is not inherited
    // by the parent when upstream *inserted* the piece after it — the parent is
    // live, so the walk upward never reaches the piece.
    let on_piece_sheet = r#"{
      "version": "fake-variants-1",
      "source": "a fake variant sheet, for tests",
      "rows": [
        {
          "id": "fake-variant-on-piece",
          "at": "girsa:fake-sefer/1:1#7.1",
          "from_char": 0,
          "to_char": 4,
          "was": "אאאא",
          "reads": "FAKE-READING-A",
          "witnesses": ["fake-witness-a"]
        }
      ]
    }"#;
    let on_piece_file = Variants::read(on_piece_sheet).expect("the variant sheet reads");
    let on_parent = Standing::derived(&parent, |id| id == &parent, |_| Vec::new());
    let sitting = on_piece_file.at(&on_parent, "אאאא");
    assert_eq!(sitting.landed.len(), 0);
    assert_eq!(sitting.stale.len(), 0, "it is not anchored here at all");
}

#[test]
fn a_row_that_does_not_say_what_it_reads_or_replaces_no_words_is_refused() {
    let no_version = r#"{"source": "a sheet", "rows": []}"#;
    assert_eq!(Variants::read(no_version).unwrap_err(), Refused::NoVersion);

    let no_witness = r#"{"version": "1", "source": "a sheet", "rows": [
        {"id": "fake-v", "at": "girsa:fake-sefer/1:1#1", "from_char": 0, "to_char": 2,
         "was": "אא", "reads": "FAKE-READING", "witnesses": []}
    ]}"#;
    assert_eq!(
        Variants::read(no_witness).unwrap_err(),
        Refused::NoWitness {
            id: "fake-v".to_string()
        }
    );

    let no_words = r#"{"version": "1", "source": "a sheet", "rows": [
        {"id": "fake-v", "at": "girsa:fake-sefer/1:1#1", "from_char": 0, "to_char": 2,
         "was": "", "reads": "FAKE-READING", "witnesses": ["fake-witness-a"]}
    ]}"#;
    assert_eq!(
        Variants::read(no_words).unwrap_err(),
        Refused::WordsMissing {
            id: "fake-v".to_string()
        }
    );

    let words_do_not_fill = r#"{"version": "1", "source": "a sheet", "rows": [
        {"id": "fake-v", "at": "girsa:fake-sefer/1:1#1", "from_char": 0, "to_char": 4,
         "was": "אא", "reads": "FAKE-READING", "witnesses": ["fake-witness-a"]}
    ]}"#;
    assert_eq!(
        Variants::read(words_do_not_fill).unwrap_err(),
        Refused::WordsDoNotFillSpan {
            id: "fake-v".to_string()
        }
    );

    let no_reads = r#"{"version": "1", "source": "a sheet", "rows": [
        {"id": "fake-v", "at": "girsa:fake-sefer/1:1#1", "from_char": 0, "to_char": 2,
         "was": "אא", "witnesses": ["fake-witness-a"]}
    ]}"#;
    assert_eq!(
        Variants::read(no_reads).unwrap_err(),
        Refused::NoReads {
            id: "fake-v".to_string()
        }
    );

    let no_source = r#"{"version": "1", "rows": [
        {"id": "fake-v", "at": "girsa:fake-sefer/1:1#1", "from_char": 0, "to_char": 2,
         "was": "אא", "reads": "FAKE-READING", "witnesses": ["fake-witness-a"]}
    ]}"#;
    assert_eq!(
        Variants::read(no_source).unwrap_err(),
        Refused::NoSource {
            id: "fake-v".to_string()
        }
    );

    let bad_anchor = r#"{"version": "1", "source": "a sheet", "rows": [
        {"id": "fake-v", "at": "not a segment", "from_char": 0, "to_char": 2,
         "was": "אא", "reads": "FAKE-READING", "witnesses": ["fake-witness-a"]}
    ]}"#;
    assert!(matches!(
        Variants::read(bad_anchor),
        Err(Refused::BadAnchor { id, .. }) if id == "fake-v"
    ));

    let bad_span = r#"{"version": "1", "source": "a sheet", "rows": [
        {"id": "fake-v", "at": "girsa:fake-sefer/1:1#1", "from_char": 4, "to_char": 2,
         "was": "אא", "reads": "FAKE-READING", "witnesses": ["fake-witness-a"]}
    ]}"#;
    assert_eq!(
        Variants::read(bad_span).unwrap_err(),
        Refused::BadSpan {
            id: "fake-v".to_string()
        }
    );

    let twice = r#"{"version": "1", "source": "a sheet", "rows": [
        {"id": "fake-v", "at": "girsa:fake-sefer/1:1#1", "from_char": 0, "to_char": 2,
         "was": "אא", "reads": "FAKE-READING", "witnesses": ["fake-witness-a"]},
        {"id": "fake-v", "at": "girsa:fake-sefer/1:1#2", "from_char": 0, "to_char": 2,
         "was": "אא", "reads": "FAKE-READING", "witnesses": ["fake-witness-a"]}
    ]}"#;
    assert_eq!(
        Variants::read(twice).unwrap_err(),
        Refused::DuplicateId {
            id: "fake-v".to_string()
        }
    );
}

#[test]
fn an_omission_is_carried_as_written_and_not_refused() {
    // An empty `reads` is a witness that omits the words — a reading, written
    // as it is, rather than a missing field.
    let sheet = r#"{"version": "1", "source": "a sheet", "rows": [
        {"id": "fake-omission", "at": "girsa:fake-sefer/1:1#1", "from_char": 0, "to_char": 2,
         "was": "אא", "reads": "", "witnesses": ["fake-witness-a"]}
    ]}"#;
    let file = Variants::read(sheet).expect("an omission reads");
    let variant = file.get("fake-omission").expect("by id");
    assert_eq!(variant.reads, "");
}

#[test]
fn a_witness_no_witness_registry_holds_is_reported_and_not_dropped() {
    let file = Variants::read(SHEET).expect("the variant sheet reads");
    let witnesses = Witnesses::read(WITNESS_REGISTER).expect("the witness register reads");
    assert_eq!(
        file.unheld(&witnesses),
        vec![Unheld {
            variant: "fake-variant-2".to_string(),
            witness: "fake-witness-b".to_string(),
        }],
        "fake-variant-2 names fake-witness-b, which the register does not hold"
    );
}
