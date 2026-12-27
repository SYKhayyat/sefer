//! The sources a line names in its own words, as places the graph holds (#45).
//!
//! A commentary says where it is quoting from: a title and numbers, usually in
//! brackets, in the middle of the line. Until this file those words were ink.
//! The link graph knew the same thing as a row in a panel, and nothing joined
//! the two, so a reader who wanted the place the words name had to find its
//! row among the forty beside it.
//!
//! # Why this is not linkify run over the corpus
//!
//! [`crate::linkify`] is three narrow rules over a string, and
//! [`crate::view::Line::of`] keeps it off every sefer the corpus ships, on
//! purpose: the graph is the stronger statement, and a second set of links
//! read off the words would lie beside it with nothing to tell them apart.
//! That rule stands. Nothing here makes a link. The words are read by those
//! same three rules, and a citation is kept **only when a link of this line
//! already lands in the place it names**. What comes back is that link, put on
//! the words that say it. A citation the graph does not hold is left as ink.
//!
//! # Where it leads, and why that is not always where the words say
//!
//! The words spell an address. The graph holds a place, under the name it had
//! when the row was written, and [`crate::links`] already knows where that
//! place is now: upstream may have put a se'if above it, folded it into its
//! neighbour or deleted it. The two are matched as they stood when the row was
//! written, and the answer is where the place is today. So a quoted se'if
//! that was pushed one down is followed, and the answer says it moved, because
//! the address in the words is now somebody else's. A quoted se'if that was
//! deleted is still listed, says so, and opens nothing.
//!
//! Read by address instead, the first of those opens words nobody quoted, and
//! nothing on the page says so.
//!
//! # More than one place
//!
//! A line that cites a whole siman, or a daf, can have links into several
//! places inside it. All of them are listed under the one citation, in the
//! order the panel lists them, and none is chosen (BUILDER.md rule 6).
//!
//! # The other direction
//!
//! [`cited_by`] is the same relation read backwards: given a place, the works
//! whose units carry a link to it that claims a citation. The words of a line
//! tell where a citation sits; this half needs no words and reads the incoming
//! half of the graph, so the reader who asks *who quotes this* gets the
//! structured answer beside the phrase search.

use girsa_corpus::segment::SegmentId;
use girsa_corpus::standing::Standing;
use girsa_link::{Anchor, EdgeType};
use girsa_ref::{Lexicon, Ref};

use crate::display::Shown;
use crate::links::Link;
use crate::shelf::Shelf;

/// One citation in a line's words that the graph stands behind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quoted {
    /// Where the citation sits, in **characters of the drawn line**
    /// ([`crate::display::Shown`]) — the coordinate a highlight counts in.
    pub from: usize,
    pub to: usize,
    /// The citation's words as a reader reads them: a line break inside one
    /// is a space, as it is in a quote.
    pub words: String,
    /// What the words say, as a ref: the sefer and the address they spell.
    pub says: String,
    /// The places links of this line hold inside that address. Never empty.
    pub places: Vec<Place>,
}

/// A place the graph holds for a citation, as it stands today.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    /// The link, by the name the repair layer knows it by.
    pub edge: String,
    /// What the link claims, after the reader's layer.
    pub kind: EdgeType,
    /// Where the quoted words are now. For a place that is gone, the name it
    /// had, which nothing can be opened at.
    pub at: SegmentId,
    /// How the place is cited today. The sefer alone for one that is gone.
    pub said: String,
    /// The corpus deleted the place.
    pub gone: bool,
    /// The place is no longer at the address the words spell.
    pub moved: bool,
}

impl Place {
    /// The segment to open, where there is one.
    #[must_use]
    pub fn opens(&self) -> Option<&SegmentId> {
        (!self.gone).then_some(&self.at)
    }

    /// The canonical ref to open for this place, under the address it has
    /// **today** — a quoted se'if that was pushed down opens where it moved.
    #[must_use]
    pub fn reference(&self) -> Option<String> {
        self.opens().map(|at| at.to_ref().to_string())
    }
}

