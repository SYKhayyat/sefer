//! The three lanes a daf has beside its own words, kept apart (#50).
//!
//! AlHaTorah separates `שינויי נוסח` (textual variants) from `מקורות וביאורים`
//! (sources and explanations); puts manuscripts and printings (`כתבי יד ודפוסים`)
//! in the commentary chooser; and treats translations as a lane a language at a
//! time, with side-by-side (`תרגומים צד בצד`) and hiding as **reader settings**.
//! This module is the engine half of that, and the data half is
//! `girsa_corpus::{variant, witness, translation}`.
//!
//! **"Lane" here is not the semantic lane** of spec.md §9.9 (`girsa-lane`).
//! That is a separate result column over a search; these are three kinds of
//! text a daf has beside its own, selectable and separable from one another.
//!
//! # The separation is in the types
//!
//! The failure #50 is arranged against is silent conflation — a note taken for
//! a variant, a candidate reading applied to the text. So [`Lanes`] has two
//! fields, not one list: `variants` is the variant lane (a registry on the
//! shelf, with witnesses and provenance, never applied to the base text) and
//! `notes` is the content-note lane (your own writing, from
//! [`girsa_note::Notes::touching`]). A caller that draws the variants lane
//! cannot be handed a note, and nothing here writes to the base text or to the
//! correction layer.
//!
//! # A witness and a translation are classes over units
//!
//! Neither is a sefer on the bookcase. A witness is chosen the way a
//! commentator class is chosen ([`witnesses_on`]) and what it reads at a place
//! is a lawful query through the [`Standing`] the base text already has
//! ([`in_witness`]). A translation is a companion class ([`translations_on`]),
//! and which language is shown, hidden or side by side is [`Languages`] —
//! reader settings under the personal layer, beside `mefarshim.json`, not a
//! property of a book.
//!
//! # Every answer says what it could not see
//!
//! A registry that is not on the shelf is [`Loaded::NoFile`]; one that will not
//! read is [`Loaded::Unread`] with its reason; and the variant lane says
//! whether there was a witness registry to check its witness names against
//! ([`WitnessesSeen`]). None of those is shown as an empty lane.

use std::path::{Path, PathBuf};

use girsa_corpus::segment::SegmentId;
use girsa_corpus::standing::Standing;
use girsa_corpus::translation::{self, Translations};
use girsa_corpus::variant::{self, Unheld, Variant, Variants};
use girsa_corpus::witness::{self, Witnesses};
use serde::{Deserialize, Serialize};

use crate::shelf::{Open, Shelf};
use crate::trouble::{refuse, Code};

/// A registry read off a shelf, in the three states an answer has to tell
/// apart: no file, a file that will not read, and what it says — with the
/// edition it says it in.
///
/// The same three shapes [`girsa_corpus::mitzvot`] answers with, put in one
/// place because three lanes would otherwise spell them three times.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Loaded<T> {
    /// The shelf has no such registry file. Not a failure: it is the ordinary
    /// case until a lane has data.
    NoFile,
    /// The file is there and would not read as a registry. Said, never
    /// silently shown as an empty lane.
    Unread { why: String },
    /// The file read; `held` is the answer and `version` the edition.
    Read { version: String, held: T },
}

/// Read a registry or say why it could not be read.
fn loaded<R, T, E: std::fmt::Display>(
    opened: Result<Option<R>, E>,
    tell: impl FnOnce(&R) -> (String, T),
) -> Loaded<T> {
    match opened {
        Ok(None) => Loaded::NoFile,
        Err(refused) => Loaded::Unread {
            why: refused.to_string(),
        },
        Ok(Some(file)) => {
            let (version, held) = tell(&file);
            Loaded::Read { version, held }
        }
    }
}

// ------------------------------------------------------- variants and notes

/// One content note on a place, as a row the notes lane draws.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NoteRow {
    /// The note's slug — `note/…` — which is what opens it.
    pub note: String,
    pub title: String,
    /// The anchors of the note that name this place under any of its names.
    pub on: Vec<SegmentId>,
}

/// What the variant lane could see of the witness registry.
///
/// A variant names its witnesses; the witness registry is what those names are
/// checked against. Where there is none, the variant lane still draws — and
/// says that witness names were not checked, rather than reporting all of them
/// as unheld.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum WitnessesSeen {
    NoFile,
    Unread { why: String },
    Checked { version: String },
}

