//! The Aramaic–Hebrew dictionary (#22 item 1).
//!
//! `aramaic.json` at the corpus root, read by [`crate::dictionary`]. **No rows
//! ship**: the collection is a data decision and nothing here invents a gloss.
//! Until one is chosen every shelf answers [`Answer::NoFile`].

use std::path::Path;

pub use super::{Answer, Dictionary, Entry, Refused};

/// The file's name under the corpus root.
pub const FILE: &str = "aramaic.json";

/// Read the file's text as the Aramaic dictionary.
///
/// # Errors
///
/// As [`Dictionary::read`].
pub fn read(json: &str) -> Result<Dictionary, Refused> {
    Dictionary::read(FILE, json)
}

/// Open `aramaic.json` under a corpus root.
///
/// # Errors
///
/// As [`Dictionary::open`].
pub fn open(root: &Path) -> Result<Option<Dictionary>, Refused> {
    Dictionary::open(root, FILE)
}

/// Ask the shelf at `root` what the Aramaic dictionary says of `word`.
#[must_use]
pub fn answer(root: &Path, word: &str) -> Answer {
    super::answer(root, FILE, word)
}
