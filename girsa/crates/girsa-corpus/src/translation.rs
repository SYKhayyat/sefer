//! The translation lane: a companion class, chosen a language at a time (#50).
//!
//! AlHaTorah treats translations the way it treats commentaries — a translation
//! and each targum are selectable beside the text, and *side by side*
//! (`תרגומים צד בצד`) plus a language choice are **reader settings**, not
//! properties of a sefer. This module is the data half: a registry of
//! translations, each in one language, whose **units** are anchored to the base
//! units they translate.
//!
//! # What is data and what is the desk
//!
//! The multi-lingual unit structure is here: a translation names a language the
//! file lists, and its units are anchored to base units the way a commentary is
//! anchored to the sefer it is on. **Whether a language is shown, hidden or
//! side by side is not data about a book** — it is the reader's, and it lives
//! in their own layer (`girsa-app`'s translation settings), never in this file.
//!
//! # The file
//!
//! `translations.json` at the corpus root:
//!
//! ```json
//! {
//!   "version": "fake-translations-1",
//!   "source": "a fake translation register, for tests",
//!   "languages": [ { "code": "en", "name": "English" } ],
//!   "translations": [
//!     {
//!       "id": "fake-translation-1",
//!       "language": "en",
//!       "he_title": "תרגום בדוי",
//!       "translator": "a fake translator",
//!       "units": [
//!         { "at": "girsa:fake-sefer/1:1#1", "text": "FAKE-TRANSLATION-TEXT" }
//!       ]
//!     }
//!   ]
//! }
//! ```
//!
//! A translation must be in a language the file itself names — a language code
//! nobody listed has no name to draw and no toggle to sit under, so it is
//! refused rather than invented — and every unit must name a segment id and
//! carry words. Every row says where it came from; a file with no `version` is
//! refused whole, like the two registries beside it.
//!
//! # What re-resolves
//!
//! [`Translations::at`] takes a [`Standing`], not an id. A unit written down
//! before the base was cut into pieces still speaks about those words, and an
//! insertion beside them does not inherit it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Serialize;

use crate::lane::{stated, Provenance, Unit};
use crate::segment::SegmentId;
use crate::standing::Standing;

/// The file's name under the corpus root.
pub const FILE: &str = "translations.json";

/// A language, as a translation lane is chosen and hidden by.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Language {
    /// The code languages are selected by — lowercased, e.g. `en`.
    pub code: String,
    /// What the language is called on the page.
    pub name: String,
}

/// One translation: a language, who made it, and its units anchored to the
/// base text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Translation {
    pub id: String,
    /// The language code, as the file's `languages` list spells it.
    pub language: String,
    pub he_title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en_title: Option<String>,
    /// Who translated it, where the corpus says.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub translator: Option<String>,
    pub provenance: Provenance,
    /// Its units, anchored to the base units they translate, in file order.
    pub units: Vec<Unit>,
}

/// A translation as a companion class on one sefer — the chooser's row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Class {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en_name: Option<String>,
    pub language: String,
    pub language_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub translator: Option<String>,
    /// How many units of this translation speak in the sefer asked about.
    pub units: usize,
}

/// One translation's words at one place, with its provenance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Said {
    pub translation: String,
    pub title: String,
    pub language: String,
    pub language_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub translator: Option<String>,
    /// The live place the reader is standing on.
    pub at: SegmentId,
    /// The anchor as the registry wrote it. Different from `at` where the base
    /// has been re-segmented since.
    pub anchor: SegmentId,
    pub text: String,
    pub provenance: Provenance,
}

/// What one language's translations say at one place.
///
/// `NoSuchLanguage` and `Silent` are different answers and both are kept: *the
/// file names no such language* and *no translation in that language speaks
/// here* are not the same sentence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Answer {
    NoSuchLanguage {
        language: String,
    },
    Silent {
        language: String,
        language_name: String,
    },
    Told {
        language: String,
        language_name: String,
        /// Every translation in this language that speaks here, in file order.
        /// More than one translator of the same language means more than one
        /// row, and all of them are shown rather than one being picked.
        said: Vec<Said>,
    },
}

