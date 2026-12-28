//! One whole-file write, done the only way a whole-file write may be done.
//!
//! `std::fs::write` opens with `O_TRUNC`. From the moment of the open until the
//! write returns, the file on disk is **empty**. A crash, a power loss, a full
//! disk or a killed process inside that window leaves a truncated file where
//! the reader's shelf was — and here the file that was being rewritten is
//! `segments.jsonl`, the very thing that says which permanent name belongs to
//! which text. A torn one reads back as nothing, [`crate::import::Previous`]
//! believes it, and the next import mints ordinals from enumeration position
//! again: every correction, mark and link anchored to the old names now points
//! at shifted text. That is T1, through a tidy-up.
//!
//! The argument in full — what is promised, what is not, and why rename rather
//! than anything cleverer — lives in `girsa_personal::beside`, which had it
//! before this crate did. This crate cannot depend on that one (this is the
//! leaf), so the four lines live here too; the name is the same because the
//! doctrine is.
//!
//! # What this does not promise
//!
//! Atomic against a crash: yes — the file at `path` is always either the old
//! contents or the new ones, never a prefix of either. Durable against power
//! loss: no — neither the bytes nor the directory entry are fsynced, which for
//! an import run of hours is the right trade by a wide margin.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// How long a lock may be held before another process assumes its holder died.
const STALE_AFTER: Duration = Duration::from_secs(30);

/// How long to keep trying before giving up and doing the write anyway.
const WAIT_FOR: Duration = Duration::from_secs(5);

/// One try's pause. Short, because the thing being waited for is milliseconds.
const BETWEEN: Duration = Duration::from_millis(10);

/// Where the half-written file lives while it is being written.
///
/// Beside the real one, in the same directory, because `rename` across a
/// filesystem boundary is a copy and a delete rather than one step. The
/// extension is **appended** rather than replaced, so `segments.jsonl` becomes
/// `segments.jsonl.part` and not `segments.part`: two files whose names differ
/// only by extension would otherwise share a temp file and race each other's
/// writes — which is exactly the shape a work's `work.json` and a hypothetical
/// sibling do not have but its `.ksav` exports do.
#[must_use]
pub fn temp_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".part");
    PathBuf::from(name)
}

/// Write `body` to `path` so that the file is never seen half-written.
///
/// Creates the parent directory if it is not there.
///
/// # Errors
///
/// If the directory cannot be made, the file beside cannot be written, or the
/// rename over the real one fails. The half-written file is removed on the way
/// out of a failed rename, so a failure does not leave litter beside the shelf.
pub fn write(path: &Path, body: impl AsRef<[u8]>) -> std::io::Result<()> {
    let temp = stage(path, body)?;
    publish(&temp, path)
}

/// Write `body` beside `path` and return the temp file, still unpublished.
///
/// Split out so a set of files can all be written before any of them replaces
/// the reader's copies: a full disk that fails the third file must not leave
/// the first two already swapped in. The temp is removed if writing it fails.
///
/// # Errors
///
/// If the parent directory cannot be made, the file beside cannot be created,
/// written or flushed.
pub fn stage(path: &Path, body: impl AsRef<[u8]>) -> std::io::Result<PathBuf> {
    if let Some(dir) = path.parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir)?;
        }
    }
    let temp = temp_path(path);
    let mut f = std::fs::File::create(&temp)?;
    let wrote = (|| -> std::io::Result<()> {
        f.write_all(body.as_ref())?;
        f.flush()?;
        Ok(())
    })();
    drop(f);
    if let Err(e) = wrote {
        // Best effort, and deliberately not reported: the error worth returning
        // is the one that says the write did not happen, not a second one about
        // cleaning up the file that proves it. Without this a full disk left a
        // truncated `.part` beside every failed write forever.
        let _ = std::fs::remove_file(&temp);
        return Err(e);
    }
    Ok(temp)
}

/// Rename a staged temp file over its real path, removing it if that fails.
///
/// # Errors
///
/// If the rename fails. The temp is removed on the way out.
pub fn publish(temp: &Path, path: &Path) -> std::io::Result<()> {
    if let Err(e) = std::fs::rename(temp, path) {
        // Best effort, and deliberately not reported: the error worth returning
        // is the one that says the write did not happen, not a second one about
        // cleaning up the file that proves it.
        let _ = std::fs::remove_file(temp);
        return Err(e);
    }
    Ok(())
}

/// Where the lock for a path lives: beside it, named after it.
///
/// The personal layer keeps its locks the same way; this crate is the leaf and
/// cannot depend on that one, so the same small advisory lock lives here too.
#[must_use]
pub fn lock_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".lock");
    PathBuf::from(name)
}

/// A held lock. Releases when it drops, however the scope ends.
#[derive(Debug)]
pub struct Held {
    path: PathBuf,
    /// What this holder wrote inside the lock file, so a drop can tell its
    /// own lock from one a later holder has taken over.
    token: String,
}

