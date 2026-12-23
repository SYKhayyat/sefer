//! Holding lines by work, and writing them out so that running twice is the
//! same as running once.
//!
//! # Why this is a module and not a paragraph in two files
//!
//! [`crate::store::Writer`] and [`crate::inbound::Writer`] are two different
//! things — one files an edge under the work it comes **from** and the other
//! under the work it lands **on**, and only the second one writes a marker at
//! the end. What they were not two of is this: a `BTreeMap<String, String>` of
//! pending lines, a count, a set of shards this run has already opened, a
//! `buffered_bytes`, and a `flush` whose whole subtlety is one flag.
//!
//! `inbound.rs`'s header said so out loud — *"the same discipline as
//! [`crate::store::Writer`] and for the same reason"* — which is an accurate
//! description of a copy and is not a reason for one. The 9 August duplication
//! report filed it under *the copies that admit themselves in a comment*, and
//! the admission is the tell: somebody looked at both, understood they were the
//! same, wrote that down, and left two.
//!
//! # The flag, which is the only interesting line in here
//!
//! A run is many flushes, because four million edges do not fit in memory. So a
//! shard has to be **appended** to within a run. But appending to what the
//! *last* run left would silently double every link in the corpus — and the
//! import is a command somebody else is told to run, so running it twice has to
//! mean what running it once means.
//!
//! Hence `opened` (now `paths`): the first touch that reaches a work replaces
//! its shard, and every touch after it in the same run appends. One flag, in
//! one place, for both trees.
//!
//! # Written beside, renamed in at the end (F19)
//!
//! Writing straight into `edges.jsonl` made a run that stopped after its first
//! flush leave a short shard under the name of a whole one. Every shard this
//! module touches is therefore written to its beside-the-tree `.part` file
//! ([`girsa_corpus::beside::temp_path`]) and moved over the real shard only
//! when the run publishes. So a run stopped part of the way leaves every old
//! shard as it was, and the next run's first `spill` replaces the stale `.part`
//! it finds.
//!
//! Twenty flushes in one run do **not** rewrite the shard twenty times: `spill`
//! appends to the `.part` file across the run and `flush` publishes once.
//! `flush` is also what a caller that flushes repeatedly (the tests, and any
//! older caller) gets: it spills and then publishes, and a later flush in the
//! same run seeds the next `.part` from the published shard so that the
//! append-within-a-run promise still holds.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use girsa_corpus::beside::temp_path;

/// Lines waiting to be written, by the work they belong to.
#[derive(Debug, Default)]
pub(crate) struct Shards {
    by_work: BTreeMap<String, String>,
    written: usize,
    /// Shards this run has touched, and the real path each one belongs at.
    ///
    /// Presence means the shard has been opened in this run and must not be
    /// truncated again. The path is kept so a spilling run does not have to
    /// compute it (or trust a caller to compute the same one) on every flush.
    paths: BTreeMap<String, PathBuf>,
    /// Slugs whose `.part` file currently holds this run's unpublished bytes.
    staged: BTreeSet<String>,
}

impl Shards {
    /// Hold one line against `slug`. The trailing newline is this function's.
    ///
    /// The lookup comes before [`std::collections::BTreeMap::entry`] on
    /// purpose: `entry` needs an owned key, which would allocate the slug on
    /// every push — millions per import against thousands of works. A hit is
    /// the common case by three orders of magnitude, so the owned key is paid
    /// once per work and never per edge.
    pub(crate) fn add(&mut self, slug: &str, line: &str) {
        if let Some(body) = self.by_work.get_mut(slug) {
            body.push_str(line.trim_end());
            body.push('\n');
            self.written += 1;
            return;
        }
        let body = self.by_work.entry(slug.to_owned()).or_default();
        body.push_str(line.trim_end());
        body.push('\n');
        self.written += 1;
    }

    pub(crate) const fn len(&self) -> usize {
        self.written
    }

    /// How many bytes are being held, so a caller can flush before memory
    /// becomes the reason the run did not finish.
    pub(crate) fn buffered_bytes(&self) -> usize {
        self.by_work.values().map(String::len).sum()
    }

