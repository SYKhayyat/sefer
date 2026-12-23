//! Where the people the register names were, where a file says so (#46).
//!
//! The map on the Commentators surface is the one thing the corpus does not
//! carry: a [`crate::work::Work`] records an author, an era and composition
//! dates, and no geography at all. A place is therefore editorial data in a
//! file of its own, `places.json` at the corpus root, and it is refused rather
//! than answered when it cannot say which edition its words came from or where
//! they came from — the same rule [`crate::biography`] applies to prose.
//!
//! # The file
//!
//! ```json
//! {
//!   "version": "2026-12-22",
//!   "source": "a registry of places",
//!   "people": [
//!     {"name": "Example Person", "place": "Exampleville",
//!      "latitude": 12.5, "longitude": -34.25},
//!     {"name": "Another", "place": "Nowhere", "source": "another registry"}
//!   ]
//! }
//! ```
//!
//! `place` is required and `latitude`/`longitude` are optional beside it: the
//! timeline is always the available surface, and a map can plot only what a
//! file states as coordinates. One coordinate without the other is refused
//! rather than half-plotted, and a coordinate outside the earth's range is
//! refused rather than clamped.
//!
//! # What it will not do
//!
//! - **Give one man another's place.** The join is the register's own key
//!   (`girsa_hebrew::normalize`, as [`crate::commentator::key_of`] uses it), so
//!   any spelling the register takes finds the same entry and nothing nearer
//!   is tried. Two entries under one key are two places claimed for one name;
//!   choosing between them would be this module deciding where he was, so the
//!   file is refused and both spellings are named.
//! - **Answer without provenance.** An entry with no source of its own in a
//!   file that states none, or a file with no version, is refused whole. A
//!   place whose origin was dropped on the way in reads like one that never had
//!   an origin.
//! - **Make an absence look like a place.** *There is no file*, *the file was
//!   refused* and *the file says nothing of this name* are three answers
//!   ([`Answer`]), and none of them is an empty place.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

/// The file's name under the corpus root.
pub const FILE: &str = "places.json";

/// Where a place is on the earth, in degrees.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
pub struct Coordinates {
    pub latitude: f64,
    pub longitude: f64,
}

/// One person's place, with the provenance every answer carries.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Place {
    /// The name as the file writes it, which need not be the register's
    /// spelling: the two are joined by key and neither is rewritten.
    pub name: String,
    /// The place as the file writes it.
    pub place: String,
    /// Where it is, when the file gives both coordinates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coordinates: Option<Coordinates>,
    /// Where the place came from: the entry's own source, else the file's.
    pub source: String,
    /// The edition of the file it was read out of.
    pub version: String,
}

/// Why a places file was not read.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum Refused {
    #[error("{FILE} could not be read: {0}")]
    Unreadable(String),
    #[error("{FILE} is not the shape this reads: {0}")]
    Shape(String),
    #[error("{FILE} states no version, so an answer could not say which edition it came from")]
    NoVersion,
    #[error("{FILE} entry {at} has no name")]
    Nameless { at: usize },
    #[error("{FILE} entry {at} has no place under it")]
    Placeless { at: usize },
    #[error("{FILE} entry {at} does not say where the place came from")]
    NoSource { at: usize },
    #[error("{FILE} entry {at} gives one coordinate and not the other")]
    HalfCoordinates { at: usize },
    #[error(
        "{FILE} entry {at} has latitude {latitude} or longitude {longitude}, which is not on the map"
    )]
    OffTheMap {
        at: usize,
        latitude: f64,
        longitude: f64,
    },
    #[error(
        "{FILE} has two places for one name, {first} at {first_place} and {second} at \
         {second_place}, and nothing here chooses between them"
    )]
    Twice {
        first: String,
        first_place: String,
        second: String,
        second_place: String,
    },
}

#[derive(serde::Deserialize)]
struct OnDisk {
    #[serde(default)]
    version: Option<String>,
    #[serde(default)]
    source: Option<String>,
    people: Vec<Entry>,
}

#[derive(serde::Deserialize)]
struct Entry {
    name: String,
    #[serde(default)]
    place: Option<String>,
    #[serde(default)]
    latitude: Option<f64>,
    #[serde(default)]
    longitude: Option<f64>,
    #[serde(default)]
    source: Option<String>,
}

/// A field that is there and says something.
fn stated(field: Option<String>) -> Option<String> {
    field
        .map(|said| said.trim().to_string())
        .filter(|said| !said.is_empty())
}

/// A places file that was read, keyed the way the register is.
#[derive(Debug, Clone, Default)]
pub struct Places {
    version: String,
    by_key: BTreeMap<String, Place>,
}