/// The textual-variant lane at one place (#50).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum VariantLane {
    NoFile,
    Unread {
        why: String,
    },
    Read {
        version: String,
        /// Variants anchored here that land on the words as they stand.
        landed: Vec<variant::Landed>,
        /// Variants anchored here whose words are not in this text once and
        /// once only. Reported, never placed.
        stale: Vec<Variant>,
        /// Witness names no witness registry holds.
        unheld: Vec<Unheld>,
        /// Whether there was a witness registry to check those names against.
        checked_against: WitnessesSeen,
    },
}

/// The two text lanes at one place of a daf, named separately.
///
/// **Never one list.** `variants` is a claim about these words from witnesses
/// outside the shelf; `notes` is what the reader wrote. The issue this answers
/// exists because those are two species.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Lanes {
    pub variants: VariantLane,
    pub notes: Vec<NoteRow>,
}

/// What the witness registry is, if the shelf has one, and what was seen of it.
fn witnesses_at(root: &Path) -> (WitnessesSeen, Option<Witnesses>) {
    match Witnesses::open(root) {
        Ok(None) => (WitnessesSeen::NoFile, None),
        Err(refused) => (
            WitnessesSeen::Unread {
                why: refused.to_string(),
            },
            None,
        ),
        Ok(Some(file)) => (
            WitnessesSeen::Checked {
                version: file.version().to_string(),
            },
            Some(file),
        ),
    }
}

/// The textual-variant lane at one place: `standing` is the place the reader
/// is on and `text` is its words as the pane draws them.
#[must_use]
pub fn variants_at(root: &Path, standing: &Standing, text: &str) -> VariantLane {
    let (checked_against, witnesses) = witnesses_at(root);
    let file = match Variants::open(root) {
        Ok(None) => return VariantLane::NoFile,
        Err(refused) => {
            return VariantLane::Unread {
                why: refused.to_string(),
            }
        }
        Ok(Some(file)) => file,
    };
    let version = file.version().to_string();
    let at = file.at(standing, text);
    let unheld = witnesses
        .as_ref()
        .map_or_else(Vec::new, |held| file.unheld(held));
    VariantLane::Read {
        version,
        landed: at.landed,
        stale: at.stale,
        unheld,
        checked_against,
    }
}

/// The content-note lane at one place: the reader's own notes that anchor
/// here, asked of a [`Standing`] so a note written before a re-segmentation
/// still names the same words.
#[must_use]
pub fn note_rows(notes: &girsa_note::Notes, standing: &Standing) -> Vec<NoteRow> {
    notes
        .touching(standing)
        .into_iter()
        .map(|note| NoteRow {
            note: note.slug.clone(),
            title: note.title.clone(),
            on: note
                .on
                .iter()
                .filter(|on| standing.named_by(on))
                .cloned()
                .collect(),
        })
        .collect()
}

/// The two text lanes at one place, from the shelf root, your notes and the
/// place itself.
///
/// The half of [`at`] that does not need a [`Shelf`] or an [`Open`], so a
/// caller with a place and a registry root — and a test — asks the same
/// question.
#[must_use]
pub fn at_with(root: &Path, notes: &girsa_note::Notes, standing: &Standing, text: &str) -> Lanes {
    Lanes {
        variants: variants_at(root, standing, text),
        notes: note_rows(notes, standing),
    }
}

/// The two text lanes at one place of an open sefer — the one call a reading
/// pane makes to draw either lane.
#[must_use]
pub fn at(shelf: &Shelf, open: &Open, id: &SegmentId) -> Lanes {
    let standing = open.standing(id);
    let text = open
        .position_of(id)
        .and_then(|nth| open.segments.get(nth))
        .map_or("", |segment| segment.text.as_str());
    at_with(shelf.root(), shelf.notes(), &standing, text)
}

// ------------------------------------------------------------- witnesses

/// The witness classes that have units on one sefer — the chooser's list, the
/// way a shelf's kept commentators are its classes.
#[must_use]
pub fn witnesses_on(root: &Path, slug: &str) -> Loaded<Vec<witness::Class>> {
    loaded(Witnesses::open(root), |file| {
        (file.version().to_string(), file.classes_on(slug))
    })
}

