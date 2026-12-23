//! A sefer's status in the library list (A8).
//!
//! Four claims a row can make without opening a pane, and each is read from
//! something the corpus or the reader's own layer records:
//!
//! - **indexed / not indexed** — a text work is in the search index whenever an
//!   index has been built; a scan is in it only once every page has been read.
//!   A scan with no pages read is waiting for OCR, and the row already knows it
//!   is a scan (`Card::scan`).
//! - **OCR partial** — a scan with some pages read and some still unread. The
//!   counts are the reading's own (`girsa_scan::Words`), never arithmetic from
//!   the last page number.
//! - **corrected** — the reader has at least one correction on the work, in the
//!   text layer or on a page of a scan.
//!
//! The status is computed for a row, not stored: an index can be rebuilt and a
//! page can be read without anything in the catalogue changing.

use std::path::Path;

use girsa_scan::words::{Job, Words};

use crate::scanning::{is_scan, pages_of};
use crate::shelf::Shelf;
use crate::view::BookStatus;

/// The status of one sefer on the shelf, or `None` for a slug the shelf does
/// not know.
///
/// `index` is where the search index lives, or `None` when there is not one —
/// the same argument [`crate::reading::gap`] takes, because *no index* is not
/// the same state as *every sefer indexed*.
#[must_use]
pub fn of(shelf: &Shelf, slug: &str, index: Option<&Path>) -> Option<BookStatus> {
    let work = shelf.work(slug)?;
    let has_index = index.is_some_and(girsa_note::since::is_an_index);
    let text_corrected = shelf.fixes().touches(slug);
    if !is_scan(work) {
        return Some(BookStatus {
            indexed: has_index,
            ocr_partial: false,
            corrected: text_corrected,
        });
    }
    let pages = shelf.read(slug).map(|sefer| pages_of(&sefer)).unwrap_or(0);
    let (words, _) = Words::open(shelf.personal(), slug);
    let read = Job::of(slug, pages, &words).done();
    Some(BookStatus {
        indexed: has_index && pages > 0 && read >= pages,
        ocr_partial: pages > 0 && read > 0 && read < pages,
        corrected: text_corrected || words.fixes_count() > 0,
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use girsa_corpus::import::SegmentKind;

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("girsa-status-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn a_text_work_is_indexed_only_when_there_is_an_index_and_corrected_only_when_fixed() {
        let personal = scratch("text");
        let mut shelf =
            Shelf::open(girsa_fixture::shelf().root(), &personal).expect("the fixture shelf opens");
        let slug = "bavli/berakhot";

        let no_index = of(&shelf, slug, None).expect("a sefer on the shelf has a status");
        assert!(!no_index.indexed, "no index means nothing is indexed");
        assert!(!no_index.ocr_partial);
        assert!(!no_index.corrected);

        let index = scratch("text-index");
        std::fs::create_dir_all(&index).expect("an index dir");
        std::fs::write(index.join("girsa-cache.json"), "{}").expect("the stamp");
        let built = of(&shelf, slug, Some(&index)).expect("a status");
        assert!(built.indexed);
        assert!(!built.ocr_partial, "a text work is not a scan");

        let sefer = shelf.read(slug).expect("the sefer opens");
        let first = &sefer.segments[0];
        let patch =
            girsa_fix::Patch::new(first.id.clone(), 0..1, "א", "ב", girsa_fix::Kind::Ocr, "me");
        shelf.fix(patch).expect("the correction is kept");
        let corrected = of(&shelf, slug, None).expect("a status");
        assert!(corrected.corrected);

        let otzaria = shelf
            .works()
            .iter()
            .find(|work| work.source == girsa_corpus::work::Source::Otzaria)
            .map(|work| work.slug.clone());
        if let Some(slug) = otzaria {
            assert!(of(&shelf, &slug, Some(&index)).is_some());
        }
        assert!(of(&shelf, "no/such/sefer", None).is_none());
        let _ = std::fs::remove_dir_all(&personal);
        let _ = std::fs::remove_dir_all(&index);
    }

    #[test]
    fn a_scan_is_partial_when_some_pages_are_read_and_corrected_when_a_page_is_fixed() {
        let personal = scratch("scan");
        let mut shelf =
            Shelf::open(girsa_fixture::shelf().root(), &personal).expect("the fixture shelf opens");
        std::fs::create_dir_all(&personal).expect("a personal root");
        let pdf = personal.join("scan.pdf");
        std::fs::write(&pdf, two_blank_pages()).expect("a pdf");
        let slug = shelf.add_mine(&pdf, Some("סרוק")).expect("a scan is added");

        let index = scratch("scan-index");
        std::fs::create_dir_all(&index).expect("an index dir");
        std::fs::write(index.join("girsa-cache.json"), "{}").expect("the stamp");

        let unread = of(&shelf, &slug, Some(&index)).expect("a status");
        assert!(!unread.indexed, "an unread scan is not searchable yet");
        assert!(!unread.ocr_partial, "nothing read is not partial");
        assert!(!unread.corrected);

        // Read one of the two pages, the way the OCR job records a page.
        let sefer = shelf.read(&slug).expect("the scan opens");
        assert_eq!(pages_of(&sefer), 2);
        assert!(sefer
            .segments
            .iter()
            .all(|segment| segment.kind == SegmentKind::Page));
        let (mut words, _) = Words::open(&personal, &slug);
        words
            .record(girsa_scan::Read::new(
                1,
                girsa_scan::Reader::Embedded,
                Vec::new(),
            ))
            .expect("writes");
        let partial = of(&shelf, &slug, Some(&index)).expect("a status");
        assert!(!partial.indexed);
        assert!(partial.ocr_partial, "one of two pages read is partial");

        // A correction on a page marks the scan corrected.
        let ink = girsa_scan::reading::Area::new(0.1, 0.1, 0.2, 0.2);
        words
            .fix(
                1,
                girsa_scan::reading::Fix {
                    at: ink,
                    was: "א".into(),
                    says: "ב".into(),
                },
            )
            .expect("writes");
        let corrected = of(&shelf, &slug, Some(&index)).expect("a status");
        assert!(corrected.corrected);
        let _ = std::fs::remove_dir_all(&personal);
        let _ = std::fs::remove_dir_all(&index);
    }

    /// Two blank pages, hand-written: the smallest PDF the importer will take.
    fn two_blank_pages() -> Vec<u8> {
        use lopdf::dictionary;
        let mut doc = lopdf::Document::with_version("1.5");
        let pages_id = doc.new_object_id();
        let page = |doc: &mut lopdf::Document| {
            doc.add_object(dictionary! {
                "Type" => "Page",
                "Parent" => pages_id,
                "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
            })
        };
        let first = page(&mut doc);
        let second = page(&mut doc);
        doc.objects.insert(
            pages_id,
            lopdf::Object::Dictionary(dictionary! {
                "Type" => "Pages",
                "Count" => 2,
                "Kids" => vec![first.into(), second.into()],
            }),
        );
        let catalog = doc.add_object(dictionary! {
            "Type" => "Catalog",
            "Pages" => pages_id,
        });
        doc.trailer.set("Root", catalog);
        let mut out = Vec::new();
        doc.save_to(&mut out).expect("the pdf writes");
        out
    }
}
