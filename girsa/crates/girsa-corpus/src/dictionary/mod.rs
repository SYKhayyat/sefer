//! The two lexical lookups a reader reaches for: an Aramaic–Hebrew dictionary
//! and one of rashei tevot (#22 items 1–2).
//!
//! # What this is, and what it is not
//!
//! Otzaria ships two dictionaries beside its library, and this tree has neither
//! dataset. What is here is therefore the **shape and the reader**: a versioned
//! file at the corpus root, every entry naming the source it came from, and a
//! lookup that answers from it — or says honestly that there is no file, that
//! the file was refused, or that the file says nothing under this word. **No
//! rows ship and none are invented.** Until a collection is chosen every shelf
//! answers `no_file`; the loader is exercised only by tests whose words are
//! made up and say so.
//!
//! # The file
//!
//! `aramaic.json` ([`aramaic`]) and `acronyms.json` ([`acronyms`]) at the
//! corpus root, beside `lexicon.tsv`:
//!
//! ```json
//! {
//!   "version": "2026-12-18",
//!   "source": "the collection these were copied from",
//!   "entries": [
//!     {"headword": "…", "meaning": "…"},
//!     {"headword": "…", "meaning": "…", "source": "another book"}
//!   ]
//! }
//! ```
//!
//! `version` is the file's own word for its edition and is not parsed: it is
//! carried into every answer so two answers about one word can be told apart by
//! the file they came from. `source` on an entry overrides the file's.
//!
//! # What it will not do
//!
//! - **Give one word another's meaning.** The join is the normalizer the rest
//!   of the tree uses (`girsa_hebrew::normalize`, as [`crate::commentator`] and
//!   [`crate::biography`] do), so the two spellings of gershayim and a final
//!   letter against its medial form find the same entry — and nothing nearer
//!   than that is tried. One letter away is another word.
//! - **Choose between senses.** A dictionary legitimately lists more than one
//!   meaning (or expansion) under one headword, so every entry under the key is
//!   kept, in the order the file wrote them. This is the difference from
//!   [`crate::biography`], where two entries under one name are two lives claimed
//!   for one man and the file is refused.
//! - **Answer without provenance.** An entry with no source of its own in a
//!   file that states none, or a file with no version, is refused whole. A
//!   meaning whose origin was dropped on the way in reads exactly like one that
//!   never had an origin.
//! - **Make an absence look like a word.** *There is no file*, *the file was
//!   refused*, *the file says nothing of this word* and *the file says this* are
//!   four answers ([`Answer`]), and none of the nothings is an empty meaning.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

pub mod acronyms;
pub mod aramaic;

/// One headword's entry, with the provenance every answer carries.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Entry {
    /// The headword as the file writes it, which need not be the spelling asked
    /// about: the two are joined by key and neither is rewritten.
    pub headword: String,
    /// The words under it: a gloss for the Aramaic dictionary, an expansion for
    /// rashei tevot.
    pub meaning: String,
    /// Where these words came from: the entry's own source, else the file's.
    pub source: String,
    /// The edition of the file they were read out of.
    pub version: String,
}

/// Why a dictionary file was not read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Refused {
    #[error("{file} could not be read: {why}")]
    Unreadable {
        /// The file's name under the corpus root.
        file: &'static str,
        /// What the operating system said.
        why: String,
    },
    #[error("{file} is not the shape this reads: {why}")]
    Shape {
        /// The file's name under the corpus root.
        file: &'static str,
        /// What the parser said.
        why: String,
    },
    #[error("{file} states no version, so an answer could not say which edition it came from")]
    NoVersion {
        /// The file's name under the corpus root.
        file: &'static str,
    },
    #[error("{file} entry {at} has no headword")]
    Nameless {
        /// The file's name under the corpus root.
        file: &'static str,
        /// The entry's place in `entries`, counted from one.
        at: usize,
    },
    #[error("{file} has a headword and no meaning under it: {headword}")]
    Meaningless {
        /// The file's name under the corpus root.
        file: &'static str,
        /// The headword the empty entry was filed under.
        headword: String,
    },
    #[error("{file} does not say where the words under {headword} came from")]
    NoSource {
        /// The file's name under the corpus root.
        file: &'static str,
        /// The headword whose entry has no source.
        headword: String,
    },
}

#[derive(serde::Deserialize)]
struct OnDisk {
    #[serde(default)]
    version: Option<String>,
    #[serde(default)]
    source: Option<String>,
    entries: Vec<RawEntry>,
}

#[derive(serde::Deserialize)]
struct RawEntry {
    headword: String,
    meaning: String,
    #[serde(default)]
    source: Option<String>,
}

/// A field that is there and says something.
fn stated(field: Option<String>) -> Option<String> {
    field
        .map(|said| said.trim().to_string())
        .filter(|said| !said.is_empty())
}

/// One dictionary file that was read, keyed the way the register is.
#[derive(Debug, Clone)]
pub struct Dictionary {
    version: String,
    by_key: BTreeMap<String, Vec<Entry>>,
    /// How many entries the file holds in all — not how many headwords.
    entries: usize,
}

