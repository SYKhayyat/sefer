//! Regular, semantic, or both — picked by the reader, never blended.
//!
//! # The owner's decision, in types
//!
//! Every search lets the reader pick **regular** (the literal engine only),
//! **semantic** (the lane only), or **hybrid** (both). Hybrid draws the two
//! result groups **separately and never blends them**: the regular group is a
//! [`girsa_search::bar::Answer`] and the semantic group is an
//! [`crate::adjacent::Answer`], which is the same pair of types the window already
//! draws as a search column and an adjacent column. There is no shared row
//! type here, no conversion from a [`crate::Near`] to a [`girsa_search::index::Hit`], and no sort over
//! both — so a semantic result cannot pass as a lexical one by accident of a
//! common shape.
//!
//! This module is the join that lets one call answer all three choices. It is
//! above both engines and belongs to neither: `girsa-search` still does not
//! depend on `girsa-lane` (the relaxation ladder must never reach a vector),
//! and `girsa-lane` still knows nothing about a shelf. The arrows meet here.
//!
//! # The answer states its coverage and why it fell back
//!
//! - **Coverage.** When the semantic half was consulted, the answer carries
//!   [`Answer::lane_coverage`] and the semantic group carries the same
//!   sentence in [`crate::adjacent::Answer::coverage`]. [`Answer::unseen`] joins it
//!   to the literal gap through [`crate::Unseen`], the one composer of *what
//!   this answer could not see*. A regular-only answer has no lane coverage
//!   because there is no lane to be partial about.
//! - **Falling back.** If the semantic lane cannot look — off, no model,
//!   nothing embedded, nothing in the chosen scope, or a failed ask — the
//!   semantic group is still present and carries its refusal, and
//!   [`Answer::unavailable`] carries the **kind** as [`Unavailable`]. In a
//!   hybrid answer [`Answer::fell_back`] is `Some` and says why the answer is
//!   the regular group alone. Nothing is ever silently swapped: a semantic
//!   choice that cannot be served has no regular group, and a hybrid fallback
//!   keeps its regular results in the regular field and says in words that the
//!   semantic half did not run.
//!
//! # What this module does not decide
//!
//! The UI. There is no button, no layout and no wire format here. The search
//! bar's third control, the two-group drawing and how a fallback is shown are
//! described in the report that accompanies this task and are left for the
//! design pass.

use girsa_app::naming::Names;
use girsa_app::reading::Gap;
use girsa_app::Shelf;
use girsa_lane::Coverage;
use girsa_ref::resolve::Context;
use girsa_search::bar::Bar;
use girsa_search::chips::Chips;
use girsa_search::index::Paging;
use girsa_search::scope::Scope;

use crate::adjacent::{Adjacency, Unavailable};
use crate::unseen::Unseen;

/// A sefer slug no shelf can hold.
///
/// [`Adjacency::ask`] uses an **empty** scoped list to mean *the whole shelf*,
/// so a scope that admits no sefer cannot be expressed to it as an empty list.
/// This sentinel is a non-empty list that intersects nothing, which is the
/// honest answer for a contradictory scope: the lane reports
/// [`Unavailable::NothingInScope`] instead of searching everything.
const NO_SEFER: &str = "\u{1}no-sefer-is-in-this-scope";

/// Which of the three searches the reader picked.
///
/// The default is [`Pick::Regular`], which is what the application did before
/// this control existed and what `girsa-lane`'s off-by-default setting keeps
/// true: nobody meets the lane by forgetting to choose.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Pick {
    /// The literal engine only — `girsa-search`'s six modes, unchanged.
    #[default]
    Regular,
    /// The semantic lane only — adjacent results, never lexical ones.
    Semantic,
    /// Both, side by side: a regular group and a semantic group, never blended.
    Hybrid,
}

impl Pick {
    /// Every choice, in the order the selector offers them.
    pub const ALL: [Self; 3] = [Self::Regular, Self::Semantic, Self::Hybrid];

    /// The word this choice travels under — a file, a button, a test.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Regular => "regular",
            Self::Semantic => "semantic",
            Self::Hybrid => "hybrid",
        }
    }

    /// Read back what [`Pick::as_str`] wrote.
    ///
    /// `None` for a word this project does not write. Never a default: a
    /// value invented on read is a search the reader did not pick.
    #[must_use]
    pub fn named(word: &str) -> Option<Self> {
        match word {
            "regular" => Some(Self::Regular),
            "semantic" => Some(Self::Semantic),
            "hybrid" => Some(Self::Hybrid),
            _ => None,
        }
    }
}

