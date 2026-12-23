//! Manuscripts and printings: a corpora class of their own (#50).
//!
//! AlHaTorah puts manuscripts and printings (`כתבי יד ודפוסים`) in the same
//! chooser as the commentaries, and *"show me what this daf looks like in
//! witness X"* is then a lawful query rather than a feature. This module is the
//! data half of that: a registry of witnesses, each a **class** — not a sefer
//! on a shelf — whose **units** are anchored to the base units they read.
//!
//! # A class, not a sefer
//!
//! `fake-witness-a` is a shelfmark and a kind, and on every sefer it has units
//! for it is the same class; it is chosen the way a commentator is chosen
//! ([`Class`]), and what comes back is its words over the units of the base
//! ([`Witnesses::at`]). Nothing here puts a witness on the bookcase: a
//! manuscript is not a work with a slug, a section address and a shelf, and
//! making it one would put it in the search facets and the citation resolver as
//! though it were a printed sefer.
//!
//! # The file
//!
//! `witnesses.json` at the corpus root, next to `lexicon.tsv`:
//!
//! ```json
//! {
//!   "version": "fake-witnesses-1",
//!   "source": "a fake witness register, for tests",
//!   "witnesses": [
//!     {
//!       "id": "fake-witness-a",
//!       "he_title": "עדות בדויה א",
//!       "en_title": "Fake Witness A",
//!       "kind": "manuscript",
//!       "shelfmark": "fake shelf 1",
//!       "units": [
//!         { "at": "girsa:fake-sefer/1:1#1", "text": "FAKE-WITNESS-TEXT" }
//!       ]
//!     }
//!   ]
//! }
//! ```
//!
//! Every witness must say what kind it is and where it came from (its own
//! `source`/`license`, else the file's), and every unit must name a segment id
//! and carry words. A file without a `version` is refused whole: an answer that
//! cannot say which edition it came from is the silence this crate refuses
//! everywhere else.
//!
//! # What re-resolves
//!
//! Every query here takes a [`Standing`], never a bare id. A unit anchored to a
//! segment that has since been cut into pieces still speaks about those words —
//! the parent's name is in the pieces' standing — and an *insertion* beside it
//! is not covered, because [`Standing`] is the one derivation that can tell the
//! two apart ([`crate::standing`]). The row returned names both the live place
//! and the anchor as the registry wrote it, so a reader can see the difference.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Serialize;

use crate::lane::{stated, Provenance, Unit};
use crate::segment::SegmentId;
use crate::standing::Standing;

/// The file's name under the corpus root.
pub const FILE: &str = "witnesses.json";

/// What kind of physical text a witness is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A manuscript — written by hand.
    Manuscript,
    /// A printing — an edition, one of the witnesses a textual variant cites.
    Printing,
}

crate::spelled!(Kind {
    Manuscript => "manuscript",
    Printing => "printing",
});

/// One manuscript or printing, as the registry holds it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Witness {
    /// What it is selected by — stable, and not its title: two witnesses can
    /// share a title and a title can be corrected.
    pub id: String,
    pub he_title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en_title: Option<String>,
    pub kind: Kind,
    /// Where the copy is cited from, where the source says.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shelfmark: Option<String>,
    /// When it was written or printed, as the source says.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    pub provenance: Provenance,
    /// Its units, anchored to the base units they read, in file order.
    pub units: Vec<Unit>,
}

/// Why a witness registry was not read.
///
/// Refused whole for any one bad row: a reader told *this witness is silent
/// here* cannot see that its units were dropped on the way in.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Refused {
    #[error("{FILE} could not be read: {0}")]
    Unreadable(String),
    #[error("{FILE} is not the shape this reads: {0}")]
    Shape(String),
    #[error("{FILE} states no version, so an answer could not say which edition it came from")]
    NoVersion,
    #[error("{FILE} witness {at} has no id")]
    IdMissing { at: usize },
    #[error("{FILE} names two witnesses with the id {id}")]
    DuplicateId { id: String },
    #[error("{FILE} witness {id} has no title")]
    TitleMissing { id: String },
    #[error("{FILE} witness {id} has no kind")]
    KindMissing { id: String },
    #[error("{FILE} witness {id} is of a kind this does not know: {kind}")]
    UnknownKind { id: String, kind: String },
    #[error("{FILE} witness {id} does not say where it came from")]
    NoSource { id: String },
    #[error("{FILE} witness {id} has a unit with no anchor")]
    AnchorMissing { id: String },
    #[error("{FILE} witness {id} has a unit whose anchor is not a segment id: {anchor}")]
    BadAnchor { id: String, anchor: String },
    #[error("{FILE} witness {id} has a unit with no words at {anchor}")]
    NoWords { id: String, anchor: String },
    #[error("{FILE} witness {id} says two things about one place: {anchor}")]
    TwoAtOnePlace { id: String, anchor: String },
}