impl Dictionary {
    /// Read the file's text.
    ///
    /// # Errors
    ///
    /// [`Refused`], for the whole file, when any entry could not be answered
    /// from honestly: one bad entry is not skipped, because a reader told
    /// *nothing is written of this word* cannot see that something was and was
    /// dropped.
    pub fn read(file: &'static str, json: &str) -> Result<Self, Refused> {
        let on_disk: OnDisk = serde_json::from_str(json).map_err(|e| Refused::Shape {
            file,
            why: e.to_string(),
        })?;
        let version = stated(on_disk.version).ok_or(Refused::NoVersion { file })?;
        let file_source = stated(on_disk.source);
        let mut by_key: BTreeMap<String, Vec<Entry>> = BTreeMap::new();
        let mut entries = 0usize;
        for (at, entry) in on_disk.entries.into_iter().enumerate() {
            let headword = entry.headword.trim().to_string();
            let key = girsa_hebrew::normalize(&headword);
            if key.is_empty() {
                return Err(Refused::Nameless { file, at: at + 1 });
            }
            let meaning = entry.meaning.trim().to_string();
            if meaning.is_empty() {
                return Err(Refused::Meaningless { file, headword });
            }
            let Some(source) = stated(entry.source).or_else(|| file_source.clone()) else {
                return Err(Refused::NoSource { file, headword });
            };
            by_key.entry(key).or_default().push(Entry {
                headword,
                meaning,
                source,
                version: version.clone(),
            });
            entries += 1;
        }
        Ok(Self {
            version,
            by_key,
            entries,
        })
    }

    /// Open the file under a corpus root. `Ok(None)` is a shelf with no such
    /// file, which is the ordinary case and not a failure.
    ///
    /// # Errors
    ///
    /// [`Refused`] when there is a file and it could not be read as one.
    pub fn open(root: &Path, file: &'static str) -> Result<Option<Self>, Refused> {
        match std::fs::read_to_string(root.join(file)) {
            Ok(json) => Self::read(file, &json).map(Some),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(Refused::Unreadable {
                file,
                why: e.to_string(),
            }),
        }
    }

    /// What the file says under this word, by any spelling the normalizer folds
    /// to one key. Empty when the file says nothing, which is not an error — the
    /// caller has [`answer`] for that distinction.
    #[must_use]
    pub fn of(&self, word: &str) -> &[Entry] {
        match self.by_key.get(&girsa_hebrew::normalize(word)) {
            Some(entries) => entries.as_slice(),
            None => &[],
        }
    }

    /// The edition of the file.
    #[must_use]
    pub fn version(&self) -> &str {
        &self.version
    }

    /// How many entries the file holds, counting every sense.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries
    }

    /// How many distinct headwords the file holds.
    #[must_use]
    pub fn headwords(&self) -> usize {
        self.by_key.len()
    }

    /// Whether the file names no headword at all.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries == 0
    }
}

/// What a shelf says when asked for one word's entry.
///
/// Four states, because there are four different things a reader could be
/// told, and only the last of them is about the word.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Answer {
    /// The shelf has no such dictionary file: nothing is told here of any word.
    NoFile,
    /// There is a file and it was refused, so it was not answered from.
    Unread {
        /// Why the file was refused.
        why: String,
    },
    /// The file was read and has nothing under this word. `entries` and
    /// `headwords` are what it does speak of, so the silence can be weighed.
    Silent {
        /// The edition of the file that was read.
        version: String,
        /// How many entries the file holds in all.
        entries: usize,
        /// How many distinct headwords it holds.
        headwords: usize,
    },
    /// What the file says under this word, every sense in file order.
    Told {
        /// The edition of the file they were read out of.
        version: String,
        /// The entries under the headword.
        entries: Vec<Entry>,
    },
}

/// What the file's metadata says about the bytes last parsed for a path.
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
    value: Result<Dictionary, Refused>,
}

/// Process-wide cache of dictionary files by their path (#22).
///
/// The same shape [`crate::biography`] uses: a window asking about many words in
/// a row should not parse the file every time, and the cache is invalidated by
/// the file's metadata (modification time, length and, on Unix, inode), so
/// replacing or rewriting the file is seen on the next call.
fn cache() -> &'static Mutex<BTreeMap<PathBuf, Cached>> {
    static CACHE: OnceLock<Mutex<BTreeMap<PathBuf, Cached>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(BTreeMap::new()))
}

/// Read the file, reusing the last parse when its metadata is unchanged.
fn read_cached(root: &Path, file: &'static str) -> Result<Option<Dictionary>, Refused> {
    let path = root.join(file);
    let Some(stamp) = Stamp::of(&path) else {
        // Missing or unreadable metadata: fall through to the ordinary open so
        // the error is the same one `Dictionary::open` would give.
        return Dictionary::open(root, file);
    };
    if let Ok(guard) = cache().lock() {
        if let Some(hit) = guard.get(&path) {
            if hit.stamp == stamp {
                return hit.value.clone().map(Some);
            }
        }
    }
    let value = Dictionary::open(root, file);
    let value = match value {
        Ok(Some(dictionary)) => Ok(dictionary),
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

/// Ask the shelf at `root` about one word in one dictionary file.
///
/// The parsed file is cached per path and revalidated against the file's
/// metadata on every call, so a replaced edition is read afresh while repeated
/// questions about one unchanged file do not re-parse it.
#[must_use]
pub fn answer(root: &Path, file: &'static str, word: &str) -> Answer {
    match read_cached(root, file) {
        Ok(None) => Answer::NoFile,
        Err(refused) => Answer::Unread {
            why: refused.to_string(),
        },
        Ok(Some(dictionary)) => {
            let found = dictionary.of(word);
            if found.is_empty() {
                Answer::Silent {
                    version: dictionary.version().to_string(),
                    entries: dictionary.len(),
                    headwords: dictionary.headwords(),
                }
            } else {
                Answer::Told {
                    version: dictionary.version().to_string(),
                    entries: found.to_vec(),
                }
            }
        }
    }
}
