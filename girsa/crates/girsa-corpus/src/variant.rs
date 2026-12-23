//! The textual-variant lane: candidate readings with their witnesses (#50).
//!
//! AlHaTorah separates `שינויי נוסח` (textual variants) from `מקורות וביאורים`
//! (sources and explanations) as two kinds of apparatus note. This module is
//! the data half of that first kind: a per-unit list of **candidate readings**,
//! each with the witnesses that read it that way, kept apart from content notes
//! and from the correction layer.
//!
//! # A candidate, never an edit
//!
//! A variant is not a [`crate::span::Anchored`] correction. The correction
//! layer (`girsa-fix`'s layer, one crate over) is a reader's own patch to the
//! text they are reading; a variant is a claim about what *another* witness
//! reads, with the witnesses named. Nothing here writes to the base text and
//! nothing here is a `girsa-fix`-shaped patch: the two have the same shape —
//! a span and the words it held — because a variant has to be placed on the
//! text without landing on the wrong letters, not because they are the same
//! thing.
//!
//! This is the place the correction layer's *"a correction somebody else made"*
//! ends up: as a variant with provenance, which a reader can read beside the
//! text, and which is never silently applied.
//!
//! # The anchor is the span and the words
//!
//! Every variant carries the base segment, the characters of it the reading is
//! about, and **the words those characters held** — [`Anchored`]'s rule, and
//! the rule every stored range in this tree follows. A span alone is a position
//! in a text that does not hold still. When the words are no longer there
//! exactly once, the variant is reported **stale**, not placed: a variant on
//! the wrong letters is worse than one that does not land.
//!
//! # The file
//!
//! `variants.json` at the corpus root:
//!
//! ```json
//! {
//!   "version": "fake-variants-1",
//!   "source": "a fake variant sheet, for tests",
//!   "rows": [
//!     {
//!       "id": "fake-variant-1",
//!       "at": "girsa:fake-sefer/1:1#1",
//!       "from_char": 0,
//!       "to_char": 4,
//!       "was": "אאאא",
//!       "reads": "FAKE-READING-A",
//!       "witnesses": ["fake-witness-a"],
//!       "source": "the fake variant sheet's first row"
//!     }
//!   ]
//! }
//! ```
//!
//! A variant must name its segment, its span, the words, what it reads (an
//! empty `reads` is an omission, and is carried as written rather than
//! refused), at least one witness, and where it came from. A variant that names
//! no witness is a reading nobody reads, and is refused. Whether the witnesses
//! it names are ones the witness registry holds is [`Variants::unheld`]'s
//! question, asked where both files are in hand.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Serialize;

use crate::lane::{stated, Provenance};
use crate::segment::SegmentId;
use crate::span::{Anchored, Located};
use crate::standing::Standing;
use crate::witness::Witnesses;

/// The file's name under the corpus root.
pub const FILE: &str = "variants.json";

/// One candidate reading for a span of the base text, and who reads it so.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Variant {
    /// What it is named by — the sheet's own name for the row, stable across a
    /// re-import of the sheet.
    pub id: String,
    /// The base segment this reading is about.
    pub at: SegmentId,
    /// Where in the segment, in **characters** of the text as it stood — the
    /// same unit every offset in this project counts in.
    pub from_char: usize,
    /// Exclusive.
    pub to_char: usize,
    /// The base words those characters held. Never empty: a variant that
    /// replaced no words has no words to hold onto when the text moves.
    pub was: String,
    /// What these witnesses read instead. Empty is an omission and is carried
    /// as written.
    pub reads: String,
    /// The witness ids (`witnesses.json`) that read it this way. Never empty.
    pub witnesses: Vec<String>,
    pub provenance: Provenance,
}

impl Variant {
    /// The anchor, in the one shape every stored span is written down as.
    #[must_use]
    pub fn anchored(&self) -> Anchored {
        Anchored::new(
            self.at.clone(),
            self.from_char..self.to_char,
            self.was.clone(),
        )
    }
}

/// A variant as it lands on the text in front of the reader.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Landed {
    pub variant: Variant,
    /// Where it lands now — the same as the variant's own span where the
    /// offsets still hold its words.
    pub from_char: usize,
    pub to_char: usize,
    /// Whether the words had to be found again, reported rather than hidden.
    pub moved: bool,
}

