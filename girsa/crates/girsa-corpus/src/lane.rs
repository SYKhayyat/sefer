//! What the three lanes of #50 share: provenance, and the unit they all are.
//!
//! Issue #50 separates the three kinds of text a daf has beside its own words:
//!
//! - a **textual variant** — a candidate reading for a span of the base text,
//!   with the witnesses that read it that way ([`crate::variant`]);
//! - a **witness** — a manuscript or printing, a corpora class a reader can
//!   select over the units of a base sefer ([`crate::witness`]);
//! - a **translation** — a companion class, chosen and hidden a language at a
//!   time ([`crate::translation`]).
//!
//! Three modules and not one tagged row, because the failure the issue is
//! about is **conflation**: a note taken for a variant, a variant for an
//! emendation, a translation for a commentary. Each keeps its own types so a
//! caller that draws the variants lane cannot be handed a note.
//!
//! What is here is only what is genuinely one thing in all three:
//!
//! - [`Provenance`] — where a row came from, which edition of that source, and
//!   the terms the text is under (spec.md §13). Every row of every lane
//!   carries it; a row that does not say where it came from is refused with
//!   the file, not answered without it.
//! - [`Unit`] — the lane's words for one base unit, anchored to that unit by
//!   permanent segment id (`spec.md` §3). A witness and a translation are both
//!   lists of these. A variant is not: it names a *span* and carries the words
//!   that span held, which is [`crate::span::Anchored`] and lives in
//!   [`crate::variant`].
//!
//! None of the three is stored under the base text and none is applied to it.
//! They are read alongside it — a lane, in the issue's word — so the text a
//! reader sees is never silently somebody's candidate reading.

use crate::segment::SegmentId;

/// Where a row came from, which edition of it, and under what terms.
///
/// The same facts spec.md §13 asks every text to carry: *source and licence in
/// its metadata, because it costs nothing now and is the only thing preserving
/// the option to distribute publicly later*. `edition` is the registry file's
/// own `version` (`sources` run to many editions), so a row and the file it was
/// read out of can never name two editions.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Provenance {
    /// The registry, witness sheet or edition that states this.
    pub source: String,
    /// The edition of that source — the file's own `version`.
    pub edition: String,
    /// The terms the text is under, where its source states them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
}

/// One lane's words for one base unit: the unit it speaks about, and what the
/// lane says there.
///
/// `at` is a permanent segment id (`spec.md` §3) — the same anchor a
/// commentary, a note and a correction are written down as. It is never a line
/// number, and a query against it goes through
/// [`crate::standing::Standing`], never an exact-id comparison, so a unit
/// written before the base was re-segmented still speaks about the same words.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Unit {
    /// The base unit this is the lane's text of.
    pub at: SegmentId,
    /// The lane's words for that unit.
    pub text: String,
}

/// A field that is there and says something.
///
/// The same read [`crate::mitzvot`] makes: a blank is not a value, and an
/// absent one is not a blank. Private to this crate.
pub(crate) fn stated(field: Option<String>) -> Option<String> {
    field
        .map(|said| said.trim().to_string())
        .filter(|said| !said.is_empty())
}