#[derive(serde::Deserialize)]
struct OnDisk {
    #[serde(default)]
    version: Option<String>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    license: Option<String>,
    witnesses: Vec<Entry>,
}

#[derive(serde::Deserialize)]
struct Entry {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    he_title: Option<String>,
    #[serde(default)]
    en_title: Option<String>,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    shelfmark: Option<String>,
    #[serde(default)]
    date: Option<String>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    license: Option<String>,
    #[serde(default)]
    units: Vec<UnitEntry>,
}

#[derive(serde::Deserialize)]
struct UnitEntry {
    #[serde(default)]
    at: Option<String>,
    #[serde(default)]
    text: Option<String>,
}

/// A witness as the chooser draws it: a class over the units of one base
/// sefer, not a sefer of its own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Class {
    /// The witness id — what the reader selects, and what
    /// [`Witnesses::at`] is asked for.
    pub class: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en_name: Option<String>,
    pub kind: Kind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shelfmark: Option<String>,
    /// How many units of this class read the sefer asked about.
    pub units: usize,
}

/// What one witness reads at one place.
///
/// `NoSuchWitness` and `Silent` are different answers and both are kept:
/// *there is no witness by that name* and *that witness has no unit here* are
/// not the same sentence, and saying the first when the second is true is the
/// quiet lie the rest of this codebase removes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Answer {
    NoSuchWitness,
    Silent {
        witness: String,
        name: String,
    },
    Told {
        witness: String,
        name: String,
        kind: Kind,
        /// The witness's units at this place, in registry order. More than one
        /// only where a cut parent and a piece both carry units, and both are
        /// shown rather than one being picked.
        seen: Vec<Seen>,
    },
}

/// One witness's words at one place, with its provenance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Seen {
    pub witness: String,
    pub name: String,
    pub kind: Kind,
    /// The live place the reader is standing on — where these words are now.
    pub at: SegmentId,
    /// The anchor as the registry wrote it. Different from `at` where the
    /// base has been re-segmented since.
    pub anchor: SegmentId,
    pub text: String,
    pub provenance: Provenance,
}

/// A witness registry that was read.
#[derive(Debug, Clone, Default)]
pub struct Witnesses {
    version: String,
    witnesses: Vec<Witness>,
    by_id: BTreeMap<String, usize>,
    /// Anchor (by work and ordinal, [`SegmentId`]'s own order) → the units
    /// there, as (witness index, unit index).
    anchored: BTreeMap<SegmentId, Vec<(usize, usize)>>,
}