/// The quoted sources as the pane's own citation runs (W19's `Run::cite`).
///
/// One run per citation, over the words the reader sees, pointing at the place
/// the graph holds today. A citation with no place to open — the graph does
/// not hold it, or the place was deleted — is left out rather than made a link
/// to an address that is now somebody else's.
#[must_use]
pub fn cited_runs(quoted: &[Quoted]) -> Vec<crate::Linked> {
    quoted
        .iter()
        .filter_map(|cited| {
            let reference = cited.places.iter().find_map(Place::reference)?;
            Some(crate::Linked {
                from: cited.from,
                to: cited.to,
                text: cited.words.clone(),
                reference,
            })
        })
        .collect()
}

/// One work that cites a place, and the links that say so.
#[derive(Debug, Clone)]
pub struct Citing {
    /// The work slug of the citing place.
    pub work: String,
    pub he_title: String,
    pub en_title: String,
    /// The citing links from this work, in the panel's own order.
    pub links: Vec<Link>,
}

/// Who cites a place, from the graph's incoming half (#45).
#[derive(Debug, Clone)]
pub struct Citations {
    /// One row per citing work, ordered by title and then slug.
    pub works: Vec<Citing>,
    /// The incoming half could not be read, as [`crate::links::Touching`] says
    /// it: a work that cites this place may be missing.
    pub incoming_unknown: bool,
    pub incoming_damaged: bool,
}

/// The works that carry a citation of this place.
///
/// The reverse of [`in_the_words`]: there the words name a place and the
/// graph holds a link to it; here the place is given and the graph answers
/// who has a unit pointing at it. A commentary's **anchor** — the
/// `comments-on` relation, what the unit is *on* — is not a citation and is
/// left out, as is a claimed `parallel-to`; every other kind says one text
/// uses this one as a source, including `references`, the untyped catch-all,
/// which is kept and shown as the weak claim it is.
///
/// `at` is a [`Standing`], so a place that upstream pushed down, folded or
/// deleted is asked about under every name its words have carried, and the
/// far end of each row is named where it stands today by [`crate::links`].
#[must_use]
pub fn cited_by(shelf: &Shelf, at: &Standing) -> Citations {
    let found = crate::links::touching(shelf, shelf.repairs(), at);
    citations_in(&found.links, found.incoming_unknown, found.incoming_damaged)
}

/// The same reverse index over links already in hand (#45).
///
/// For a surface that has just read the rows of a line — the links panel asks
/// this question as it opens, and reading the incoming half twice for one open
/// would be the second answer to the same fact.
#[must_use]
pub fn citations_in(links: &[Link], incoming_unknown: bool, incoming_damaged: bool) -> Citations {
    let mut works: Vec<Citing> = Vec::new();
    for link in links {
        // Incoming half only: this place is the `to` end of the row. A link
        // the reader rejected is not a statement any more, and the anchor and
        // the parallel relation are not citations.
        if link.outgoing || link.repaired.rejected || !cites(link.repaired.edge.edge_type) {
            continue;
        }
        if let Some(row) = works.iter().position(|one| one.work == link.work) {
            works[row].links.push(link.clone());
        } else {
            works.push(Citing {
                work: link.work.clone(),
                he_title: link.he_title.clone(),
                en_title: link.en_title.clone(),
                links: vec![link.clone()],
            });
        }
    }
    works.sort_by(|a, b| {
        a.he_title
            .cmp(&b.he_title)
            .then_with(|| a.work.cmp(&b.work))
    });
    Citations {
        works,
        incoming_unknown,
        incoming_damaged,
    }
}

/// Whether a link of this kind is a citation of the place it names.
fn cites(kind: EdgeType) -> bool {
    !matches!(kind, EdgeType::CommentsOn | EdgeType::ParallelTo)
}