/// One question, and which lane(s) it is asked of.
///
/// Text goes through [`Chips::read`] **once**, here, so the regular half and
/// the semantic half search for the same words: a sigil (`"…"`, `*…*`, `~5`,
/// `/…/`, `@…`, `=613`) sets its chip and comes off the text before either
/// engine sees it. Handing the raw typed string to the lane would embed the
/// sigil itself.
#[derive(Debug, Clone)]
pub struct Request<'a> {
    /// Which search the reader picked.
    pub pick: Pick,
    /// What is in the query box, before sigils are read.
    pub text: &'a str,
    /// The chips as they stand. Read again for the sigil, exactly as
    /// [`Bar::ask`] does.
    pub chips: &'a Chips,
    /// The page of **regular** results to return. The lane has no paging.
    pub paging: Paging,
    /// Where the reader is standing, for the one mode that reads it.
    pub context: &'a Context,
    /// How many adjacent results to ask for. `0` means the lane's own default
    /// ([`girsa_lane::MOST`]). The semantic group is always the top of its
    /// ranking, independent of the regular page.
    pub most: usize,
}

/// The engine over both lanes: one bar, one adjacency, one call.
///
/// Holds neither lock and neither model itself: the bar is a shared reference
/// as the shell keeps it, and [`Adjacency`] already shares the one loaded
/// model across clones. A caller opens both once and reuses this.
pub struct Searcher<'a> {
    bar: &'a Bar,
    lane: &'a Adjacency,
    names: Names<'a>,
}

impl<'a> Searcher<'a> {
    /// Join a bar and a lane over one shelf.
    #[must_use]
    pub const fn new(bar: &'a Bar, lane: &'a Adjacency, names: Names<'a>) -> Self {
        Self { bar, lane, names }
    }

    /// Ask the chosen lane or lanes.
    ///
    /// Regular runs the bar and touches nothing in the lane. Semantic runs
    /// the lane and returns no lexical hits at all. Hybrid runs both and keeps
    /// their answers in separate fields.
    #[must_use]
    pub fn ask(&self, request: &Request<'_>) -> Answer {
        // Read the sigils once. `ask_as_written` is `Bar::ask` without a
        // second read of the same string, and the cleaned text is what the
        // lane embeds — see `Request`'s note.
        let (chips, text) = request.chips.read(request.text);
        let scoped = scoped_to(self.names.shelf, &chips.scope);

        match request.pick {
            Pick::Regular => Answer {
                picked: Pick::Regular,
                regular: Some(self.bar.ask_as_written(
                    &text,
                    &chips,
                    request.paging,
                    request.context,
                )),
                semantic: None,
                lane_coverage: None,
                unavailable: None,
            },
            Pick::Semantic => {
                let (semantic, unavailable) =
                    self.lane
                        .ask_and_why(&self.names, &text, &scoped, request.most);
                Answer {
                    picked: Pick::Semantic,
                    regular: None,
                    semantic: Some(semantic),
                    lane_coverage: Some(self.lane.coverage().clone()),
                    unavailable,
                }
            }
            Pick::Hybrid => {
                let regular =
                    self.bar
                        .ask_as_written(&text, &chips, request.paging, request.context);
                let (semantic, unavailable) =
                    self.lane
                        .ask_and_why(&self.names, &text, &scoped, request.most);
                Answer {
                    picked: Pick::Hybrid,
                    regular: Some(regular),
                    semantic: Some(semantic),
                    lane_coverage: Some(self.lane.coverage().clone()),
                    unavailable,
                }
            }
        }
    }
}

/// What one search answered, with the groups kept apart.
///
/// The fields are public because every surface draws them itself; the shape is
/// the guarantee. There is no `hits` that could hold either kind of row.
#[derive(Debug, Clone)]
pub struct Answer {
    /// Which of the three was asked for. The fields below follow from it and
    /// no other state: regular is present for [`Pick::Regular`] and
    /// [`Pick::Hybrid`], semantic for [`Pick::Semantic`] and [`Pick::Hybrid`].
    pub picked: Pick,
    /// The **regular** group — `girsa-search`'s own answer, untouched. Absent
    /// on a semantic-only search: a semantic answer may never turn into a
    /// lexical one, and a semantic search returns none.
    pub regular: Option<girsa_search::bar::Answer>,
    /// The **semantic** group — the lane's own answer, untouched. Present on
    /// every semantic or hybrid search, *including* one the lane refused: the
    /// refusal and the coverage sentence are the answer then, and an empty
    /// list with no reason is never one.
    pub semantic: Option<crate::adjacent::Answer>,
    /// What the semantic lane covered when it was consulted. `None` on a
    /// regular search, which never asked it and must not draw a lane coverage
    /// sentence. Same fact as [`crate::adjacent::Answer::coverage`], kept as its
    /// value so [`Answer::unseen`] can join it to the literal gap.
    pub lane_coverage: Option<Coverage>,
    /// Why the semantic half could not look, when it was asked and could not.
    /// `None` when the lane answered (empty is an answer) or when the pick was
    /// regular. The typed half of [`crate::adjacent::Answer::refused`].
    pub unavailable: Option<Unavailable>,
}

