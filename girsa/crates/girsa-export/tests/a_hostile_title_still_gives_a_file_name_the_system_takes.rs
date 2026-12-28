//! A sefer's own title becomes the file name an export starts from, and a
//! title can be hostile.
//!
//! The export is of a file somebody dropped into the library, so the work's
//! title is whatever that file was called. `suggested_name` replaced the nine
//! characters Windows forbids and stopped there. A title read off a Windows
//! file can also carry a newline or another control character, end in a space
//! or a dot (which Windows silently strips, so the file is not at the path it
//! was asked for), be a reserved device name (`CON.txt` cannot be opened for
//! writing either), or be longer than a path component may be — and the last
//! of those failed the export after the reader had chosen the folder.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

use girsa_app::shelf::Shelf;
use girsa_corpus::import::{self, ImportedWork, RawSegment, SegmentKind};
use girsa_corpus::work::{Source, Work};
use girsa_export::{suggested_name, Format};

const SLUG: &str = "hostile-title";

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("girsa-export-name-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn shelf_titled(root: &Path, title: &str) -> Shelf {
    let raw = vec![RawSegment {
        path: vec!["1".into()],
        kind: SegmentKind::Text,
        text: "שלום עולם".into(),
    }];
    let work = Work {
        slug: SLUG.to_string(),
        he_title: title.to_string(),
        en_title: "Hostile title".into(),
        categories: vec!["Halakhah".into()],
        order: Vec::new(),
        source: Source::Sefaria,
        origin: PathBuf::new(),
        schema: None,
        author: None,
        era: None,
        comp_date: None,
        version: None,
        he_sections: Vec::new(),
        commentary_on: Vec::new(),
        representations: Vec::new(),
    };
    let imported = ImportedWork::assemble(work, raw);
    import::write(root, &imported).expect("writes");
    std::fs::write(
        root.join("works/index.jsonl"),
        serde_json::to_string(&imported.work).expect("serialises") + "\n",
    )
    .expect("writes the catalogue");
    Shelf::open(root, &root.join("personal")).expect("the shelf opens")
}

/// Every property a single path component must have on the three filesystems.
fn assert_takeable(name: &str) {
    assert!(!name.is_empty(), "a name");
    assert!(
        !name.chars().any(|c| (c as u32) < 0x20 || c == '\u{7F}'),
        "a control character in {name:?}"
    );
    assert!(
        !name
            .chars()
            .any(|c| ['<', '>', ':', '"', '\\', '|', '?', '*', '/'].contains(&c)),
        "a forbidden character in {name:?}"
    );
    assert_eq!(
        name,
        name.trim_matches(|c: char| c == '.' || c.is_whitespace()),
        "a name Windows would strip: {name:?}"
    );
    assert!(name.len() <= 255, "{} bytes is too long", name.len());
}

#[test]
fn a_hostile_title_still_gives_a_file_name_the_system_takes() {
    let titles: [(&str, &str); 6] = [
        ("  חבורה.  ", "חבורה.txt"),
        ("שו\"ע/או\"ח", "שו-ע-או-ח.txt"),
        ("א\nב\u{0007}", "א ב.txt"),
        ("CON", "CON-.txt"),
        ("nul.txt", "nul.txt-.txt"),
        ("...", "ספר.txt"),
    ];
    for (i, (title, wanted)) in titles.into_iter().enumerate() {
        let root = scratch(&format!("case-{i}"));
        let shelf = shelf_titled(&root, title);
        let sefer = shelf.read(SLUG).expect("the sefer opens");
        let name = suggested_name(&sefer, Format::Txt);
        assert_takeable(&name);
        assert_eq!(name, wanted, "for title {title:?}");
        // And it really writes at that name.
        let to = root.join("out").join(&name);
        girsa_export::export(
            &sefer,
            shelf.fixes(),
            Format::Txt,
            girsa_app::session::Pointing::Plain,
            girsa_app::shemos::Shemos::AsWritten,
            &to,
        )
        .expect("writes where it said");
        assert!(to.is_file());
    }
}

#[test]
fn a_title_longer_than_a_file_name_is_cut_on_a_letter() {
    let root = scratch("long");
    let title = "א".repeat(400);
    let shelf = shelf_titled(&root, &title);
    let sefer = shelf.read(SLUG).expect("the sefer opens");
    for format in [Format::Txt, Format::Docx] {
        let name = suggested_name(&sefer, format);
        assert_takeable(&name);
        assert!(
            name.ends_with(&format!(".{}", format.extension())),
            "{name}"
        );
        assert!(name.len() <= 200 + 1 + format.extension().len(), "{name}");
        // Valid UTF-8, so the cut did not land mid-letter.
        assert!(!name.contains(char::REPLACEMENT_CHARACTER), "{name}");
    }
}