/// "Show me what this daf looks like in witness X."
///
/// A class and the place the reader is standing on — a lawful query through
/// the [`Standing`] the base text already has, never an id comparison, so a
/// unit written before the base was re-segmented still speaks about the same
/// words.
#[must_use]
pub fn in_witness(root: &Path, class: &str, standing: &Standing) -> Loaded<witness::Answer> {
    loaded(Witnesses::open(root), |file| {
        (file.version().to_string(), file.at(class, standing))
    })
}

// ------------------------------------------------ translations and settings

/// The translation classes that have units on one sefer — the companion
/// classes beside the commentaries, in registry order.
#[must_use]
pub fn translations_on(root: &Path, slug: &str) -> Loaded<Vec<translation::Class>> {
    loaded(Translations::open(root), |file| {
        (file.version().to_string(), file.classes_on(slug))
    })
}

/// Where a reader's language settings live under a personal layer.
///
/// Beside `mefarshim.json`, which is the same idea for the commentary classes,
/// and for the same reason: the corpus is replaced by an import and the
/// reader's choices are not.
#[must_use]
pub fn languages_path_in(personal: &Path) -> PathBuf {
    personal.join("languages.json")
}

/// Which translation languages the reader has added beside the text, and which
/// they have hidden (#50).
///
/// Reader settings, not properties of a book: the registry says which
/// languages exist and what they are called, and this says what the reader
/// wants to see. `chosen` is an order — the reader's own, the one they can
/// predict — and `hidden` is an overlay that hides a language even where it is
/// chosen, so unhiding brings it back without re-adding it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Languages {
    /// Draw the chosen languages side by side with the base text
    /// (`תרגומים צד בצד`).
    #[serde(default)]
    pub side_by_side: bool,
    /// Language codes added beside the text, in the reader's order.
    #[serde(default)]
    pub chosen: Vec<String>,
    /// Language codes hidden wherever they would show.
    #[serde(default)]
    pub hidden: Vec<String>,
}

