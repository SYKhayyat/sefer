//! A quote follows the words it named when the text moves above it.
//!
//! #64, one layer above #43. `girsa_corpus::span`'s header says *an offset is
//! not a place*, and every stored range in Girsa carries the words it named —
//! except the one that crosses to Ksav in a Source Packet. Without them, a
//! correction above a quote shifts every character in the line, and `/quote`
//! hands back whatever now sits at the old offsets under the same citation.
//!
//! The words ride on the packet beside the range; Ksav writes them into the
//! document; refreshing the document anchors them with
//! `girsa_corpus::span::Anchored` and returns the same words, re-read.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use girsa_app::pretend;
use girsa_app::sending::{quote, send, Selection};
use girsa_app::session::Pointing;
use girsa_app::shelf::Open;
use girsa_app::shemos::Shemos;
use girsa_cite::CiteStyle;
use girsa_fix::{Kind, Layer, Patch, Showing};
use girsa_ref::Ref;
use girsa_source::Range;

const SLUG: &str = "shulchan-arukh/orach-chayim";

fn sefer_with(text: &str) -> Open {
    pretend::sefer(SLUG, "שולחן ערוך, אורח חיים", &["סימן", "סעיף"], &[text])
}

/// The half of `seif` from character 4 to 8: `כארי`.
fn half_of(seif: &Open) -> (Ref, Option<Range>, Option<String>, String) {
    let id = seif.segments[0].id.clone();
    let sent = send(
        seif,
        &Selection {
            from: id.clone(),
            to: id,
            from_char: 4,
            to_char: Some(8),
        },
        CiteStyle::HebrewFull,
        Pointing::Plain,
        Shemos::AsWritten,
        None,
    )
    .expect("sends");
    let markup = girsa_ksav::to_ksav(&sent.packet, girsa_ksav::CitationPlacement::Mekor);
    let cited = girsa_ksav::cited_in(&markup).remove(0);
    assert_eq!(cited.was.as_deref(), Some("כארי"), "{markup}");
    (
        cited.reference.parse().expect("a ref"),
        cited.range,
        cited.was,
        sent.packet.text,
    )
}

/// The sefer after a correction above the quote: `אבג` becomes `אבגד`, one
/// character longer, so the old offsets no longer hold `כארי`.
fn corrected_above(seif: &Open, now: &str) -> Open {
    let mut layer = Layer::nowhere();
    let id = seif.segments[0].id.clone();
    layer
        .add(Patch::new(id, 0..3, "אבג", now, Kind::Ocr, "test"))
        .expect("the correction is taken");
    Open::corrected(
        seif.work.clone(),
        seif.segments.clone(),
        &layer,
        Showing::Fixed,
    )
}

fn read_again(
    seif: &Open,
    reference: &Ref,
    range: Option<Range>,
    was: Option<&str>,
) -> girsa_app::Sent {
    quote(
        seif,
        reference,
        range,
        was,
        CiteStyle::HebrewFull,
        Pointing::Plain,
        Shemos::AsWritten,
    )
    .expect("quotes")
}

#[test]
fn a_quote_survives_a_correction_above_it() {
    let original = sefer_with("אבג כארי לעמוד");
    let (reference, range, was, words) = half_of(&original);
    assert_eq!(words, "כארי");

    let corrected = corrected_above(&original, "אבגד");
    assert_eq!(corrected.segments[0].text, "אבגד כארי לעמוד");
    // The old offsets now read `ד כא`, a plausible slice of other words.
    let now = quote(
        &corrected,
        &reference,
        range,
        None,
        CiteStyle::HebrewFull,
        Pointing::Plain,
        Shemos::AsWritten,
    )
    .expect("quotes");
    assert_ne!(now.packet.text, "כארי");

    let again = read_again(&corrected, &reference, range, was.as_deref());
    assert_eq!(again.packet.text, "כארי");
    assert_eq!(
        again.packet.range,
        Some(Range {
            from: 5,
            to: Some(9)
        })
    );
    assert!(again.trouble.is_none(), "{:?}", again.trouble);
}