impl Places {
    /// Read the file's text.
    ///
    /// # Errors
    ///
    /// [`Refused`], for the whole file, when any entry could not be answered
    /// from honestly: one bad entry is not skipped, because a reader told
    /// *nothing is written of where he was* cannot see that something was and
    /// was dropped.
    pub fn read(json: &str) -> Result<Self, Refused> {
        let on_disk: OnDisk =
            serde_json::from_str(json).map_err(|e| Refused::Shape(e.to_string()))?;
        let version = stated(on_disk.version).ok_or(Refused::NoVersion)?;
        let file_source = stated(on_disk.source);
        let mut by_key: BTreeMap<String, Place> = BTreeMap::new();
        for (at, entry) in on_disk.people.into_iter().enumerate() {
            let at = at + 1;
            let name = entry.name.trim().to_string();
            let key = girsa_hebrew::normalize(&name);
            if key.is_empty() {
                return Err(Refused::Nameless { at });
            }
            let Some(place) = stated(entry.place) else {
                return Err(Refused::Placeless { at });
            };
            let coordinates = match (entry.latitude, entry.longitude) {
                (None, None) => None,
                (Some(latitude), Some(longitude)) => {
                    if !(-90.0..=90.0).contains(&latitude) || !(-180.0..=180.0).contains(&longitude)
                    {
                        return Err(Refused::OffTheMap {
                            at,
                            latitude,
                            longitude,
                        });
                    }
                    Some(Coordinates {
                        latitude,
                        longitude,
                    })
                }
                _ => return Err(Refused::HalfCoordinates { at }),
            };
            let Some(source) = stated(entry.source).or_else(|| file_source.clone()) else {
                return Err(Refused::NoSource { at });
            };
            if let Some(already) = by_key.get(&key) {
                return Err(Refused::Twice {
                    first: already.name.clone(),
                    first_place: already.place.clone(),
                    second: name,
                    second_place: place,
                });
            }
            by_key.insert(
                key,
                Place {
                    name,
                    place,
                    coordinates,
                    source,
                    version: version.clone(),
                },
            );
        }
        Ok(Self { version, by_key })
    }

    /// Open the file under a corpus root. `Ok(None)` is a shelf with no such
    /// file, which is the ordinary case and not a failure.
    ///
    /// # Errors
    ///
    /// [`Refused`] when there is a file and it could not be read as one.
    pub fn open(root: &Path) -> Result<Option<Self>, Refused> {
        match std::fs::read_to_string(root.join(FILE)) {
            Ok(json) => Self::read(&json).map(Some),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(Refused::Unreadable(e.to_string())),
        }
    }

    /// What the file says of this name, by any spelling the register takes.
    #[must_use]
    pub fn of(&self, name: &str) -> Option<&Place> {
        self.by_key.get(&girsa_hebrew::normalize(name))
    }

    /// The edition of the file.
    #[must_use]
    pub fn version(&self) -> &str {
        &self.version
    }

    /// How many people the file places.
    #[must_use]
    pub fn len(&self) -> usize {
        self.by_key.len()
    }

    /// Whether the file places nobody.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.by_key.is_empty()
    }
}

/// What a shelf says when asked for one person's place.
///
/// Four states, because there are four different things a reader could be
/// told, and only the last of them is about the person.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Answer {
    /// The shelf has no places file: nothing is told here of anybody.
    NoFile,
    /// There is a file and it was refused, so it was not answered from.
    Unread { why: String },
    /// The file was read and has nothing under this name. `people` is how many
    /// it does place, so the silence can be weighed.
    Silent { version: String, people: usize },
    /// What the file says, and where it says it got it.
    Told(Place),
}

/// What the file's metadata says about the bytes last parsed for a root.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Stamp {
    path: PathBuf,
    modified: Option<SystemTime>,
    len: u64,
    #[cfg(unix)]
    inode: (u64, u64),
}

impl Stamp {
    fn of(path: &Path) -> Option<Self> {
        let metadata = std::fs::metadata(path).ok()?;
        Some(Self {
            path: path.to_path_buf(),
            modified: metadata.modified().ok(),
            len: metadata.len(),
            #[cfg(unix)]
            inode: {
                use std::os::unix::fs::MetadataExt;
                (metadata.dev(), metadata.ino())
            },
        })
    }
}

/// A parsed file or refusal, tied to the stamp of the file it came from.
struct Cached {
    stamp: Stamp,
    value: Result<Places, Refused>,
}

/// Process-wide cache of `places.json` by its path (#46).
///
/// The file is small, but a timeline or a map asking about many people in a
/// row should not parse it every time — the same rule [`crate::biography`]
/// keeps. The cache is invalidated by the file's metadata (modification time,
/// length and, on Unix, inode), so replacing or rewriting the file is seen on
/// the next call; the value is shared as a clone.
fn cache() -> &'static Mutex<BTreeMap<PathBuf, Cached>> {
    static CACHE: OnceLock<Mutex<BTreeMap<PathBuf, Cached>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(BTreeMap::new()))
}

/// Read the file, reusing the last parse when its metadata is unchanged.
fn read_cached(root: &Path) -> Result<Option<Places>, Refused> {
    let path = root.join(FILE);
    let Some(stamp) = Stamp::of(&path) else {
        // Missing or unreadable metadata: fall through to the ordinary open so
        // the error is the same one `Places::open` would give.
        return Places::open(root);
    };
    if let Ok(guard) = cache().lock() {
        if let Some(hit) = guard.get(&path) {
            if hit.stamp == stamp {
                return hit.value.clone().map(Some);
            }
        }
    }
    let value = Places::open(root);
    let value = match value {
        Ok(Some(file)) => Ok(file),
        Ok(None) => return Ok(None),
        Err(refused) => Err(refused),
    };
    if let Ok(mut guard) = cache().lock() {
        guard.insert(
            path,
            Cached {
                stamp,
                value: value.clone(),
            },
        );
    }
    value.map(Some)
}

/// Ask the shelf at `root` about `name`.
///
/// The parsed file is cached per root and revalidated against the file's
/// metadata on every call, so a replaced edition is read afresh while repeated
/// questions about one unchanged file do not re-parse it.
#[must_use]
pub fn answer(root: &Path, name: &str) -> Answer {
    match read_cached(root) {
        Ok(None) => Answer::NoFile,
        Err(refused) => Answer::Unread {
            why: refused.to_string(),
        },
        Ok(Some(file)) => file.of(name).cloned().map_or_else(
            || Answer::Silent {
                version: file.version().to_string(),
                people: file.len(),
            },
            Answer::Told,
        ),
    }
}
