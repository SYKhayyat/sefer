//! A query that holds no word after normalization is refused, not handed to
//! tantivy as an empty phrase query.
//!
//! `ask_as_written` refused a box that is empty when trimmed, and nothing else
//! that leaves no word to search for. A lone sof pasuq (`׃`), a maqaf (`־`), a
//! single nikud point or a pasted control character all normalize to nothing —
//! `Query::plan().words` is empty — and the phrase path built a tantivy
//! `PhraseQuery` with no terms in it. Tantivy asserts on that
//! (`A phrase query is required to have strictly more than one term`), which
//! closed the window; the order-free proximity path with no positions never
//! returned at all.
//!
//! The answer is the one an empty box already gets: a refusal, `NothingAsked`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use girsa_ref::resolve::Context;
use girsa_search::bar::{Answer, Bar, Why};
use girsa_search::chips::Chips;
use girsa_search::facets::Catalogue;
use girsa_search::index::{BuildReport, Paging, SearchIndex};
use girsa_search::torat_emet::{Match, Together};
use girsa_search::Mode;

fn bar(name: &str) -> Bar {
    let root: PathBuf = std::env::temp_dir().join(name);
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let mut index = SearchIndex::in_memory().unwrap();
    index
        .declare(BuildReport {
            works: 0,
            segments: 0,
            link_types: false,
        })
        .unwrap();
    Bar::new(index, Catalogue::of(&[]), &root, None)
}

/// Inputs that are not empty when trimmed and hold no word once normalized.
const NOTHING: [&str; 6] = [
    "\u{05C3}", // ׃ sof pasuq — word-breaking punctuation, a space alone
    "\u{05BE}", // ־ maqaf
    "\u{05B0}", // ְ a single sheva
    "\u{0000}", // a pasted control character
    "\u{200F}", // right-to-left mark
    "\u{0000}\u{200F}\u{05C3}",
];

#[test]
fn a_query_with_no_word_in_it_is_refused_in_every_word_mode_and_shape() {
    let bar = bar("girsa-nothing-asked");
    let shapes = [
        Together::Anywhere,
        Together::Phrase,
        Together::Near { words: 2 },
    ];
    for text in NOTHING {
        for mode in [Mode::ToratEmet, Mode::Smart, Mode::Mistyped] {
            for together in shapes {
                for matching in [Match::Word, Match::Contains, Match::Letters] {
                    let chips = Chips {
                        mode,
                        together,
                        matching,
                        ..Chips::default()
                    };
                    let answer = bar.ask(text, &chips, Paging::first(), &Context::default());
                    match answer {
                        Answer::Refused(refusal) => {
                            assert_eq!(refusal.why, Why::NothingAsked, "{text:?} {mode:?}");
                            assert_eq!(refusal.said, "nothing to search for", "{text:?}");
                        }
                        other => panic!(
                            "{text:?} {mode:?} {together:?} {matching:?} was not refused: {other:?}"
                        ),
                    }
                }
            }
        }
    }
}