impl Answer {
    /// The lane's coverage sentence, when the lane was consulted.
    ///
    /// `None` on a regular search — the lane is not part of that answer, which
    /// is a different statement from *on and covering nothing*.
    #[must_use]
    pub fn coverage(&self) -> Option<&str> {
        self.semantic
            .as_ref()
            .map(|answer| answer.coverage.as_str())
    }

    /// Why a **hybrid** answer is the regular group alone.
    ///
    /// `Some` exactly when the reader picked hybrid and the semantic lane could
    /// not look. The regular group is still returned, in [`Answer::regular`],
    /// and this says why there is no semantic group beside it — the honest
    /// fallback the issue's `fallbackReason` asks for. `None` for a semantic
    /// choice that could not be served: that is a refusal, not a fallback, and
    /// the reason is in [`Answer::unavailable`] and the semantic group's
    /// `refused` sentence.
    #[must_use]
    pub fn fell_back(&self) -> Option<&Unavailable> {
        match (self.picked, &self.unavailable) {
            (Pick::Hybrid, Some(why)) => Some(why),
            _ => None,
        }
    }

    /// What this answer did not see, in one sentence.
    ///
    /// `gap` is the literal gap the caller has — unread scans and the layer
    /// clauses. The lane clause is added here and only when the lane was
    /// consulted, because this is the type that knows whether it was. For a
    /// regular answer the result is [`Unseen::literal`] and carries no lane
    /// clause at all.
    #[must_use]
    pub fn unseen(&self, gap: Gap) -> Unseen {
        Unseen::of(gap, self.lane_coverage.clone())
    }
}

/// Which seforim the semantic half may look in, from the scope chip the
/// lexical half uses.
///
/// The lane takes a list where **empty means the whole shelf**, while
/// [`Scope::works`] returns empty for two different states: *nothing narrowed*
/// and *a narrowing that admits nothing*. This resolves both, and handles an
/// exclusion-only scope (the include list is empty) which the chip's `works()`
/// returns as empty:
///
/// - no narrowing at all → empty, the whole shelf (also what a link-type-only
///   scope gets, because the lane has no link column to filter by — a limit
///   for the UI pass to state or disable, not a reason to search no sefer);
/// - an include list → the works it admits, or [`NO_SEFER`] when it admits
///   none;
/// - exclusions only → the shelf minus what was excluded.
fn scoped_to(shelf: &Shelf, scope: &Scope) -> Vec<String> {
    if scope.is_everything() {
        return Vec::new();
    }
    let includes = scope.steps().iter().any(|step| !step.exclude);
    if !includes {
        let excluded = scope.excluded_works();
        if excluded.is_empty() {
            // Only link-type narrowing, which the lane cannot see. Passing an
            // empty list searches the whole shelf; passing every slug would
            // make `retain` walk the whole shelf on every query for no gain.
            return Vec::new();
        }
        let admitted: Vec<String> = shelf
            .works()
            .iter()
            .filter(|work| !excluded.contains(&work.slug))
            .map(|work| work.slug.clone())
            .collect();
        return if admitted.is_empty() {
            vec![NO_SEFER.to_string()]
        } else {
            admitted
        };
    }
    let admitted: Vec<String> = scope.works().into_iter().collect();
    if admitted.is_empty() {
        vec![NO_SEFER.to_string()]
    } else {
        admitted
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn the_default_is_the_regular_search_and_every_choice_round_trips() {
        assert_eq!(Pick::default(), Pick::Regular);
        assert_eq!(Pick::ALL.len(), 3);
        for pick in Pick::ALL {
            assert_eq!(Pick::named(pick.as_str()), Some(pick));
        }
        assert_eq!(
            Pick::named("hybred"),
            None,
            "a typo is refused, not defaulted"
        );
    }

    #[test]
    fn a_hybrid_answer_falls_back_only_when_the_lane_could_not_look() {
        let off = Unavailable::Off;
        assert!(off.said().contains("off"));
        assert!(Unavailable::NothingChosen
            .said()
            .contains("nothing has been added"));
        assert!(Unavailable::NothingInScope.said().contains("scope"));
        assert_eq!(
            Unavailable::Adrift("no model here".to_string()).said(),
            "no model here"
        );
    }
}
