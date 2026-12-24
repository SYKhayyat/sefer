//! A file refused because it will not parse must not be left in the personal
//! shelf's `files/` directory.
//!
//! `mine::add` copies the dropped file in first and parses the copy — the
//! sefer has to outlive the file being moved away — but only the `empty`
//! refusal removed the copy. A `.docx` that is not a zip, a `.pdf` that is not
//! a PDF, or any other parse failure returned early through `?` and left the
//! file behind: litter on a shelf where nothing references it, and one more
//! copy for every failed attempt at the same title.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::path::PathBuf;

use girsa_corpus::import::mine;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("girsa-mine-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_docx_that_will_not_open_leaves_no_copy_behind() {
    let personal = scratch("bad-docx");
    let files = personal.join("files");
    std::fs::create_dir_all(&files).unwrap();

    let dropped = personal.join("not-a-docx.docx");
    std::fs::write(&dropped, b"this is not a zip archive").unwrap();

    let refused = mine::add(&personal, &dropped, Some("Bad"));
    assert!(refused.is_err(), "a text file named .docx was imported");
    assert_eq!(
        std::fs::read_dir(&files).unwrap().count(),
        0,
        "the refused copy is still on the shelf"
    );
    let _ = std::fs::remove_dir_all(&personal);
}

#[test]
fn a_pdf_that_will_not_open_leaves_no_copy_behind() {
    let personal = scratch("bad-pdf");
    let files = personal.join("files");
    std::fs::create_dir_all(&files).unwrap();

    let dropped = personal.join("not-a-pdf.pdf");
    std::fs::write(&dropped, b"%PDF-totally-not-a-pdf").unwrap();

    let refused = mine::add(&personal, &dropped, Some("Bad"));
    assert!(refused.is_err(), "garbage named .pdf was imported");
    assert_eq!(
        std::fs::read_dir(&files).unwrap().count(),
        0,
        "the refused copy is still on the shelf"
    );
    let _ = std::fs::remove_dir_all(&personal);
}
