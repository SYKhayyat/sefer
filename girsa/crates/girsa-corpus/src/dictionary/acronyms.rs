//! The rashei-tevot dictionary — what an acronym stands for (#22 item 2).
//!
//! `acronyms.json` at the corpus root, read by [`crate::dictionary`]. **No rows
//! ship**: the collection is a data decision and nothing here invents an
//! expansion. Until one is chosen every shelf answers [`Answer::NoFile`].

use std::path::Path;

pub use super::{Answer, Dictionary, Entry, Refused};

/// The file's name under the corpus root.
pub const FILE: &str = "acronyms.json";

/// Read the file's text as the rashei-tevot dictionary.
///
/// # Errors
///
/// As [`Dictionary::read`].
pub fn read(json: &str) -> Result<Dictionary, Refused> {
    Dictionary::read(FILE, json)
}

/// Open `acronyms.json` under a corpus root.
///
/// # Errors
///
/// As [`Dictionary::open`].
pub fn open(root: &Path) -> Result<Option<Dictionary>, Refused> {
    Dictionary::open(root, FILE)
}

/// Ask the shelf at `root` what the rashei-tevot dictionary says of `acronym`.
#[must_use]
pub fn answer(root: &Path, acronym: &str) -> Answer {
    super::answer(root, FILE, acronym)
}