/// The textual-variant lane at one place.
///
/// Both halves are answers: a variant whose words are not in this text once and
/// once only is said as **stale** rather than placed somewhere adjacent.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct At {
    /// The readings that land on this place's words, in registry order.
    pub landed: Vec<Landed>,
    /// Variants anchored here whose words are not in the text as it stands.
    pub stale: Vec<Variant>,
}

/// Why a variant registry was not read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Refused {
    #[error("{FILE} could not be read: {0}")]
    Unreadable(String),
    #[error("{FILE} is not the shape this reads: {0}")]
    Shape(String),
    #[error("{FILE} states no version, so an answer could not say which edition it came from")]
    NoVersion,
    #[error("{FILE} row {at} has no id")]
    IdMissing { at: usize },
    #[error("{FILE} names two variants with the id {id}")]
    DuplicateId { id: String },
    #[error("{FILE} variant {id} has no anchor")]
    AnchorMissing { id: String },
    #[error("{FILE} variant {id} names an anchor that is not a segment id: {anchor}")]
    BadAnchor { id: String, anchor: String },
    #[error("{FILE} variant {id} has no words it replaces, so it cannot be held to a place")]
    WordsMissing { id: String },
    #[error("{FILE} variant {id} has a span that ends before it starts")]
    BadSpan { id: String },
    #[error("{FILE} variant {id} has words that do not fill the span it gives")]
    WordsDoNotFillSpan { id: String },
    #[error("{FILE} variant {id} does not say what it reads")]
    NoReads { id: String },
    #[error("{FILE} variant {id} names no witness, so it is a reading nobody reads")]
    NoWitness { id: String },
    #[error("{FILE} variant {id} does not say where it came from")]
    NoSource { id: String },
}

#[derive(serde::Deserialize)]
struct OnDisk {
    #[serde(default)]
    version: Option<String>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    license: Option<String>,
    rows: Vec<Entry>,
}

#[derive(serde::Deserialize)]
struct Entry {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    at: Option<String>,
    #[serde(default)]
    from_char: usize,
    #[serde(default)]
    to_char: usize,
    #[serde(default)]
    was: Option<String>,
    #[serde(default)]
    reads: Option<String>,
    #[serde(default)]
    witnesses: Vec<String>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    license: Option<String>,
}

/// A variant that names a witness the witness registry does not hold.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Unheld {
    pub variant: String,
    pub witness: String,
}

/// A variant registry that was read.
#[derive(Debug, Clone, Default)]
pub struct Variants {
    version: String,
    variants: Vec<Variant>,
    by_id: BTreeMap<String, usize>,
    /// Work slug → the rows in it, so a question about one work does not walk
    /// a whole registry.
    by_work: BTreeMap<String, Vec<usize>>,
}

