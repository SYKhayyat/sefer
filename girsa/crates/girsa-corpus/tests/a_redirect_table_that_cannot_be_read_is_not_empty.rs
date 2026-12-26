//! A `redirects.jsonl` that exists and cannot be read is a failed read, not a
//! work that never redirected anything.
//!
//! `redirects_of` used `if let Ok(body) = fs::read_to_string(&path)` and
//! returned an empty table for every failure, so a torn multi-byte character
//! — the shape a crash mid-write leaves — silently dropped every row. An
//! anchor on a name in that table then resolved to nothing, with no error and
//! nothing in the data to notice it by. Missing is the old shelf; unreadable
//! is not.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use girsa_corpus::import::{self, ImportedWork, RawSegment, SegmentKind};
use girsa_corpus::work::{Source, Work};

fn work() -> Work {
    Work {
        slug: "shulchan-arukh/orach-chayim".into(),
        he_title: "שולחן ערוך, אורח חיים".into(),
        en_title: "Shulchan Arukh, Orach Chayim".into(),
        categories: vec!["Halakhah".into()],
        order: Vec::new(),
        source: Source::Sefaria,
        origin: PathBuf::from("merged.json"),
        schema: None,
        author: None,
        era: None,
        comp_date: None,
        version: None,
        he_sections: Vec::new(),
        commentary_on: Vec::new(),
        representations: Vec::new(),
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("girsa-redirects-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn shelf(root: &Path) {
    let imported = ImportedWork::assemble(
        work(),
        vec![RawSegment {
            path: vec!["1".into()],
            kind: SegmentKind::Text,
            text: "אחד".into(),
        }],
    );
    import::write(root, &imported).expect("writes");
}

#[test]
fn an_unreadable_redirect_table_fails_the_read_instead_of_disappearing() {
    let root = scratch("unreadable");
    shelf(&root);
    let path = import::work_dir(&root, &work().slug).join(import::REDIRECTS);
    // A torn multi-byte character, as a half-written file leaves.
    std::fs::write(&path, b"{\"from\":\"girsa:\xd7").unwrap();

    assert!(
        import::redirects_of(&root, &work().slug).is_err(),
        "a table that could not be read came back as a work with no redirects"
    );
    assert!(
        import::read_back(&root, &work().slug).is_err(),
        "the shelf read back one redirect table short"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_missing_redirect_table_is_still_a_work_with_nothing_redirected() {
    let root = scratch("missing");
    shelf(&root);
    let path = import::work_dir(&root, &work().slug).join(import::REDIRECTS);
    assert!(!path.exists());

    let table = import::redirects_of(&root, &work().slug).expect("reads");
    assert!(table.is_empty());
    import::read_back(&root, &work().slug).expect("reads back");
    let _ = std::fs::remove_dir_all(&root);
}