impl Witnesses {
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
        let mut witnesses: Vec<Witness> = Vec::new();
        let mut by_id: BTreeMap<String, usize> = BTreeMap::new();
        for (at, entry) in on_disk.witnesses.into_iter().enumerate() {
            let at = at + 1;
            let Some(id) = stated(entry.id) else {
                return Err(Refused::IdMissing { at });
            };
            if by_id.contains_key(&id) {
                return Err(Refused::DuplicateId { id });
            }
            let Some(he_title) = stated(entry.he_title) else {
                return Err(Refused::TitleMissing { id });
            };
            let Some(kind_word) = stated(entry.kind) else {
                return Err(Refused::KindMissing { id });
            };
            let Some(kind) = Kind::named(&kind_word) else {
                return Err(Refused::UnknownKind {
                    id,
                    kind: kind_word,
                });
            };
            let Some(source) = stated(entry.source).or_else(|| file_source.clone()) else {
                return Err(Refused::NoSource { id });
            };
            let license = stated(entry.license).or_else(|| file_license.clone());
            let mut units: Vec<Unit> = Vec::new();
            let mut places: BTreeSet<SegmentId> = BTreeSet::new();
            for unit in entry.units {
                let Some(anchor_raw) = stated(unit.at) else {
                    return Err(Refused::AnchorMissing { id });
                };
                let anchor: SegmentId = anchor_raw.parse().map_err(|_| Refused::BadAnchor {
                    id: id.clone(),
                    anchor: anchor_raw.clone(),
                })?;
                let Some(text) = stated(unit.text) else {
                    return Err(Refused::NoWords {
                        id,
                        anchor: anchor.to_string(),
                    });
                };
                if !places.insert(anchor.clone()) {
                    return Err(Refused::TwoAtOnePlace {
                        id,
                        anchor: anchor.to_string(),
                    });
                }
                units.push(Unit { at: anchor, text });
            }
            let index = witnesses.len();
            by_id.insert(id.clone(), index);
            witnesses.push(Witness {
                id,
                he_title,
                en_title: stated(entry.en_title),
                kind,
                shelfmark: stated(entry.shelfmark),
                date: stated(entry.date),
                provenance: Provenance {
                    source,
                    edition: version.clone(),
                    license,
                },
                units,
            });
        }
        let mut at_index: BTreeMap<SegmentId, Vec<(usize, usize)>> = BTreeMap::new();
        for (wi, witness) in witnesses.iter().enumerate() {
            for (ui, unit) in witness.units.iter().enumerate() {
                at_index.entry(unit.at.clone()).or_default().push((wi, ui));
            }
        }
        Ok(Self {
            version,
            witnesses,
            by_id,
            anchored: at_index,
        })
    }

    /// Open the registry under a corpus root. `Ok(None)` is a shelf with no
    /// witness registry, which is the ordinary case today and not a failure.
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

    /// Every witness, in file order.
    #[must_use]
    pub fn witnesses(&self) -> &[Witness] {
        &self.witnesses
    }

    /// How many witnesses the file holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.witnesses.len()
    }

    /// Whether the file holds no witnesses.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.witnesses.is_empty()
    }

    /// One witness by the id a reader selects it by.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&Witness> {
        self.by_id
            .get(id)
            .and_then(|index| self.witnesses.get(*index))
    }

    /// The witness classes that have units in one sefer — the chooser's list
    /// for a base text, in registry order.
    #[must_use]
    pub fn classes_on(&self, work: &str) -> Vec<Class> {
        self.witnesses
            .iter()
            .filter_map(|witness| {
                let units = witness.units.iter().filter(|u| u.at.work() == work).count();
                (units > 0).then(|| Class {
                    class: witness.id.clone(),
                    name: witness.he_title.clone(),
                    en_name: witness.en_title.clone(),
                    kind: witness.kind,
                    shelfmark: witness.shelfmark.clone(),
                    units,
                })
            })
            .collect()
    }

    /// What one witness reads at one place.
    ///
    /// Takes a [`Standing`] and never a bare id: the anchor a unit was written
    /// down under may since have been cut into pieces or redirected, and
    /// [`Standing::named_by`] is the one question that knows the difference
    /// between a cut and an insertion beside it.
    #[must_use]
    pub fn at(&self, witness: &str, standing: &Standing) -> Answer {
        let Some(&wi) = self.by_id.get(witness) else {
            return Answer::NoSuchWitness;
        };
        let Some(held) = self.witnesses.get(wi) else {
            return Answer::NoSuchWitness;
        };
        let mut seen: Vec<Seen> = Vec::new();
        for name in standing.names() {
            let Some(here) = self.anchored.get(name) else {
                continue;
            };
            for &(unit_of, unit_index) in here {
                if unit_of != wi {
                    continue;
                }
                let Some(unit) = held.units.get(unit_index) else {
                    continue;
                };
                if seen
                    .iter()
                    .any(|row| row.anchor == unit.at && row.text == unit.text)
                {
                    continue;
                }
                seen.push(Seen {
                    witness: held.id.clone(),
                    name: held.he_title.clone(),
                    kind: held.kind,
                    at: standing.at().clone(),
                    anchor: unit.at.clone(),
                    text: unit.text.clone(),
                    provenance: held.provenance.clone(),
                });
            }
        }
        if seen.is_empty() {
            return Answer::Silent {
                witness: held.id.clone(),
                name: held.he_title.clone(),
            };
        }
        Answer::Told {
            witness: held.id.clone(),
            name: held.he_title.clone(),
            kind: held.kind,
            seen,
        }
    }
}