/// The citations in `shown` that a link of this line stands behind.
///
/// `shown` is the line as the pane drew it ([`crate::display::Shown`]) — the
/// text a reader sees and the one offsets are counted in everywhere else. The
/// words are read across a `<br>` as a space between two words
/// ([`Shown::spaced`]), so a citation a line break splits is still a citation;
/// the offsets handed back are mapped to `shown`'s own count, where a break is
/// no character. `links` are the links on the same line, as
/// [`crate::touching`] gives them.
#[must_use]
pub fn in_the_words(
    shelf: &Shelf,
    lexicon: &Lexicon,
    shown: &Shown,
    links: &[Link],
) -> Vec<Quoted> {
    if links.is_empty() {
        return Vec::new();
    }
    let (spaced, at) = shown.spaced();
    let mut out = Vec::new();
    for cited in crate::citing::offered(lexicon, &unbracketed(&spaced)) {
        // A title two seforim share is settled only when exactly one of its
        // readings has a link of this line behind it. Two readings with links
        // are still an ambiguity and stay ink (BUILDER.md rule 6).
        let mut chosen: Option<(Ref, Vec<Place>)> = None;
        let mut ambiguous = false;
        for says in cited.references {
            let Ok(reference) = says.parse::<Ref>() else {
                continue;
            };
            let places = places_for(shelf, links, &reference);
            if places.is_empty() {
                continue;
            }
            let duplicate = chosen
                .as_ref()
                .is_some_and(|(chosen_ref, _)| chosen_ref == &reference);
            if duplicate {
                continue;
            }
            if chosen.is_some() {
                ambiguous = true;
                break;
            }
            chosen = Some((reference, places));
        }
        if ambiguous {
            continue;
        }
        let Some((reference, places)) = chosen else {
            continue;
        };
        // The comma after a mekor is the sentence's. The resolver reads past
        // it, so it comes back inside the range.
        let mut words: String = spaced
            .chars()
            .skip(cited.from)
            .take(cited.to.saturating_sub(cited.from))
            .collect();
        while words.ends_with(',') {
            words.pop();
        }
        let end = cited.from + words.chars().count();
        if end <= cited.from {
            continue;
        }
        // `offered` counted characters of the spaced reading, where a `<br>`
        // is one space; map both ends back to the pane's own offsets.
        let (Some(&from), Some(&last)) = (at.get(cited.from), at.get(end - 1)) else {
            continue;
        };
        out.push(Quoted {
            from,
            to: last + 1,
            words,
            says: reference.to_string(),
            places,
        });
    }
    out
}

/// The places on this line that a link holds inside the address `reference`
/// spells.
fn places_for(shelf: &Shelf, links: &[Link], reference: &Ref) -> Vec<Place> {
    let slug = reference.work_slug();
    // A chelek named in words is the slug the ids carry, as `Open::at`
    // reads it.
    let address = shelf.sections(&slug).slugged(reference.from());
    let spelled: Vec<&str> = address
        .levels()
        .iter()
        .map(|level| level.as_str())
        .collect();

    let mut places: Vec<Place> = Vec::new();
    for link in links {
        // A link the reader rejected is not a statement any more, and the
        // unit's own anchor (or a claimed parallel) is not a citation: the
        // words may name the place the unit sits on without citing it.
        if link.repaired.rejected || !cites(link.repaired.edge.edge_type) {
            continue;
        }
        let stored = stored_far_end(link);
        if stored.from.work() != slug || !inside(stored.from.path(), &spelled) {
            continue;
        }
        // Two rows of the export for one pair of places are one place.
        let at = link.other.from.to_string();
        if places.iter().any(|place| place.at.to_string() == at) {
            continue;
        }
        places.push(Place {
            edge: girsa_link::repair::name_of(
                link.repaired
                    .shipped
                    .as_ref()
                    .unwrap_or(&link.repaired.edge),
            ),
            kind: link.repaired.edge.edge_type,
            at: link.other.from.clone(),
            said: link.said(),
            gone: link.gone,
            moved: !link.gone && !inside(link.other.from.path(), &spelled),
        });
    }
    places
}

/// The far end of a link under the name its row was written with.
///
/// [`Link::other`] is where that end is now. The words of the line were set
/// when the old name was the address, so the old name is what they are held
/// against.
fn stored_far_end(link: &Link) -> &Anchor {
    if link.outgoing {
        &link.repaired.edge.to
    } else {
        &link.repaired.edge.from
    }
}

/// Whether a place's path lies inside the address a citation spells.
fn inside(path: &[String], spelled: &[&str]) -> bool {
    !spelled.is_empty()
        && path.len() >= spelled.len()
        && path.iter().zip(spelled).all(|(have, want)| have == want)
}

/// The same text with every bracket a space.
///
/// A mekor in a commentary is nearly always in brackets, and [`crate::linkify`]
/// reads words between spaces, so `(Berakhot 2a)` would be two words neither
/// of which is a title or a number. One character for one, so every offset
/// still counts into the text that was given.
fn unbracketed(drawn: &str) -> String {
    drawn
        .chars()
        .map(|c| {
            if matches!(c, '(' | ')' | '[' | ']' | '{' | '}') {
                ' '
            } else {
                c
            }
        })
        .collect()
}
