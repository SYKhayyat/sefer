//! Issue #86: `girsa_note::export` wrote every file with `std::fs::write`,
//! which truncates the old file in place.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use girsa_note::{Collections, Layer, Marks, Notes, Queries};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a scratch directory");
    dir
}

#[test]
fn an_export_leaves_no_half_written_files_beside_its_own() {
    let dir = scratch("girsa-export-atomic");
    let root = dir.join("mine");
    let into = dir.join("out");
    std::fs::create_dir_all(&root).expect("a layer");
    let (mut notes, _) = Notes::open(&root);
    let (marks, _) = Marks::open(&root);
    let (queries, _) = Queries::open(&root);
    let (collections, _) = Collections::open(&root);
    let mut note = notes.start("שיעור", "who");
    note.append("מה שנאמר".to_string());
    notes.write(note).expect("a note writes");

    std::fs::create_dir_all(into.join("notes")).expect("an export directory");
    std::fs::write(into.join("notes/שיעור.md"), "stale").expect("an older export");

    let layer = Layer {
        notes: &notes,
        marks: &marks,
        queries: &queries,
        collections: &collections,
    };
    for _ in 0..2 {
        girsa_note::export(&layer, &into).expect("an export");
    }
    let mut leftovers = Vec::new();
    for entry in std::fs::read_dir(into.join("notes")).expect("notes dir") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "writing") {
            leftovers.push(path);
        }
    }
    assert!(leftovers.is_empty(), "temp files left: {leftovers:?}");
    let note = std::fs::read_to_string(into.join("notes/שיעור.md")).expect("the note");
    assert!(note.contains("מה שנאמר"), "the stale file was replaced");
}
