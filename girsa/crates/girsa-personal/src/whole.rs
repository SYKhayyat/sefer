//! Whole-file JSON stores: one writer at a time, and a change applied to the
//! file as it is now.
//!
//! # What was wrong
//!
//! A whole-file store reads a JSON file into memory at open, changes its copy
//! and writes the whole copy back. Two windows on one personal layer — the
//! duplicate process the second sitting found, or a program and a window — each
//! hold their own copy. Window A saves a change; window B, still holding the
//! copy it read before A saved, writes the whole file back and **A's change is
//! gone with no error on either side**. The last writer wins, and the loser's
//! work is not anywhere.
//!
//! The append-only stores ([`crate::Log`]) do not have this shape: a record is
//! appended and a later line for the same key wins, so both writers' records
//! survive. This module is the same protection for the stores that are one JSON
//! document rather than a log: [`update`] holds the cross-process lock from
//! [`crate::lock`], reads the document **as it is on disk now**, applies the one
//! change to that, and writes it beside and renamed over. Two windows changing
//! different keys (or different fields) both keep their work; two changing the
//! same key resolve to the later one, which is the only meaning "later" has.
//!
//! # What it does not promise
//!
//! A file that exists and will not read or parse is an **error**, not an empty
//! document. Overwriting it with a document built from the default would lose
//! the one copy of whatever is there; the loaders in this layer already move a
//! damaged file aside and say so, and this refuses rather than doing it again.
//! A file that is not there yet is [`Default`], the same answer a first run
//! gets.
//!
//! The lock waits as [`crate::lock::hold`] waits and, after its timeout, goes
//! ahead anyway: the alternative is refusing to save a reader's own change.
//! These stores are small and the write is milliseconds; the window is the
//! same one the log's compaction already takes.

use std::path::Path;

use serde::de::DeserializeOwned;
use serde::Serialize;

/// A change that was refused, or the file that could not be read or written.
#[derive(Debug)]
pub enum UpdateError<E> {
    Io(std::io::Error),
    Refused(E),
}

impl<E: std::fmt::Display> std::fmt::Display for UpdateError<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => e.fmt(f),
            Self::Refused(e) => e.fmt(f),
        }
    }
}

impl<E: std::fmt::Debug + std::fmt::Display> std::error::Error for UpdateError<E> {}

/// The document on disk now, or `Default` when there is no file yet.
fn read<T>(path: &Path) -> std::io::Result<T>
where
    T: DeserializeOwned + Default,
{
    match std::fs::read(path) {
        Ok(bytes) => serde_json::from_slice::<T>(&bytes)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(e),
    }
}

/// Write the document beside and renamed over, never truncated in place.
fn write<T>(path: &Path, value: &T) -> std::io::Result<()>
where
    T: Serialize,
{
    let body = serde_json::to_vec_pretty(value)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    crate::beside::write(path, body)
}

/// Read the file as it is now, apply `change`, write it back under the
/// cross-process lock, and return what is now on disk together with what
/// `change` returned.
///
/// # Errors
///
/// If the file exists and will not read as `T`, will not serialize, or cannot
/// be written and renamed. A file that is not there yet is `T::default()`.
pub fn update<T, R>(path: &Path, change: impl FnOnce(&mut T) -> R) -> std::io::Result<(T, R)>
where
    T: Serialize + DeserializeOwned + Default,
{
    let _held = crate::lock::hold(path);
    let mut next = read::<T>(path)?;
    let result = change(&mut next);
    write(path, &next)?;
    Ok((next, result))
}

/// [`update`] where the change itself may refuse. Nothing is written when it
/// does.
///
/// # Errors
///
/// [`UpdateError::Refused`] when `change` refuses, and [`UpdateError::Io`] for
/// the same read and write failures as [`update`].
pub fn try_update<T, R, E>(
    path: &Path,
    change: impl FnOnce(&mut T) -> Result<R, E>,
) -> Result<(T, R), UpdateError<E>>
where
    T: Serialize + DeserializeOwned + Default,
{
    let _held = crate::lock::hold(path);
    let mut next = read::<T>(path).map_err(UpdateError::Io)?;
    let result = change(&mut next).map_err(UpdateError::Refused)?;
    write(path, &next).map_err(UpdateError::Io)?;
    Ok((next, result))
}

#[cfg(test)]
mod tests {
    // A panic in a test is a failure report. The workspace denies these in
    // library code, where a panic would take the reader's window with it.
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use serde::Deserialize;
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    #[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
    struct Pins {
        #[serde(flatten)]
        of: BTreeMap<String, String>,
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("girsa-whole-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        dir.join("pins.json")
    }

    #[test]
    fn two_windows_changing_different_keys_keep_both_changes() {
        // The shape the whole-file stores had: two windows read the same file,
        // each edits its own key and writes the whole document back. The second
        // save replaced the first because it wrote the copy read before the
        // first saved. `update` reads the file as it is now under the lock, so
        // the later change lands on top of the earlier one.
        let path = scratch("two-windows");
        let (_, _) = update::<Pins, ()>(&path, |pins| {
            pins.of.insert("a".into(), "first".into());
        })
        .expect("writes");

        let (_, _) = update::<Pins, ()>(&path, |pins| {
            pins.of.insert("b".into(), "second".into());
        })
        .expect("writes");

        let disk: Pins = serde_json::from_slice(&std::fs::read(&path).expect("reads"))
            .expect("parses");
        assert_eq!(disk.of.get("a").map(String::as_str), Some("first"));
        assert_eq!(disk.of.get("b").map(String::as_str), Some("second"));
    }

    #[test]
    fn a_file_that_will_not_parse_is_not_overwritten() {
        let path = scratch("damaged");
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("the dir");
        std::fs::write(&path, "{ not json").expect("a damaged file");
        let refused = update::<Pins, ()>(&path, |pins| {
            pins.of.insert("a".into(), "first".into());
        });
        assert!(refused.is_err(), "a damaged file is not replaced");
        assert_eq!(
            std::fs::read_to_string(&path).expect("reads"),
            "{ not json",
            "the damaged bytes are still there"
        );
    }

    #[test]
    fn a_refused_change_writes_nothing() {
        let path = scratch("refused");
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("the dir");
        let refused = try_update::<Pins, (), &str>(&path, |pins| {
            pins.of.insert("a".into(), "first".into());
            Err("no")
        });
        assert!(matches!(refused, Err(UpdateError::Refused("no"))));
        assert!(!path.exists(), "a refused change left a file behind");
    }
}
