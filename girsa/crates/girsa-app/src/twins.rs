//! Other forms of one sefer (A3).
//!
//! Two sources say a work has a twin, and this is where they meet:
//!
//! - the corpus's own declaration, `representations.json` read onto
//!   [`girsa_corpus::work::Work::representations`] when the shelf opens;
//! - a scan the reader paged, whose mapping declares the sefer it is a scan of
//!   (`girsa_scan::Paging::of`).
//!
//! Neither is a title comparison. A row built here names a slug that can be
//! opened, and the UI only draws what it is handed.

use crate::shelf::Shelf;
use crate::view::RepresentationRow;
use girsa_corpus::work::{Form, Representation};

/// The twin relation as a row the window can draw, for one work.
#[must_use]
pub fn of(shelf: &Shelf, slug: &str) -> Vec<RepresentationRow> {
    let Some(work) = shelf.work(slug) else {
        return Vec::new();
    };
    let mut edges: Vec<Representation> = work.representations.clone();
    // A scan's declared base work.
    if let Some(paging) = shelf.scans().of(slug) {
        if let Some(base) = paging.of() {
            edges.push(Representation {
                slug: base.to_string(),
                form: Form::Text,
            });
        }
    }
    // Every scan paged to this work.
    for (scan_slug, paging) in shelf.scans().mapped() {
        if paging.of() == Some(slug) {
            edges.push(Representation {
                slug: scan_slug.to_string(),
                form: Form::Scan,
            });
        }
    }
    let mut rows: Vec<RepresentationRow> = Vec::new();
    for edge in edges {
        if rows
            .iter()
            .any(|row| row.slug == edge.slug && row.form == edge.form.as_str())
        {
            continue;
        }
        let Some(work) = shelf.work(&edge.slug) else {
            continue;
        };
        rows.push(RepresentationRow {
            slug: edge.slug.clone(),
            form: edge.form.as_str(),
            title: work.he_title.clone(),
        });
    }
    rows
}

/// Put the representation rows on a card, from the shelf and the slug.
pub fn dress(shelf: &Shelf, card: &mut crate::view::Card) {
    card.representations = of(shelf, &card.slug);
    // The card's own proof and status are filled by the shell beside this.
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::shelf::Shelf;
    use girsa_scan::{Anchor, Paging, Scheme};

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("girsa-twins-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("personal root");
        dir
    }

    #[test]
    fn a_paged_scan_is_the_text_works_other_form_both_ways() {
        let personal = scratch("scan");
        let mut shelf =
            Shelf::open(girsa_fixture::shelf().root(), &personal).expect("the fixture shelf opens");
        let pdf = personal.join("scan.pdf");
        std::fs::write(&pdf, two_blank_pages()).expect("a pdf");
        let scan = shelf
            .add_mine(&pdf, Some("ברכות סרוק"))
            .expect("a scan is added");
        let paging = Paging::declare(
            Some("bavli/berakhot".to_string()),
            Scheme::Amud,
            vec![Anchor::written(1, "ב.").expect("an anchor")],
        )
        .expect("a valid mapping");
        shelf
            .declare_paging(&scan, paging)
            .expect("the mapping is kept");

        let on_text = of(&shelf, "bavli/berakhot");
        assert_eq!(on_text.len(), 1);
        assert_eq!(on_text[0].slug, scan);
        assert_eq!(on_text[0].form, "scan");
        assert_eq!(on_text[0].title, "ברכות סרוק");

        let on_scan = of(&shelf, &scan);
        assert!(on_scan
            .iter()
            .any(|row| row.slug == "bavli/berakhot" && row.form == "text"));

        let mut card = crate::view::Card::of(shelf.work("bavli/berakhot").expect("the work"));
        dress(&shelf, &mut card);
        assert_eq!(card.representations, on_text);
        let _ = std::fs::remove_dir_all(&personal);
    }

    #[test]
    fn a_work_with_no_twin_has_no_rows_and_an_unknown_slug_is_empty() {
        let personal = scratch("none");
        let shelf =
            Shelf::open(girsa_fixture::shelf().root(), &personal).expect("the fixture shelf opens");
        assert!(of(&shelf, "bavli/berakhot").is_empty());
        assert!(of(&shelf, "no/such/sefer").is_empty());
        let _ = std::fs::remove_dir_all(&personal);
    }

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
