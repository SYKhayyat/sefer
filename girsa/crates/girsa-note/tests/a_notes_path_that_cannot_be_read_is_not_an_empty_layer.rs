//! Issue #85: `Notes::merge` reported an unreadable notes directory as an empty
//! layer, not only a missing one.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use girsa_note::{NoteError, Notes};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a scratch directory");
    dir
}

#[test]
fn a_notes_path_that_cannot_be_read_is_not_an_empty_layer() {
    let dir = scratch("girsa-merge-unreadable-notes");
    let mine_at = dir.join("mine");
    let theirs_at = dir.join("theirs");
    std::fs::create_dir_all(&mine_at).expect("a layer");
    std::fs::create_dir_all(&theirs_at).expect("another");
    // A file where their `notes` directory should be: read_dir fails with a
    // kind other than NotFound on every platform.
    std::fs::write(theirs_at.join("notes"), "not a directory").expect("the obstruction writes");

    let (mut mine, _) = Notes::open(&mine_at);
    let result = mine.merge(&theirs_at);
    assert!(
        matches!(result, Err(NoteError::Io { .. })),
        "an unreadable notes path must be an error, got {result:?}"
    );

    // A layer with no notes directory yet is still an empty layer and not an
    // error.
    let fresh = dir.join("fresh");
    std::fs::create_dir_all(&fresh).expect("an empty layer");
    let took = mine.merge(&fresh).expect("a missing notes dir is empty");
    assert_eq!(took.taken, 0);
    assert_eq!(took.refused, 0);
}
