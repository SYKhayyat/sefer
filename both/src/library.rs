//! The library half of the combined build, behind the `library` feature.
//!
//! Everything here is Girsa's own answer, reached without the loopback: the
//! shelf that may not exist yet, the sentence that says so, and the refusal
//! code the window uses to tell one absence from another.

use std::path::{Path, PathBuf};

pub use girsa_app::{Shelf, ShelfError};

/// Open the shelf at `root`, with the reader's own layer at `personal`.
///
/// A reader with no corpus gets a named [`ShelfError::NoShelf`], which is the
/// state the combined build has to work in rather than an error to hide: the
/// pen still writes and compiles with no library installed.
pub fn open(root: &Path, personal: &Path) -> Result<Shelf, ShelfError> {
    Shelf::open(root, personal)
}

/// The sentence Girsa gives a reader when none of `candidates` is a corpus.
///
/// [`girsa_corpus::roots::look`] is the same search the window runs, with the
/// candidates handed in so a caller with no corpus can ask the question without
/// borrowing a disk or mutating the process environment — the shape its own
/// tests use.
#[must_use]
pub fn shelf_sentence(candidates: &[PathBuf]) -> String {
    girsa_corpus::roots::look(candidates, girsa_corpus::roots::is_corpus).said()
}

/// The shelf path when there is one, and the sentence when there is not.
pub fn shelf_at(candidates: &[PathBuf]) -> Result<PathBuf, String> {
    let looked = girsa_corpus::roots::look(candidates, girsa_corpus::roots::is_corpus);
    match looked.found {
        Some(root) => Ok(root),
        None => Err(looked.said()),
    }
}

/// The refusal code the window reads off a missing shelf.
///
/// The word, not the prose: `no-shelf` is what `trouble.ts` matches on, and a
/// combined build that answered in a different word would give the reader a
/// different sentence for the same absence.
#[must_use]
pub fn no_shelf_code() -> &'static str {
    girsa_app::trouble::Code::NoShelf.as_str()
}

/// Every library crate the combined build links, named where a test can see
/// that the feature really brings the whole engine and not one crate of it.
///
/// The crates are not imported for a side effect — the list exists so that
/// `tests/no_corpus.rs` can assert the combined build holds the search, lane
/// and link engines as well as the reading workspace.
#[must_use]
pub fn linked_library_crates() -> &'static [&'static str] {
    &[
        "girsa-app",
        "girsa-corpus",
        "girsa-search",
        "girsa-lane",
        "girsa-link",
        "girsa-nearby",
        "girsa-desk",
        "girsa-mcp",
        "girsa-export",
    ]
}