impl Languages {
    /// Read yours. A damaged file is moved aside and reported, never written
    /// over, like the arrangement and the kept mefarshim.
    #[must_use]
    pub fn load(personal: &Path) -> (Self, Option<String>) {
        let path = languages_path_in(personal);
        let body = match std::fs::read(&path) {
            Ok(body) => body,
            // No file yet is a first run, and saying so would be noise.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return (Self::default(), None);
            }
            // A file that exists and will not be read is the same class as
            // one that will not parse: reporting nothing would let the next
            // save overwrite it with the defaults.
            Err(e) => {
                let where_it_went = girsa_personal::beside::keep_aside(&path);
                return (
                    Self::default(),
                    Some(refuse(
                        Code::Unreadable,
                        format!(
                            "the translation languages you chose would not read ({e}) — {where_it_went}, and none is chosen"
                        ),
                    )),
                );
            }
        };
        match serde_json::from_slice::<Self>(&body) {
            Ok(languages) => (languages, None),
            Err(e) => {
                let where_it_went = girsa_personal::beside::keep_aside(&path);
                (
                    Self::default(),
                    Some(refuse(
                        Code::Unreadable,
                        format!(
                            "the translation languages you chose would not read ({e}) — {where_it_went}, and none is chosen"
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
        girsa_personal::beside::write(&languages_path_in(personal), body)
    }

    /// Whether a language is hidden.
    #[must_use]
    pub fn is_hidden(&self, code: &str) -> bool {
        translation::code_of(code).is_some_and(|code| self.hidden.contains(&code))
    }

    /// Whether a language is drawn beside the text: side by side is on, the
    /// language was added, and it is not hidden.
    #[must_use]
    pub fn shows(&self, code: &str) -> bool {
        if !self.side_by_side {
            return false;
        }
        let Some(code) = translation::code_of(code) else {
            return false;
        };
        if self.hidden.contains(&code) {
            return false;
        }
        self.chosen.contains(&code)
    }

    /// The languages drawn beside the text, in the reader's order.
    #[must_use]
    pub fn shown(&self) -> Vec<String> {
        if !self.side_by_side {
            return Vec::new();
        }
        self.chosen
            .iter()
            .filter(|code| !self.hidden.iter().any(|held| *held == **code))
            .cloned()
            .collect()
    }
}

/// One language the reader chose, and what became of it at a place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum LanguageRow {
    /// The reader has hidden this language.
    Hidden { language: String },
    /// Side by side is off, so nothing is drawn beside the text.
    BesideOff { language: String },
    /// The language the reader chose is one this registry does not name — the
    /// registry is replaceable, and a replacement can drop a language.
    Unknown { language: String },
    /// No translation in this language has a unit at this place.
    Silent {
        language: String,
        language_name: String,
    },
    /// The language's translations at this place.
    Told {
        language: String,
        language_name: String,
        said: Vec<translation::Said>,
    },
}

/// What the reader's chosen languages say beside one place, in the order they
/// were chosen.
///
/// A hidden language is said as hidden and nothing is drawn; with side by side
/// off every language is said as such; a language that has no unit here is
/// said to be silent rather than dropped. Each row is still a translation unit
/// bound to its anchor with provenance.
#[must_use]
pub fn beside(root: &Path, languages: &Languages, standing: &Standing) -> Loaded<Vec<LanguageRow>> {
    loaded(Translations::open(root), |file| {
        let rows: Vec<LanguageRow> = languages
            .chosen
            .iter()
            .map(|code| {
                if languages.hidden.iter().any(|held| held == code) {
                    return LanguageRow::Hidden {
                        language: code.clone(),
                    };
                }
                if !languages.side_by_side {
                    return LanguageRow::BesideOff {
                        language: code.clone(),
                    };
                }
                match file.at(standing, code.as_str()) {
                    translation::Answer::Told {
                        language,
                        language_name,
                        said,
                    } => LanguageRow::Told {
                        language,
                        language_name,
                        said,
                    },
                    translation::Answer::Silent {
                        language,
                        language_name,
                    } => LanguageRow::Silent {
                        language,
                        language_name,
                    },
                    translation::Answer::NoSuchLanguage { language } => {
                        LanguageRow::Unknown { language }
                    }
                }
            })
            .collect();
        (file.version().to_string(), rows)
    })
}

/// A language code the registry names, normalized, or a refusal saying which
/// of the three reasons it is not.
fn known_language(root: &Path, code: &str) -> Result<String, String> {
    let file = match Translations::open(root) {
        Ok(None) => {
            return Err(refuse(
                Code::NoSuch,
                "the shelf has no translations register to choose a language from",
            ))
        }
        Err(refused) => {
            return Err(refuse(
                Code::Unreadable,
                format!("translations.json would not read: {refused}"),
            ))
        }
        Ok(Some(file)) => file,
    };
    match translation::code_of(code) {
        Some(known) if file.language_name(&known).is_some() => Ok(known),
        _ => Err(refuse(
            Code::NoSuch,
            format!("the translations register names no language {code}"),
        )),
    }
}

/// Set the side-by-side rendering on or off, written to your layer before
/// memory moves.
///
/// # Errors
///
/// `read-only` where your layer would not take the write, with the setting as
/// it was.
pub fn set_side_by_side(
    personal: &Path,
    languages: &mut Languages,
    on: bool,
) -> Result<(), String> {
    // Apply this one setting to the file as it is now, under the lock: a
    // second window's language change is not lost to this window's stale copy.
    let (next, ()) = girsa_personal::whole::update::<Languages, ()>(
        &languages_path_in(personal),
        |next| {
            next.side_by_side = on;
        },
    )
    .map_err(|e| refuse(Code::ReadOnly, e))?;
    *languages = next;
    Ok(())
}

/// Add a language beside the text, in the reader's order.
///
/// Adding a language the reader had hidden brings it back: they just asked to
/// see it. Adding one already chosen changes nothing.
///
/// # Errors
///
/// `no-such` where the shelf's translations register does not name the
/// language, `read-only` where your layer would not take the write — with
/// nothing changed.
pub fn add_language(
    root: &Path,
    personal: &Path,
    languages: &mut Languages,
    code: &str,
) -> Result<(), String> {
    let code = known_language(root, code)?;
    let (next, ()) = girsa_personal::whole::update::<Languages, ()>(
        &languages_path_in(personal),
        |next| {
            next.hidden.retain(|held| held.as_str() != code.as_str());
            if !next.chosen.contains(&code) {
                next.chosen.push(code.clone());
            }
        },
    )
    .map_err(|e| refuse(Code::ReadOnly, e))?;
    *languages = next;
    Ok(())
}

/// Take a language off the list beside the text. Answers whether it was there.
///
/// Its hidden entry goes with it: a hiding for a language that is no longer
/// chosen is a row nobody can see to unhide.
///
/// # Errors
///
/// `read-only` where your layer would not take the write, with nothing removed.
pub fn remove_language(
    personal: &Path,
    languages: &mut Languages,
    code: &str,
) -> Result<bool, String> {
    let Some(code) = translation::code_of(code) else {
        return Ok(false);
    };
    let (next, had) = girsa_personal::whole::update::<Languages, bool>(
        &languages_path_in(personal),
        |next| {
            let had = next.chosen.contains(&code);
            if had {
                next.chosen.retain(|held| held.as_str() != code.as_str());
                next.hidden.retain(|held| held.as_str() != code.as_str());
            }
            had
        },
    )
    .map_err(|e| refuse(Code::ReadOnly, e))?;
    *languages = next;
    Ok(had)
}

/// Hide a language wherever it would show, keeping it on the chosen list so
/// unhiding brings it back in its old place.
///
/// # Errors
///
/// `no-such` where the shelf's translations register does not name the
/// language, `read-only` where your layer would not take the write — with
/// nothing changed.
pub fn hide_language(
    root: &Path,
    personal: &Path,
    languages: &mut Languages,
    code: &str,
) -> Result<(), String> {
    let code = known_language(root, code)?;
    let (next, ()) = girsa_personal::whole::update::<Languages, ()>(
        &languages_path_in(personal),
        |next| {
            if !next.hidden.contains(&code) {
                next.hidden.push(code.clone());
            }
        },
    )
    .map_err(|e| refuse(Code::ReadOnly, e))?;
    *languages = next;
    Ok(())
}

/// Stop hiding a language. Answers whether it had been hidden.
///
/// # Errors
///
/// `read-only` where your layer would not take the write, with nothing
/// changed.
pub fn unhide_language(
    personal: &Path,
    languages: &mut Languages,
    code: &str,
) -> Result<bool, String> {
    let Some(code) = translation::code_of(code) else {
        return Ok(false);
    };
    let (next, had) = girsa_personal::whole::update::<Languages, bool>(
        &languages_path_in(personal),
        |next| {
            let had = next.hidden.contains(&code);
            if had {
                next.hidden.retain(|held| held.as_str() != code.as_str());
            }
            had
        },
    )
    .map_err(|e| refuse(Code::ReadOnly, e))?;
    *languages = next;
    Ok(had)
}

/// One language the registry names, and what the reader's settings say about
/// it — the row a language toggle draws.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LanguageChoice {
    pub code: String,
    pub name: String,
    pub chosen: bool,
    pub hidden: bool,
}

/// Every language the translation registry names, in registry order, marked
/// with whether the reader has added it beside the text and whether they have
/// hidden it.
///
/// The registry says which languages exist and what they are called; [`Languages`]
/// says what the reader chose. This is the two together, for a chooser that
/// has to list a language before it can be ticked.
#[must_use]
pub fn language_choices(root: &Path, languages: &Languages) -> Loaded<Vec<LanguageChoice>> {
    loaded(Translations::open(root), |file| {
        let rows = file
            .languages()
            .iter()
            .map(|language| LanguageChoice {
                code: language.code.clone(),
                name: language.name.clone(),
                chosen: languages.chosen.contains(&language.code),
                hidden: languages.hidden.contains(&language.code),
            })
            .collect();
        (file.version().to_string(), rows)
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn two_windows_changing_different_language_settings_keep_both() {
        // Both windows read the (empty) languages file before either saved;
        // the second window's whole-file save dropped the first window's
        // change. Each change is applied to the file as it is now.
        let personal = std::env::temp_dir().join(format!(
            "girsa-lanes-{}-{}",
            std::process::id(),
            "two-windows"
        ));
        let _ = std::fs::remove_dir_all(&personal);
        let (_, ()) = girsa_personal::whole::update::<Languages, ()>(
            &languages_path_in(&personal),
            |next| {
                next.side_by_side = true;
            },
        )
        .unwrap();
        let (_, ()) = girsa_personal::whole::update::<Languages, ()>(
            &languages_path_in(&personal),
            |next| {
                next.chosen.push("en".to_string());
            },
        )
        .unwrap();

        let (disk, trouble) = Languages::load(&personal);
        assert!(trouble.is_none());
        assert!(disk.side_by_side);
        assert_eq!(disk.chosen, vec!["en".to_string()]);
    }
}
