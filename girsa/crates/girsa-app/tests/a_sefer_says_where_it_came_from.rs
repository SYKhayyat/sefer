//! A sefer's own record and the credits it generates (A4, A5, I5).
//!
//! The panel, the print sheet and the exported file all repeat the same
//! source, edition, provenance and licence. They must be the record's own
//! words and never a line typed beside it — and where the record states no
//! licence, no licence appears. This pins both halves against the fixture
//! shelf and the in-memory sefer whose version carries terms.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use girsa_app::book::book_about;
use girsa_app::printing;
use girsa_app::shelf::Shelf;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("girsa-credit-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn the_book_page_and_the_print_header_take_the_records_own_credits() {
    let personal = scratch("record");
    let shelf =
        Shelf::open(girsa_fixture::shelf().root(), &personal).expect("the fixture shelf opens");
    assert!(
        !shelf.works().is_empty(),
        "the fixture shelf has seforim on it before anything is asserted about one"
    );
    let sefer = shelf.read("bavli/berakhot").expect("the sefer opens");
    let about = book_about(&shelf, &sefer, None);
    let credit = |of: &str| {
        about
            .credits
            .iter()
            .find(|credit| credit.of == of)
            .map(|credit| credit.value.as_str())
    };

    assert_eq!(credit("source"), Some("sefaria"));
    assert!(
        credit("edition").is_some_and(|edition| edition.contains("William Davidson")),
        "the edition read out of the record: {:?}",
        about.credits
    );
    assert_eq!(credit("provenance"), Some("https://www.sefaria.org/"));
    assert_eq!(
        credit("license"),
        None,
        "Sefaria's merged file carries no licence, so the panel invents none"
    );
    assert_eq!(about.license, None);

    let head = printing::header(&sefer);
    assert!(head[0].contains("ברכות"), "{head:?}");
    assert!(
        head.iter().any(|line| line.contains("William Davidson")),
        "the sheet carries the same edition: {head:?}"
    );
    assert!(
        head.iter().any(|line| line.starts_with("מקור:")),
        "and says where it came from: {head:?}"
    );
    assert!(
        !head.iter().any(|line| line.starts_with("רישיון:")),
        "and states no licence the record does not carry: {head:?}"
    );
    let _ = std::fs::remove_dir_all(&personal);
}

#[test]
fn a_record_with_terms_puts_the_licence_on_the_panel_and_the_sheet() {
    let personal = scratch("terms");
    let shelf =
        Shelf::open(girsa_fixture::shelf().root(), &personal).expect("the fixture shelf opens");
    let sefer = girsa_app::pretend::shulchan_arukh();
    let about = book_about(&shelf, &sefer, None);
    assert_eq!(
        about.edition.as_deref(),
        Some("Maginei Eretz: Shulchan Aruch Orach Chaim, Lemberg, 1893")
    );
    assert_eq!(
        about.provenance.as_deref(),
        Some("https://www.sefaria.org/")
    );
    assert_eq!(about.license.as_deref(), Some("Public Domain"));
    assert!(
        about
            .credits
            .iter()
            .any(|credit| credit.of == "license" && credit.value == "Public Domain"),
        "{:?}",
        about.credits
    );

    let head = printing::header(&sefer);
    for line in [
        "מקור: sefaria",
        "מהדורה: Maginei Eretz: Shulchan Aruch Orach Chaim, Lemberg, 1893",
        "מקור ההעתק: https://www.sefaria.org/",
        "רישיון: Public Domain",
    ] {
        assert!(
            head.iter().any(|said| said == line),
            "{line:?} missing from {head:?}"
        );
    }
    let _ = std::fs::remove_dir_all(&personal);
}
