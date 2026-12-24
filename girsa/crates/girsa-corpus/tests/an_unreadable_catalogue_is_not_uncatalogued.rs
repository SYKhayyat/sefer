//! Taking a work out of the catalogue must not read an unreadable catalogue as
//! an empty one.
//!
//! `catalogue` was fixed to return an error rather than replace a file it could
//! not read. Its other half, `uncatalogue`, still had
//! `let Ok(existing) = fs::read_to_string(&path) else { return Ok(false) };`
//! — so an unreadable catalogue answered "that work was not in it", which is
//! the same false answer the save used to give, and the caller was told the
//! work had been taken out when nothing had happened at all.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::path::PathBuf;

use girsa_corpus::import;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("girsa-uncatalogue-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("works")).unwrap();
    dir
}

#[test]
fn an_unreadable_catalogue_is_an_error_and_not_absent() {
    let dir = scratch("unreadable");
    let path = dir.join("works/index.jsonl");
    // A lone non-UTF-8 byte: a crash mid-append.
    let original = b"{\"slug\":\"user/\xd7\"}\n";
    std::fs::write(&path, original).unwrap();

    let answer = import::uncatalogue(&dir, "user/anything");
    assert!(
        answer.is_err(),
        "a catalogue that could not be read answered that the work was not in it"
    );
    assert_eq!(
        std::fs::read(&path).unwrap(),
        original,
        "the catalogue was changed by a removal that could not read it"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_catalogue_that_is_not_there_has_nothing_to_remove() {
    let dir = scratch("missing");
    assert_eq!(import::uncatalogue(&dir, "user/anything").unwrap(), false);
    let _ = std::fs::remove_dir_all(&dir);
}