#[test]
fn an_old_packet_with_no_words_still_quotes_and_says_it_was_regenerated() {
    // The packet #64 was filed about: a range and no words. It must still be
    // read — a quote written by that Girsa is not an error — and the result
    // must say the words were regenerated, because after a correction above
    // the quote the offsets no longer hold them and nothing can tell.
    let original = sefer_with("אבג כארי לעמוד");
    let (reference, range, _was, _) = half_of(&original);

    let corrected = corrected_above(&original, "אבגד");
    let now = quote(
        &corrected,
        &reference,
        range,
        None,
        CiteStyle::HebrewFull,
        Pointing::Plain,
        Shemos::AsWritten,
    )
    .expect("quotes");
    assert_ne!(now.packet.text, "כארי");
    let why = now.trouble.expect("an old packet says it was regenerated");
    assert!(why.contains("regenerated"), "{why}");
}

#[test]
fn a_quote_whose_words_are_gone_regenerates_whole_and_says_so() {
    let original = sefer_with("אבג כארי לעמוד");
    let (reference, range, was, _) = half_of(&original);

    let corrected = corrected_above(&original, "אבגד");
    // Remove the quoted word from the line, as a correction could.
    let mut layer = Layer::nowhere();
    let id = corrected.segments[0].id.clone();
    layer
        .add(Patch::new(id, 5..10, "כארי ", "", Kind::Ocr, "test"))
        .expect("the correction is taken");
    let gone = Open::corrected(
        corrected.work.clone(),
        corrected.segments.clone(),
        &layer,
        Showing::Fixed,
    );

    let again = read_again(&gone, &reference, range, was.as_deref());
    assert_eq!(again.packet.text, "אבגד לעמוד");
    let why = again.trouble.expect("the row has a reason");
    assert!(why.contains("whole place"), "{why}");
}

#[test]
fn a_quote_whose_words_are_there_twice_regenerates_whole_and_says_so() {
    let original = sefer_with("אבג כארי לעמוד");
    let (reference, range, was, _) = half_of(&original);

    // The correction above also repeats the quoted word, so once the offsets
    // rotted there are two places the words could be and neither may be picked.
    let corrected = corrected_above(&original, "אבגד כארי");
    assert_eq!(corrected.segments[0].text, "אבגד כארי כארי לעמוד");

    let again = read_again(&corrected, &reference, range, was.as_deref());
    assert_eq!(again.packet.text, "אבגד כארי כארי לעמוד");
    let why = again.trouble.expect("the row has a reason");
    assert!(why.contains("whole place"), "{why}");
}

#[test]
fn a_range_that_caught_a_space_still_holds_the_word_it_named() {
    // `slice` trims what it sends, so a selection that caught the space beside
    // the word names the trimmed word, not the raw span. A word that occurs
    // twice in the line must not read as ambiguous while the offsets still
    // hold it — the tightening is what keeps a space from looking like rot.
    let seif = sefer_with("כארי אבג כארי לעמוד");
    let id = seif.segments[0].id.clone();
    let sent = send(
        &seif,
        &Selection {
            from: id.clone(),
            to: id,
            from_char: 0,
            to_char: Some(5),
        },
        CiteStyle::HebrewFull,
        Pointing::Plain,
        Shemos::AsWritten,
        None,
    )
    .expect("sends");
    assert_eq!(sent.packet.text, "כארי");
    let reference: Ref = sent.packet.reference.parse().expect("a ref");
    let again = read_again(
        &seif,
        &reference,
        sent.packet.range,
        sent.packet.was.as_deref(),
    );
    assert_eq!(again.packet.text, "כארי");
    assert!(again.trouble.is_none(), "{:?}", again.trouble);
}