/// Why a translation registry was not read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Refused {
    #[error("{FILE} could not be read: {0}")]
    Unreadable(String),
    #[error("{FILE} is not the shape this reads: {0}")]
    Shape(String),
    #[error("{FILE} states no version, so an answer could not say which edition it came from")]
    NoVersion,
    #[error("{FILE} language {at} has no code")]
    LanguageCodeMissing { at: usize },
    #[error("{FILE} language {at} has no name")]
    LanguageNameMissing { at: usize },
    #[error("{FILE} names two languages with the code {code}")]
    DuplicateLanguage { code: String },
    #[error("{FILE} translation {at} has no id")]
    IdMissing { at: usize },
    #[error("{FILE} names two translations with the id {id}")]
    DuplicateId { id: String },
    #[error("{FILE} translation {id} has no title")]
    TitleMissing { id: String },
    #[error("{FILE} translation {id} names no language")]
    LanguageMissing { id: String },
    #[error("{FILE} translation {id} is in a language the file does not name: {language}")]
    UnknownLanguage { id: String, language: String },
    #[error("{FILE} translation {id} does not say where it came from")]
    NoSource { id: String },
    #[error("{FILE} translation {id} has a unit with no anchor")]
    AnchorMissing { id: String },
    #[error("{FILE} translation {id} has a unit whose anchor is not a segment id: {anchor}")]
    BadAnchor { id: String, anchor: String },
    #[error("{FILE} translation {id} has a unit with no words at {anchor}")]
    NoWords { id: String, anchor: String },
    #[error("{FILE} translation {id} says two things about one place: {anchor}")]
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
    languages: Vec<LanguageEntry>,
    translations: Vec<Entry>,
}

#[derive(serde::Deserialize)]
struct LanguageEntry {
    #[serde(default)]
    code: Option<String>,
    #[serde(default)]
    name: Option<String>,
}

#[derive(serde::Deserialize)]
struct Entry {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    language: Option<String>,
    #[serde(default)]
    he_title: Option<String>,
    #[serde(default)]
    en_title: Option<String>,
    #[serde(default)]
    translator: Option<String>,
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

/// One code for one language: trimmed and lowercased, or nothing.
///
/// Public because the reader's own language settings name languages by the
/// same code, and two spellings of one code would put *English* in two
/// buckets — one it can be added under and one it can be hidden under.
#[must_use]
pub fn code_of(raw: &str) -> Option<String> {
    let code = raw.trim().to_lowercase();
    if code.is_empty() {
        None
    } else {
        Some(code)
    }
}

/// A translation registry that was read.
#[derive(Debug, Clone, Default)]
pub struct Translations {
    version: String,
    languages: Vec<Language>,
    named: BTreeMap<String, String>,
    translations: Vec<Translation>,
    by_id: BTreeMap<String, usize>,
    /// Anchor (by work and ordinal) → the units there, as (translation index,
    /// unit index).
    anchored: BTreeMap<SegmentId, Vec<(usize, usize)>>,
}

impl Translations {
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
        let mut languages: Vec<Language> = Vec::new();
        let mut named: BTreeMap<String, String> = BTreeMap::new();
        for (at, entry) in on_disk.languages.into_iter().enumerate() {
            let Some(code) = entry.code.as_deref().and_then(code_of) else {
                return Err(Refused::LanguageCodeMissing { at: at + 1 });
            };
            let Some(name) = stated(entry.name) else {
                return Err(Refused::LanguageNameMissing { at: at + 1 });
            };
            if named.contains_key(&code) {
                return Err(Refused::DuplicateLanguage { code });
            }
            named.insert(code.clone(), name.clone());
            languages.push(Language { code, name });
        }
        let mut translations: Vec<Translation> = Vec::new();
        let mut by_id: BTreeMap<String, usize> = BTreeMap::new();
        for (at, entry) in on_disk.translations.into_iter().enumerate() {
            let Some(id) = stated(entry.id) else {
                return Err(Refused::IdMissing { at: at + 1 });
            };
            if by_id.contains_key(&id) {
                return Err(Refused::DuplicateId { id });
            }
            let Some(he_title) = stated(entry.he_title) else {
                return Err(Refused::TitleMissing { id });
            };
            let Some(language) = entry.language.as_deref().and_then(code_of) else {
                return Err(Refused::LanguageMissing { id });
            };
            if !named.contains_key(&language) {
                return Err(Refused::UnknownLanguage { id, language });
            }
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
            let index = translations.len();
            by_id.insert(id.clone(), index);
            translations.push(Translation {
                id,
                language,
                he_title,
                en_title: stated(entry.en_title),
                translator: stated(entry.translator),
                provenance: Provenance {
                    source,
                    edition: version.clone(),
                    license,
                },
                units,
            });
        }
        let mut at_index: BTreeMap<SegmentId, Vec<(usize, usize)>> = BTreeMap::new();
        for (ti, translation) in translations.iter().enumerate() {
            for (ui, unit) in translation.units.iter().enumerate() {
                at_index.entry(unit.at.clone()).or_default().push((ti, ui));
            }
        }
        Ok(Self {
            version,
            languages,
            named,
            translations,
            by_id,
            anchored: at_index,
        })
    }