impl Drop for Held {
    fn drop(&mut self) {
        // A holder paused past `STALE_AFTER` loses the lock: the next writer
        // breaks it and writes its own file. Removing unconditionally let the
        // old holder's drop delete the new holder's lock, and a third writer
        // then walked straight in while the second was still writing.
        //
        // Best effort and deliberately silent. A lock file that outlives its
        // holder is broken by the next writer after `STALE_AFTER`.
        if std::fs::read_to_string(&self.path).is_ok_and(|held| held.trim() == self.token) {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

/// A string no two holders in this process share, and no other process shares
/// because the pid is in it.
fn fresh_token() -> String {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    format!(
        "{}-{nanos}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )
}

/// Take the advisory lock on `path`, waiting for whoever has it.
///
/// Returns `None` if the wait ran out, which is the caller's cue to go ahead
/// anyway — the caller is holding the reader's data and a racy write beats no
/// write at all.
#[must_use]
pub fn hold(path: &Path) -> Option<Held> {
    let lock = lock_path(path);
    let until = SystemTime::now() + WAIT_FOR;
    loop {
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&lock)
        {
            Ok(mut file) => {
                let mine = fresh_token();
                // The token lives in the lock file so a drop can prove the
                // file is still the one it made. A failed write leaves an
                // empty file no holder will own, which goes stale on its own.
                let _ = file.write_all(mine.as_bytes());
                return Some(Held {
                    path: lock,
                    token: mine,
                });
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                if is_stale(&lock) {
                    // The holder is gone. Removing it does not take the lock —
                    // the next turn of the loop does that.
                    let _ = std::fs::remove_file(&lock);
                    continue;
                }
                if SystemTime::now() >= until {
                    return None;
                }
                std::thread::sleep(BETWEEN);
            }
            // The directory is not there, or the shelf is read-only. Neither
            // is a thing waiting fixes, and the caller's own write is about to
            // report it properly.
            Err(_) => return None,
        }
    }
}

/// Whether a lock file is old enough that its holder is presumed dead.
fn is_stale(lock: &Path) -> bool {
    let Ok(when) = std::fs::metadata(lock).and_then(|m| m.modified()) else {
        return true;
    };
    SystemTime::now()
        .duration_since(when)
        .is_ok_and(|since| since > STALE_AFTER)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join("girsa-corpus-beside");
        std::fs::create_dir_all(&dir).expect("a scratch directory");
        dir.join(name)
    }

    #[test]
    fn the_file_is_the_new_contents_and_the_temp_file_is_gone() {
        let path = scratch("plain.jsonl");
        write(&path, "ראשון").expect("writes");
        write(&path, "שני").expect("writes again");
        assert_eq!(std::fs::read_to_string(&path).expect("reads"), "שני");
        assert!(!temp_path(&path).exists(), "no litter beside the shelf");
    }

    #[test]
    fn two_files_that_differ_only_by_extension_do_not_share_a_temp_file() {
        let one = scratch("berakhot.json");
        let two = scratch("berakhot.jsonl");
        assert_ne!(temp_path(&one), temp_path(&two));
    }

    /// The whole point: a reader of the final path never sees a prefix.
    #[test]
    fn a_missing_directory_is_made_and_the_rename_is_one_step() {
        let path = scratch("made/up/deep/segments.jsonl");
        let _ = std::fs::remove_dir_all(path.parent().expect("has a parent"));
        write(&path, "{\"id\":\"a\"}\n").expect("writes");
        assert_eq!(
            std::fs::read_to_string(&path).expect("reads"),
            "{\"id\":\"a\"}\n"
        );
    }

    #[test]
    fn a_write_that_cannot_replace_its_target_leaves_no_temp_behind() {
        let path = scratch("target-is-a-directory");
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("a directory where the file would be");
        std::fs::write(path.join("keep"), "here").expect("its contents");
        let _ = std::fs::remove_file(temp_path(&path));

        let failed = write(&path, "new contents");
        assert!(failed.is_err(), "a rename over a directory cannot succeed");
        assert!(
            !temp_path(&path).exists(),
            "the half-written temp file was left beside the target"
        );
        assert_eq!(
            std::fs::read_to_string(path.join("keep")).expect("reads"),
            "here",
            "the directory and its contents were touched"
        );
        let _ = std::fs::remove_dir_all(&path);
    }

    #[test]
    fn a_held_lock_makes_the_next_writer_wait_and_is_released_on_drop() {
        let path = scratch("locked.jsonl");
        let lock = lock_path(&path);
        let _ = std::fs::remove_file(&lock);
        let held = hold(&path).expect("takes the lock");
        assert!(lock.exists(), "the lock file is there while it is held");
        let released = lock.clone();
        let releaser = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(150));
            let _ = std::fs::remove_file(&released);
        });
        let started = SystemTime::now();
        let second = hold(&path).expect("waits for the lock and then takes it");
        let waited = started.elapsed().expect("a duration");
        releaser.join().expect("the releaser finishes");
        assert!(
            waited >= Duration::from_millis(100),
            "the second writer did not wait for the lock: {waited:?}"
        );
        drop(second);
        drop(held);
        assert!(!lock.exists(), "the lock is released on drop");
    }

    /// A holder that was paused past the limit has lost the lock. Its drop
    /// must not remove the new holder's lock file.
    #[test]
    fn a_broken_holder_does_not_release_the_new_holders_lock() {
        let path = scratch("taken-over.jsonl");
        let first = hold(&path).expect("takes it");
        let lock = lock_path(&path);
        let file = std::fs::OpenOptions::new()
            .write(true)
            .open(&lock)
            .expect("the lock file");
        file.set_modified(SystemTime::now() - STALE_AFTER - Duration::from_secs(1))
            .expect("its age is set");
        drop(file);

        let second = hold(&path).expect("breaks the stale lock and takes it");
        drop(first);
        assert!(
            lock.exists(),
            "the old holder's drop removed the lock the new holder owns"
        );
        drop(second);
        assert!(!lock.exists(), "the holder that still owns it releases it");
    }
}