    /// Write everything held into each work's beside-the-tree `.part` file and
    /// forget it, without moving any of them over the real shards.
    ///
    /// This is the mid-run call: it keeps memory bounded and leaves the old
    /// graph standing under its own names until [`Shards::flush`] publishes.
    ///
    /// # Errors
    ///
    /// If a `.part` file cannot be created, seeded or written to.
    pub(crate) fn spill(
        &mut self,
        root: &Path,
        path_of: impl Fn(&Path, &str) -> PathBuf,
    ) -> Result<(), std::io::Error> {
        for (slug, body) in std::mem::take(&mut self.by_work) {
            let first_touch = !self.paths.contains_key(&slug);
            if first_touch {
                let path = path_of(root, &slug);
                if let Some(dir) = path.parent() {
                    if !dir.as_os_str().is_empty() {
                        fs::create_dir_all(dir)?;
                    }
                }
                self.paths.insert(slug.clone(), path);
            }
            let Some(path) = self.paths.get(&slug).cloned() else {
                continue;
            };
            let part = temp_path(&path);
            if first_touch {
                // A new run replaces the shard: start the beside file empty
                // (which also swallows a stale `.part` from a stopped run).
                self.staged.insert(slug.clone());
                let mut file = fs::File::create(&part)?;
                file.write_all(body.as_bytes())?;
            } else if self.staged.contains(&slug) {
                // Still the same run and the same unpublished file: append.
                let mut file = fs::OpenOptions::new().append(true).open(&part)?;
                file.write_all(body.as_bytes())?;
            } else {
                // This run published this slug on an earlier `flush`. Seed the
                // beside file from what is now the real shard so the second
                // flush appends rather than truncating what the first wrote.
                match fs::copy(&path, &part) {
                    Ok(_) => {}
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                        let _ = fs::File::create(&part)?;
                    }
                    Err(e) => return Err(e),
                }
                self.staged.insert(slug.clone());
                let mut file = fs::OpenOptions::new().append(true).open(&part)?;
                file.write_all(body.as_bytes())?;
            }
        }
        Ok(())
    }

    /// Move every staged `.part` file over the real shard it belongs to.
    ///
    /// A rename in the same directory is one step, so a reader never sees a
    /// short shard: either the old one is still there or the whole new one has
    /// landed.
    ///
    /// # Errors
    ///
    /// If a rename fails. The failure is returned after the remaining staged
    /// files have had their turn, and any file that did not move stays staged
    /// so a retry or `Drop` can clean up its `.part`.
    fn publish(&mut self) -> Result<(), std::io::Error> {
        let staged = std::mem::take(&mut self.staged);
        let mut failed = None;
        for slug in staged {
            let Some(path) = self.paths.get(&slug) else {
                continue;
            };
            let part = temp_path(path);
            if let Err(e) = fs::rename(&part, path) {
                if failed.is_none() {
                    failed = Some(e);
                }
                self.staged.insert(slug);
            }
        }
        match failed {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }

    /// Spill everything held and publish every staged shard.
    ///
    /// The first `flush` that touches a work replaces that work's shard; every
    /// flush after it in the same run appends. See the note on [`Shards`].
    ///
    /// # Errors
    ///
    /// If a `.part` file cannot be created or written to, or a rename fails.
    pub(crate) fn flush(
        &mut self,
        root: &Path,
        path_of: impl Fn(&Path, &str) -> PathBuf,
    ) -> Result<(), std::io::Error> {
        self.spill(root, path_of)?;
        self.publish()
    }
}