    /// Open the registry under a corpus root. `Ok(None)` is a shelf with no
    /// translations registry, which is the ordinary case today and not a
    /// failure.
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

    /// Every language the file names, in file order.
    #[must_use]
    pub fn languages(&self) -> &[Language] {
        &self.languages
    }

    /// What a language code is called, where the file names the code.
    #[must_use]
    pub fn language_name(&self, language: &str) -> Option<&str> {
        code_of(language).and_then(|code| self.named.get(&code).map(String::as_str))
    }

    /// Every translation, in file order.
    #[must_use]
    pub fn translations(&self) -> &[Translation] {
        &self.translations
    }

    /// How many translations the file holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.translations.len()
    }

    /// Whether the file holds no translations.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.translations.is_empty()
    }

    /// One translation by its id.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&Translation> {
        self.by_id
            .get(id)
            .and_then(|index| self.translations.get(*index))
    }

    /// Every translation in one language, in file order.
    #[must_use]
    pub fn in_language(&self, language: &str) -> Vec<&Translation> {
        let Some(code) = code_of(language) else {
            return Vec::new();
        };
        self.translations
            .iter()
            .filter(|translation| translation.language == code)
            .collect()
    }

    /// The translations that have units in one sefer — the companion classes
    /// the chooser draws for a base text, in file order.
    #[must_use]
    pub fn classes_on(&self, work: &str) -> Vec<Class> {
        self.translations
            .iter()
            .filter_map(|translation| {
                let units = translation
                    .units
                    .iter()
                    .filter(|unit| unit.at.work() == work)
                    .count();
                let language_name = self.named.get(&translation.language).cloned()?;
                (units > 0).then(|| Class {
                    id: translation.id.clone(),
                    name: translation.he_title.clone(),
                    en_name: translation.en_title.clone(),
                    language: translation.language.clone(),
                    language_name,
                    translator: translation.translator.clone(),
                    units,
                })
            })
            .collect()
    }

    /// What the translations in one language say at one place.
    ///
    /// Takes a [`Standing`] and never a bare id, for the reason
    /// [`crate::witness::Witnesses::at`] does: the anchor a unit was written
    /// under may since have been cut into pieces or redirected.
    #[must_use]
    pub fn at(&self, standing: &Standing, language: &str) -> Answer {
        let Some(code) = code_of(language) else {
            return Answer::NoSuchLanguage {
                language: language.to_string(),
            };
        };
        let Some(language_name) = self.named.get(&code).cloned() else {
            return Answer::NoSuchLanguage {
                language: code.clone(),
            };
        };
        let mut said: Vec<Said> = Vec::new();
        for name in standing.names() {
            let Some(here) = self.anchored.get(name) else {
                continue;
            };
            for &(translation_of, unit_index) in here {
                let Some(translation) = self.translations.get(translation_of) else {
                    continue;
                };
                if translation.language != code {
                    continue;
                }
                let Some(unit) = translation.units.get(unit_index) else {
                    continue;
                };
                if said
                    .iter()
                    .any(|row| row.translation == translation.id && row.anchor == unit.at)
                {
                    continue;
                }
                said.push(Said {
                    translation: translation.id.clone(),
                    title: translation.he_title.clone(),
                    language: code.clone(),
                    language_name: language_name.clone(),
                    translator: translation.translator.clone(),
                    at: standing.at().clone(),
                    anchor: unit.at.clone(),
                    text: unit.text.clone(),
                    provenance: translation.provenance.clone(),
                });
            }
        }
        if said.is_empty() {
            return Answer::Silent {
                language: code,
                language_name,
            };
        }
        Answer::Told {
            language: code,
            language_name,
            said,
        }
    }
}
