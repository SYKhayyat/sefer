//! The OCR queue (G9): which scan is read next, and whether the job is paused.
//!
//! A scan's *progress* already survives a restart: every page read is written
//! to `personal/words/<slug>/pages.jsonl`, and [`girsa_scan::Job`] reads that
//! log to say what is left. What did not survive — because nothing held it —
//! is the reader's **steering**: the order they put the scans in, and whether
//! they stopped the job before closing the window.
//!
//! So this is two fields and no new store for the pages themselves. The file is
//! `personal/ocr-queue.json`, beside `starts.json` and `proof-levels.json`, and
//! it is read and written the way they are: a file that will not parse is moved
//! aside rather than overwritten.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::trouble::{refuse, Code};

/// The reader's steering of the OCR job.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OcrQueue {
    /// Whether the job was stopped the last time it ran. Nothing starts a job
    /// from this flag: the window only reads when the reader asks, and this is
    /// what keeps a stopped job stopped across a restart.
    #[serde(default)]
    pub paused: bool,
    /// Slugs the reader has put at the front, most important first.
    #[serde(default)]
    pub order: Vec<String>,
}

/// Where the queue lives under a personal layer.
#[must_use]
pub fn path_in(personal: &Path) -> PathBuf {
    personal.join("ocr-queue.json")
}

impl OcrQueue {
    /// Read yours. A file that will not parse is moved aside rather than
    /// overwritten, like the start pages and the proof levels.
    #[must_use]
    pub fn load(personal: &Path) -> (Self, Option<String>) {
        let path = path_in(personal);
        let body = match std::fs::read(&path) {
            Ok(body) => body,
            // No file yet is a first run, and saying so would be noise.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return (Self::default(), None);
            }
            // A file that exists and will not be read is the same class as one
            // that will not parse: saying nothing would let the next save
            // overwrite it with the default queue.
            Err(e) => {
                let where_it_went = girsa_personal::beside::keep_aside(&path);
                return (
                    Self::default(),
                    Some(refuse(
                        Code::Unreadable,
                        format!(
                            "the OCR queue would not read ({e}) — {where_it_went}, \
                             and the scans are read in shelf order"
                        ),
                    )),
                );
            }
        };
        match serde_json::from_slice::<Self>(&body) {
            Ok(queue) => (queue, None),
            Err(e) => {
                let where_it_went = girsa_personal::beside::keep_aside(&path);
                (
                    Self::default(),
                    Some(refuse(
                        Code::Unreadable,
                        format!(
                            "the OCR queue would not read ({e}) — {where_it_went}, \
                             and the scans are read in shelf order"
                        ),
                    )),
                )
            }
        }
    }

    /// # Errors
    ///
    /// If the personal layer cannot be written.
    pub fn save(&self, personal: &Path) -> std::io::Result<()> {
        let body = serde_json::to_vec_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        girsa_personal::beside::write(&path_in(personal), body)
    }

    /// Put a scan at the front of the queue.
    ///
    /// A scan already in the order moves rather than being added twice: the
    /// list is a priority order, not a history of clicks.
    pub fn prioritise(&mut self, slug: &str) {
        self.order.retain(|kept| kept != slug);
        self.order.insert(0, slug.to_string());
    }

    /// Forget a scan that is no longer on the shelf (it was removed, or its
    /// file was renamed). Kept separate from [`Self::prioritise`] because the
    /// queue should not name a sefer that is not there.
    pub fn forget(&mut self, slug: &str) {
        self.order.retain(|kept| kept != slug);
    }

    /// Put the priority list in front of the shelf's order, dropping names the
    /// shelf no longer has and anything not a scan.
    #[must_use]
    pub fn arrange(&self, on_shelf: &[String]) -> Vec<String> {
        let mut out = Vec::with_capacity(on_shelf.len());
        for slug in &self.order {
            if on_shelf.iter().any(|there| there == slug) && !out.contains(slug) {
                out.push(slug.clone());
            }
        }
        for slug in on_shelf {
            if !out.contains(slug) {
                out.push(slug.clone());
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("girsa-ocr-queue-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn a_prioritised_scan_moves_to_the_front_and_is_not_added_twice() {
        let mut queue = OcrQueue::default();
        queue.prioritise("b");
        queue.prioritise("a");
        queue.prioritise("b");
        assert_eq!(queue.order, vec!["b".to_string(), "a".to_string()]);
    }

    #[test]
    fn the_arrangement_puts_the_readers_order_before_the_shelf_and_keeps_every_scan() {
        let mut queue = OcrQueue::default();
        queue.prioritise("c");
        queue.prioritise("gone");
        let shelved = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        assert_eq!(queue.arrange(&shelved), vec!["c", "a", "b"]);
    }

    #[test]
    fn pause_survives_a_round_trip_through_the_personal_layer() {
        let dir = scratch("roundtrip");
        std::fs::create_dir_all(&dir).unwrap();
        let mut queue = OcrQueue {
            paused: true,
            ..OcrQueue::default()
        };
        queue.prioritise("scan/one");
        queue.save(&dir).unwrap();
        let (read, trouble) = OcrQueue::load(&dir);
        assert!(trouble.is_none());
        assert_eq!(read, queue);
    }

    #[test]
    fn an_unreadable_queue_is_moved_aside_and_not_overwritten() {
        let dir = scratch("broken");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(path_in(&dir), b"{ not json").unwrap();
        let (read, trouble) = OcrQueue::load(&dir);
        assert_eq!(read, OcrQueue::default());
        assert!(trouble.is_some());
        assert!(dir.join("ocr-queue.json.unreadable").exists());
    }

    #[test]
    fn a_second_damaged_queue_keeps_both_damaged_files() {
        let dir = scratch("broken-twice");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(path_in(&dir), b"{ one").unwrap();
        let _ = OcrQueue::load(&dir);
        std::fs::write(path_in(&dir), b"{ two").unwrap();
        let _ = OcrQueue::load(&dir);
        assert_eq!(
            std::fs::read(dir.join("ocr-queue.json.unreadable")).unwrap(),
            b"{ one"
        );
        assert_eq!(
            std::fs::read(dir.join("ocr-queue.json.unreadable.2")).unwrap(),
            b"{ two"
        );
    }

    #[test]
    fn a_queue_path_that_will_not_read_is_reported_not_taken_as_empty() {
        let dir = scratch("unreadable-path");
        std::fs::create_dir_all(path_in(&dir)).unwrap();
        let (read, trouble) = OcrQueue::load(&dir);
        assert_eq!(read, OcrQueue::default());
        assert!(
            trouble.is_some(),
            "a path that exists and cannot be read is not a first run"
        );
    }

    #[test]
    fn two_windows_changing_the_queue_keep_both_changes() {
        // Both windows read the (empty) queue before either saved; the second
        // window's whole-file save dropped the first window's prioritisation.
        let dir = scratch("two-windows");
        let (_, ()) = girsa_personal::whole::update::<OcrQueue, ()>(&path_in(&dir), |next| {
            next.prioritise("scan/one")
        })
        .unwrap();
        let (_, ()) = girsa_personal::whole::update::<OcrQueue, ()>(&path_in(&dir), |next| {
            next.prioritise("scan/two")
        })
        .unwrap();
        let (disk, trouble) = OcrQueue::load(&dir);
        assert!(trouble.is_none());
        assert_eq!(
            disk.order,
            vec!["scan/two".to_string(), "scan/one".to_string()]
        );
    }
}