impl Drop for Shards {
    fn drop(&mut self) {
        // Only the beside files: a run that is dropped without publishing must
        // leave the real shards as they were. A process killed before this runs
        // leaves its `.part` files behind, which the next run's first spill
        // truncates.
        for slug in &self.staged {
            if let Some(path) = self.paths.get(slug) {
                let _ = fs::remove_file(temp_path(path));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    // A panic in a test is a failure report. The workspace denies these in
    // library code, where a panic would take the reader's window with it.
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    fn path_of(root: &Path, slug: &str) -> PathBuf {
        root.join(format!("{slug}.jsonl"))
    }

    #[test]
    fn running_it_twice_is_the_same_as_running_it_once() {
        // The property both writers had a test for, in two files, with two
        // names. It is one property and it belongs to `opened`.
        let dir = std::env::temp_dir().join("girsa-shards-twice");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("scratch");

        let mut once = Shards::default();
        once.add("berakhot", "{\"a\":1}");
        once.flush(&dir, path_of).expect("flushes");
        let after_one = fs::read_to_string(dir.join("berakhot.jsonl")).expect("reads");

        let mut again = Shards::default();
        again.add("berakhot", "{\"a\":1}");
        again.flush(&dir, path_of).expect("flushes");
        assert_eq!(
            fs::read_to_string(dir.join("berakhot.jsonl")).expect("reads"),
            after_one,
            "a second run replaces the shard rather than doubling it"
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_second_flush_in_one_run_appends() {
        // And the other half, which is the half that makes the flag necessary:
        // four million edges are many flushes, and the second one must not
        // throw the first one away.
        let dir = std::env::temp_dir().join("girsa-shards-appends");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("scratch");

        let mut shards = Shards::default();
        shards.add("berakhot", "one");
        shards.flush(&dir, path_of).expect("flushes");
        shards.add("berakhot", "two");
        shards.flush(&dir, path_of).expect("flushes");

        assert_eq!(
            fs::read_to_string(dir.join("berakhot.jsonl")).expect("reads"),
            "one\ntwo\n"
        );
        assert_eq!(shards.len(), 2);
        assert_eq!(shards.buffered_bytes(), 0, "flushing forgets what it wrote");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_spill_writes_beside_the_shard_and_leaves_the_old_one_standing() {
        // F19: the old graph is what a reader sees until the run publishes.
        let dir = std::env::temp_dir().join("girsa-shards-beside");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("scratch");
        let real = dir.join("berakhot.jsonl");
        fs::write(&real, "old\n").expect("the old shard");

        let mut shards = Shards::default();
        shards.add("berakhot", "new");
        shards.spill(&dir, path_of).expect("spills");
        assert_eq!(
            fs::read_to_string(&real).expect("reads"),
            "old\n",
            "a spill must not touch the shard under its own name"
        );
        assert_eq!(
            fs::read_to_string(temp_path(&real)).expect("reads"),
            "new\n",
            "the run's lines are in the beside file"
        );

        // A second spill in the same run appends to the beside file and still
        // leaves the real shard alone.
        shards.add("berakhot", "more");
        shards.spill(&dir, path_of).expect("spills again");
        assert_eq!(fs::read_to_string(&real).expect("reads"), "old\n");
        assert_eq!(
            fs::read_to_string(temp_path(&real)).expect("reads"),
            "new\nmore\n"
        );

        // Publishing moves the whole file over the old one in one step.
        shards.flush(&dir, path_of).expect("publishes");
        assert_eq!(fs::read_to_string(&real).expect("reads"), "new\nmore\n");
        assert!(
            !temp_path(&real).exists(),
            "no beside file is left after the publish"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_run_that_stops_after_a_spill_leaves_the_old_shard_whole() {
        // F19's resolving state: a writer stopped between a mid-run flush and
        // the end has written none of its shards under the real names.
        let dir = std::env::temp_dir().join("girsa-shards-stopped");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("scratch");
        let real = dir.join("berakhot.jsonl");
        fs::write(&real, "old\n").expect("the old shard");

        let mut shards = Shards::default();
        shards.add("berakhot", "new");
        shards.spill(&dir, path_of).expect("spills");
        // `forget` is the stopped process: no publish, no Drop cleanup.
        std::mem::forget(shards);
        assert_eq!(
            fs::read_to_string(&real).expect("reads"),
            "old\n",
            "a stopped run leaves the old shard, not a short new one"
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