impl Variants {
    /// Read the registry's text.
    ///
    /// # Errors
    ///
    /// [`Refused`] for the whole file when any row could not be answered from
    /// honestly.
    pub fn read(json: &str) -> Result<Self, Refused> {
        let on_disk: OnDisk =
            serde_json::from_str(json).map_err(|e| Refused::Shape(e.to_string()))?;
        let version = stated(on_disk.version).ok_or(Refused::NoVersion)?;
        let file_source = stated(on_disk.source);
        let file_license = stated(on_disk.license);
        let mut variants: Vec<Variant> = Vec::new();
        let mut by_id: BTreeMap<String, usize> = BTreeMap::new();
        for (row, entry) in on_disk.rows.into_iter().enumerate() {
            let Some(id) = stated(entry.id) else {
                return Err(Refused::IdMissing { at: row + 1 });
            };
            if by_id.contains_key(&id) {
                return Err(Refused::DuplicateId { id });
            }
            let Some(anchor_raw) = stated(entry.at) else {
                return Err(Refused::AnchorMissing { id });
            };
            let at: SegmentId = anchor_raw.parse().map_err(|_| Refused::BadAnchor {
                id: id.clone(),
                anchor: anchor_raw.clone(),
            })?;
            let was = entry.was.unwrap_or_default();
            if was.is_empty() {
                return Err(Refused::WordsMissing { id });
            }
            if entry.to_char < entry.from_char {
                return Err(Refused::BadSpan { id });
            }
            if entry.to_char - entry.from_char != was.chars().count() {
                return Err(Refused::WordsDoNotFillSpan { id });
            }
            let Some(reads) = entry.reads else {
                return Err(Refused::NoReads { id });
            };
            let mut witnesses: Vec<String> = Vec::new();
            let mut named: BTreeSet<String> = BTreeSet::new();
            for witness in &entry.witnesses {
                let trimmed = witness.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if named.insert(trimmed.to_string()) {
                    witnesses.push(trimmed.to_string());
                }
            }
            if witnesses.is_empty() {
                return Err(Refused::NoWitness { id });
            }
            let Some(source) = stated(entry.source).or_else(|| file_source.clone()) else {
                return Err(Refused::NoSource { id });
            };
            let license = stated(entry.license).or_else(|| file_license.clone());
            let index = variants.len();
            by_id.insert(id.clone(), index);
            variants.push(Variant {
                id,
                at,
                from_char: entry.from_char,
                to_char: entry.to_char,
                was,
                reads,
                witnesses,
                provenance: Provenance {
                    source,
                    edition: version.clone(),
                    license,
                },
            });
        }
        let mut by_work: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (index, variant) in variants.iter().enumerate() {
            by_work
                .entry(variant.at.work().to_string())
                .or_default()
                .push(index);
        }
        Ok(Self {
            version,
            variants,
            by_id,
            by_work,
        })
    }

    /// Open the registry under a corpus root. `Ok(None)` is a shelf with no
    /// variant registry, which is the ordinary case today and not a failure.
    ///
    /// # Errors
    ///
    /// [`Refused`] when a file is present and cannot be read as a registry.
    pub fn open(root: &Path) -> Result<Option<Self>, Refused> {
        match std::fs::read_to_string(root.join(FILE)) {
            Ok(json) => Self::read(&json).map(Some),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(Refused::Unreadable(e.to_string())),
        }
    }

    /// The registry's own edition string.
    #[must_use]
    pub fn version(&self) -> &str {
        &self.version
    }

    /// Every variant, in file order.
    #[must_use]
    pub fn variants(&self) -> &[Variant] {
        &self.variants
    }

    /// How many variants the file holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.variants.len()
    }

    /// Whether the file holds no variants.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.variants.is_empty()
    }

    /// One variant by its id.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&Variant> {
        self.by_id
            .get(id)
            .and_then(|index| self.variants.get(*index))
    }

    /// The textual-variant lane at one place.
    ///
    /// `standing` is the place the reader is on and `text` is its words as the
    /// pane draws them. A variant anchored at any name this place has carried
    /// ([`Standing::named_by`]) is placed through [`Anchored::place`]: by its
    /// offsets while they still hold its words, by the words alone if they have
    /// moved, and reported stale where they are gone or there twice.
    #[must_use]
    pub fn at(&self, standing: &Standing, text: &str) -> At {
        let mut out = At::default();
        let Some(rows) = self.by_work.get(standing.at().work()) else {
            return out;
        };
        for index in rows {
            let Some(variant) = self.variants.get(*index) else {
                continue;
            };
            if !standing.named_by(&variant.at) {
                continue;
            }
            match variant.anchored().place(standing, text) {
                Some(Located { span, moved }) => out.landed.push(Landed {
                    variant: variant.clone(),
                    from_char: span.start,
                    to_char: span.end,
                    moved,
                }),
                None => out.stale.push(variant.clone()),
            }
        }
        out
    }

    /// Every witness named by a variant that the witness registry does not
    /// hold.
    ///
    /// Empty is the ordinary case. A name with no witness behind it is said
    /// rather than dropped: the claim cannot be checked against a witness until
    /// the registry holds one.
    #[must_use]
    pub fn unheld(&self, witnesses: &Witnesses) -> Vec<Unheld> {
        let mut out = Vec::new();
        for variant in &self.variants {
            for witness in &variant.witnesses {
                if witnesses.get(witness).is_none() {
                    out.push(Unheld {
                        variant: variant.id.clone(),
                        witness: witness.clone(),
                    });
                }
            }
        }
        out
    }
}
