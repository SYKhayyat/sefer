//! Turning prose full of citations into refs.
//!
//! spec.md §10.5, BUILDER.md W19. **High-confidence patterns only** (decision
//! 12). Prose full of citations becomes live refs, and *anything ambiguous
//! stays plain text*. The rules are deliberately narrow:
//!
//! 1. the resolver must return [`Resolution::Exact`] — a citation that names
//!    two seforim is left alone, not narrowed to the first;
//! 2. the citation must carry an **address**. A bare title in prose is usually
//!    a subject and not a mekor: *the Mishnah Berurah writes at length* is not
//!    a citation of anything, and linking it would put a ref on a sentence
//!    nobody was citing in;
//! 3. **every level of that address is a number or a daf.** The resolver will
//!    read a named level, which is right for a citation somebody typed into a
//!    box and wrong for prose: `ברכות ב. ועיין שו"ע` resolves as Berakhot at a
//!    section called `ועיין שו"ע`, swallowing the next citation whole. In prose
//!    a mekor is a title and numbers.
//!
//! Every one of those refuses more than it accepts, on purpose. A wrong link in
//! a sefer somebody prints is worse than a plain string, and there is no way to
//! tell from the printed page which one it was.
//!
//! # Why this lives here and not on the desk
//!
//! It was in `girsa-desk`, beside *where did I use this*, because both were
//! written for the Ksav loop on the same day. They are not the same shape:
//! `who_cites` scans your documents and needs a desk, and this is a function of
//! **a lexicon and a string** and needs nothing at all. Leaving it up there made
//! it unreachable from the reading pane, because `girsa-desk` depends on this
//! crate and a crate cannot depend back. The pane is where a note is actually
//! read, so a citation typed into a note stayed dead text on the one surface
//! that shows it. `girsa_desk::linkify` is still that path — it re-exports this.

use girsa_ref::{resolve, Lexicon, Ref, Resolution};

/// A citation found in prose, and where it is.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Linked {
    /// Where it sits in the text, in **characters**.
    pub from: usize,
    pub to: usize,
    /// The citation as it was written.
    pub text: String,
    /// The ref it resolves to, exactly.
    pub reference: String,
}

/// The longest citation a lexicon can start with is this many words.
///
/// A title is up to `longest_variant_words` and the address after it is at
/// most a handful: `רמב"ם הלכות תפילה פרק ד' הלכה א'` is seven. The cap keeps
/// linkify linear in the length of the prose rather than quadratic.
const ADDRESS_WORDS: usize = 6;

/// How much of a resolvable citation the scanner keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Breadth {
    /// One work only — what [`linkify`] has always meant.
    Certain,
    /// Every work the words can mean, kept apart so a caller with evidence
    /// can settle the choice. Nothing here chooses.
    Any,
}

/// A citation the words can be read as, with every reading they allow.
///
/// Not a link. This is what a caller that holds something stronger than the
/// words — the graph, for `girsa_app::quoted` — may narrow by, and it is never
/// shown to a reader as a citation on its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Offered {
    /// Where it sits in the text, in **characters**.
    pub(crate) from: usize,
    pub(crate) to: usize,
    /// Every ref the words can name, one per work when the title is shared.
    pub(crate) references: Vec<String>,
}

/// One citation the scanner found.
struct Scanned {
    take: usize,
    from: usize,
    to: usize,
    text: String,
    references: Vec<String>,
}

/// Find the citations in a piece of prose — **the ones that are certain**.
///
/// See the module note for the three rules. What this returns is safe to turn
/// into links; everything else is left as somebody's words.
#[must_use]
pub fn linkify(lexicon: &Lexicon, prose: &str) -> Vec<Linked> {
    scanned(lexicon, prose, Breadth::Certain)
        .into_iter()
        .filter_map(|found| {
            let reference = found.references.into_iter().next()?;
            Some(Linked {
                from: found.from,
                to: found.to,
                text: found.text,
                reference,
            })
        })
        .collect()
}

/// The same scanner, keeping every reading of a title two seforim share.
///
/// `linkify` drops those on purpose: in prose, with nothing else in hand,
/// ambiguity is a reason to leave ink alone. A caller that already has the
/// line's links can see which sefer the linker meant, and this is the list it
/// narrows. Every rule of [`linkify`] still applies — an address, all
/// numbered, a prefix peeled only when what is left resolves.
#[must_use]
pub(crate) fn offered(lexicon: &Lexicon, prose: &str) -> Vec<Offered> {
    scanned(lexicon, prose, Breadth::Any)
        .into_iter()
        .map(|found| Offered {
            from: found.from,
            to: found.to,
            references: found.references,
        })
        .collect()
}

fn scanned(lexicon: &Lexicon, prose: &str, breadth: Breadth) -> Vec<Scanned> {
    let words: Vec<(usize, &str)> = word_positions(prose);
    let longest = lexicon.longest_variant_words() + ADDRESS_WORDS;

    let mut out: Vec<Scanned> = Vec::new();
    let mut at = 0;
    while at < words.len() {
        let mut taken = None;
        // Longest first: `שו"ע או"ח סימן א' סעיף ב'` has to beat `שו"ע`, or a
        // citation is linked to the whole Shulchan Arukh and lands on its
        // first page.
        for take in (1..=longest.min(words.len() - at)).rev() {
            let (start, _) = words[at];
            let (last_start, last_word) = words[at + take - 1];
            let end = last_start + last_word.chars().count();
            let text: String = prose.chars().skip(start).take(end - start).collect();

            // A sentence ends a citation with punctuation: `Orach Chayim 1:3.`,
            // `... 1:3;`, `... 1:3:`. A full stop or colon after a daf *is* its
            // amud, though (`ברכות ב.`), so the whole candidate is tried first
            // for those marks and trimmed only when it does not resolve —
            // unless the mark is plainly the sentence's, which
            // [`ends_the_sentence`] decides. A comma or semicolon is never the
            // end of an address — `ב, א` has it inside — so trimming it first
            // keeps it out of the link's range.
            let trailing = text
                .chars()
                .rev()
                .take_while(|c| matches!(c, '.' | ':' | ',' | ';'))
                .count();
            let whole = text.trim().to_string();
            let readings: Vec<(String, usize)> = if trailing > 0 {
                let trimmed: String = text
                    .chars()
                    .take(text.chars().count() - trailing)
                    .collect::<String>()
                    .trim()
                    .to_string();
                if ends_the_sentence(&text, trailing) {
                    vec![(trimmed, trailing), (whole, 0)]
                } else {
                    vec![(whole, 0), (trimmed, trailing)]
                }
            } else {
                vec![(whole, 0)]
            };

            // A leading prefix letter is how citations are written in prose:
            // *וכתב בשו"ע* is the commonest shape there is. Peeled only from
            // the first word, and only when what is left resolves — the rules
            // below still have to hold, so this widens where a citation is
            // found and never what it is found to be.
            let mut found = None;
            for (candidate, removed) in readings {
                let Some((offset, reading, references)) = reading(lexicon, &candidate, breadth)
                else {
                    continue;
                };
                found = Some((offset, reading, references, removed));
                break;
            }
            let Some((offset, reading, references, removed)) = found else {
                continue;
            };
            taken = Some(Scanned {
                take,
                from: start + offset,
                to: end - removed,
                text: reading,
                references,
            });
            break;
        }
        match taken {
            Some(found) => {
                at += found.take;
                out.push(found);
            }
            None => at += 1,
        }
    }
    out
}

/// One reading of a candidate phrase: the refs it names and where the citation
/// starts in the candidate.
fn reading(
    lexicon: &Lexicon,
    candidate: &str,
    breadth: Breadth,
) -> Option<(usize, String, Vec<String>)> {
    let trimmed = candidate.trim();
    let initial = resolve(lexicon, trimmed);
    let (offset, reading, second) = match &initial {
        Resolution::Exact(_) => (0usize, trimmed.to_string(), None),
        Resolution::Ambiguous(_) if breadth == Breadth::Any => (0usize, trimmed.to_string(), None),
        _ => {
            let peeled = peel(trimmed)?;
            let second = resolve(lexicon, &peeled);
            if matches!(second, Resolution::Unresolved) {
                return None;
            }
            (1usize, peeled, Some(second))
        }
    };
    let resolution = second.unwrap_or(initial);
    let resolution = match (breadth, resolution) {
        (Breadth::Certain, Resolution::Ambiguous(_)) => return None,
        (_, resolution) => resolution,
    };
    let refs = match resolution {
        Resolution::Exact(reference) => vec![reference],
        Resolution::Ambiguous(references) => references,
        Resolution::Unresolved => return None,
    };
    // Rule 2: a bare title in prose is a subject, not a mekor. Rule 3: in
    // prose, a mekor is a title and numbers. Anything else is the resolver
    // reading the rest of the sentence as a section name, which is right when
    // somebody typed a citation and wrong for a commentary's prose.
    let numbered = |reference: &Ref| {
        let from_ok = !reference.from().is_empty()
            && reference
                .from()
                .levels()
                .iter()
                .all(girsa_ref::Level::is_numbered);
        let to_ok = reference
            .to()
            .is_none_or(|to| to.levels().iter().all(girsa_ref::Level::is_numbered));
        from_ok && to_ok
    };
    let references: Vec<String> = refs
        .into_iter()
        .filter(numbered)
        .map(|reference| reference.to_string())
        .collect();
    if references.is_empty() {
        return None;
    }
    Some((offset, reading, references))
}

/// Whether the punctuation at the end of a candidate citation is the
/// sentence's and not part of the address.
///
/// A comma or semicolon never ends an address. A full stop or colon does, as
/// a daf's amud mark — `ב.`, `ב:`, `לא:` — and the resolver reads *any*
/// number with one attached as a daf, which is right in a citation box and
/// wrong in prose in two shapes:
///
/// * a Hebrew numeral carries a geresh or gershayim (`ג'`, `י"ג`), and a daf
///   is never written with one (`girsa_ref::daf::to_hebrew` strips them);
/// * the word before it names another level — `סעיף ג'.`, `סימן ב.` — and only
///   `דף` / `daf` names a daf.
///
/// Either way the mark is the sentence's, so the trimmed reading is tried
/// first. `ברכות ב.` and `ברכות דף ב.` have neither and stay a daf.
fn ends_the_sentence(text: &str, trailing: usize) -> bool {
    let last = text.chars().last().unwrap_or(' ');
    if matches!(last, ',' | ';') {
        return true;
    }
    // More than one mark in a row (`.;`, `..`) is never a daf's amud, so it
    // is the sentence's and the trimmed reading is tried first.
    if trailing != 1 {
        return true;
    }
    let mut words = text.split_whitespace().rev();
    let word = words.next().unwrap_or("");
    let before_the_mark: String = word.chars().rev().skip(1).collect();
    if before_the_mark
        .chars()
        .any(|c| matches!(c, '\'' | '"' | '\u{05f3}' | '\u{05f4}'))
    {
        return true;
    }
    match words.next() {
        Some(before) if girsa_ref::resolve::is_section_word(before) => {
            return !matches!(girsa_hebrew::normalize(before).as_str(), "דפ" | "daf");
        }
        _ => {}
    }
    // The mark is the sentence's unless the last word with its mark is a
    // Hebrew daf: `ברכות ב.` is daf 2a, but `Orach Chayim 1:3.` and
    // `Berakhot 2a.` end an address and a sentence, not an amud.
    girsa_ref::daf::parse(word).is_none()
}

/// The same citation with a leading prefix letter taken off its first word.
///
/// `בשו"ע` → `שו"ע`. Only the eight letters that are prefixes in Hebrew, and
/// only when there is something left after them.
fn peel(text: &str) -> Option<String> {
    let mut chars = text.chars();
    let first = chars.next()?;
    if !matches!(first, 'ו' | 'ה' | 'ב' | 'כ' | 'ל' | 'מ' | 'ש' | 'ד') {
        return None;
    }
    let rest = chars.as_str();
    (!rest.trim().is_empty()).then(|| rest.to_string())
}

/// Every word of the prose, with where it starts in characters.
fn word_positions(prose: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    let mut start = None;
    let mut byte_start = 0;
    for (at, (byte, c)) in prose.char_indices().enumerate() {
        if c.is_whitespace() {
            if let Some(from) = start.take() {
                out.push((from, &prose[byte_start..byte]));
            }
        } else if start.is_none() {
            start = Some(at);
            byte_start = byte;
        }
    }
    if let Some(from) = start {
        out.push((from, &prose[byte_start..]));
    }
    out
}

#[cfg(test)]
mod tests {
    // A panic in a test is a failure report. The workspace denies these in
    // library code, where a panic would take the reader's window with it.
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use girsa_ref::Work;

    fn lexicon() -> Lexicon {
        let mut lex = Lexicon::default();
        lex.add(
            Work {
                slug: "shulchan-arukh/orach-chayim".into(),
                he_title: "שולחן ערוך, אורח חיים".into(),
                en_title: "Shulchan Arukh, Orach Chayim".into(),
            },
            &[
                "שו\"ע או\"ח",
                "שולחן ערוך אורח חיים",
                "או\"ח",
                "Orach Chayim",
                "Shulchan Arukh, Orach Chayim",
            ],
        );
        lex.add(
            Work {
                slug: "tur/orach-chayim".into(),
                he_title: "טור, אורח חיים".into(),
                en_title: "Tur, Orach Chayim".into(),
            },
            // The same spelling as the Shulchan Arukh's volume: this is what
            // makes `או"ח` genuinely ambiguous, and it is true of the corpus.
            &["או\"ח"],
        );
        lex.add(
            Work {
                slug: "bavli/berakhot".into(),
                he_title: "ברכות".into(),
                en_title: "Berakhot".into(),
            },
            &["ברכות", "Berakhot"],
        );
        lex
    }

    #[test]
    fn a_citation_in_prose_becomes_a_ref() {
        let found = linkify(
            &lexicon(),
            "וכתב בשו\"ע או\"ח סימן א' סעיף ג' דראוי לכל ירא שמים",
        );
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].reference, "girsa:shulchan-arukh/orach-chayim/1:3");
        assert_eq!(found[0].text, "שו\"ע או\"ח סימן א' סעיף ג'");
    }

    #[test]
    fn a_citation_that_names_two_seforim_stays_plain_text() {
        // BUILDER rule 6 and spec.md §10.5: ambiguity is surfaced, never
        // resolved. `או"ח` is the Orach Chayim of the Shulchan Arukh *and* of
        // the Tur, and a linkify that picked one would be wrong half the time
        // in a way nobody could see on the printed page.
        assert!(linkify(&lexicon(), "עיין או\"ח סימן א'").is_empty());
    }

    #[test]
    fn an_ambiguous_citation_keeps_both_readings_for_a_caller_with_evidence() {
        let found = offered(&lexicon(), "עיין או\"ח סימן א' סעיף ג'");
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].references.len(), 2, "{found:?}");
        assert!(
            found[0]
                .references
                .contains(&"girsa:shulchan-arukh/orach-chayim/1:3".to_string()),
            "{:?}",
            found[0].references
        );
        assert!(
            found[0]
                .references
                .contains(&"girsa:tur/orach-chayim/1:3".to_string()),
            "{:?}",
            found[0].references
        );
        let prose = "עיין או\"ח סימן א' סעיף ג'";
        let span: String = prose
            .chars()
            .skip(found[0].from)
            .take(found[0].to - found[0].from)
            .collect();
        assert_eq!(span, "או\"ח סימן א' סעיף ג'");
    }

    #[test]
    fn a_bare_title_is_a_subject_and_not_a_mekor() {
        // *The Shulchan Arukh writes at length* is not a citation of anything.
        assert!(linkify(&lexicon(), "השולחן ערוך אורח חיים מאריך בזה").is_empty());
        assert!(linkify(&lexicon(), "ברכות היא מסכת ארוכה").is_empty());
    }

    #[test]
    fn the_longest_citation_wins_rather_than_the_first_title_that_matches() {
        let found = linkify(&lexicon(), "שולחן ערוך אורח חיים סימן קכ\"א סעיף ג'");
        assert_eq!(found.len(), 1);
        assert_eq!(
            found[0].reference,
            "girsa:shulchan-arukh/orach-chayim/121:3"
        );
    }

    #[test]
    fn a_citation_that_ends_a_sentence_is_still_a_citation() {
        // F21: a full stop, semicolon or colon after the last number belongs
        // to the sentence, not to the address. A comma was already outside the
        // address but was being included in the link's span.
        for (prose, expected, expected_text) in [
            (
                "Orach Chayim 1:3.",
                "girsa:shulchan-arukh/orach-chayim/1:3",
                "Orach Chayim 1:3",
            ),
            (
                "Orach Chayim 1:3;",
                "girsa:shulchan-arukh/orach-chayim/1:3",
                "Orach Chayim 1:3",
            ),
            (
                "Orach Chayim 1:3:",
                "girsa:shulchan-arukh/orach-chayim/1:3",
                "Orach Chayim 1:3",
            ),
            (
                "Orach Chayim 1:3,",
                "girsa:shulchan-arukh/orach-chayim/1:3",
                "Orach Chayim 1:3",
            ),
            // More than one mark in a row is never the amud of a daf.
            (
                "Orach Chayim 1:3..",
                "girsa:shulchan-arukh/orach-chayim/1:3",
                "Orach Chayim 1:3",
            ),
            // A Hebrew numeral carries a geresh or gershayim, and a daf is
            // never written with one: `ג'.` is three and a full stop, not daf
            // 3a. The resolver reads the trailing mark as an amud when it is
            // handed the whole candidate, so the trimmed reading has to come
            // first — otherwise the citation opens a place it does not name.
            (
                "שולחן ערוך אורח חיים סימן א' סעיף ג'.",
                "girsa:shulchan-arukh/orach-chayim/1:3",
                "שולחן ערוך אורח חיים סימן א' סעיף ג'",
            ),
            (
                "שולחן ערוך אורח חיים סימן א' סעיף ג';",
                "girsa:shulchan-arukh/orach-chayim/1:3",
                "שולחן ערוך אורח חיים סימן א' סעיף ג'",
            ),
            (
                "שולחן ערוך אורח חיים סימן א' סעיף ג':",
                "girsa:shulchan-arukh/orach-chayim/1:3",
                "שולחן ערוך אורח חיים סימן א' סעיף ג'",
            ),
            // And a level word that is not `דף` says the number after it is
            // that level, so the mark after it is the sentence's too.
            (
                "Orach Chayim siman 2.",
                "girsa:shulchan-arukh/orach-chayim/2",
                "Orach Chayim siman 2",
            ),
            (
                "שולחן ערוך אורח חיים סימן ב.",
                "girsa:shulchan-arukh/orach-chayim/2",
                "שולחן ערוך אורח חיים סימן ב",
            ),
        ] {
            let found = linkify(&lexicon(), prose);
            assert_eq!(found.len(), 1, "{prose}: {found:?}");
            assert_eq!(found[0].reference, expected, "{prose}");
            assert_eq!(found[0].text, expected_text, "{prose}");
            let span: String = prose
                .chars()
                .skip(found[0].from)
                .take(found[0].to - found[0].from)
                .collect();
            assert_eq!(span, expected_text, "{prose}");
        }
    }

    #[test]
    fn a_daf_written_with_its_label_keeps_the_dot_that_is_its_amud() {
        // The other side of the rule: `דף` names a daf, so the full stop after
        // the number is the amud and the link still opens 2a.
        let found = linkify(&lexicon(), "ברכות דף ב.");
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].reference, "girsa:bavli/berakhot/2a");
        assert_eq!(found[0].text, "ברכות דף ב.");
    }

    #[test]
    fn a_full_stop_after_a_gershayim_numeral_is_not_a_daf_even_mid_sentence() {
        let prose = "ועיין שו\"ע או\"ח סימן א' סעיף ג'. ואחר כך";
        let found = linkify(&lexicon(), prose);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].reference, "girsa:shulchan-arukh/orach-chayim/1:3");
        assert_eq!(found[0].text, "שו\"ע או\"ח סימן א' סעיף ג'");
        let span: String = prose
            .chars()
            .skip(found[0].from)
            .take(found[0].to - found[0].from)
            .collect();
        assert_eq!(span, found[0].text, "the full stop is not in the link");
    }

    #[test]
    fn a_dot_that_is_a_daf_amud_is_not_sentence_punctuation() {
        let found = linkify(&lexicon(), "ברכות ב.");
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].reference, "girsa:bavli/berakhot/2a");
        assert_eq!(found[0].text, "ברכות ב.");
        let found = linkify(&lexicon(), "ברכות ב:");
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].reference, "girsa:bavli/berakhot/2b");
        assert_eq!(found[0].text, "ברכות ב:");
    }

    #[test]
    fn two_citations_in_one_line_are_two_links() {
        let found = linkify(
            &lexicon(),
            "ברכות ב. ועיין שו\"ע או\"ח סימן נ\"ח סעיף א' בהגה",
        );
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].reference, "girsa:bavli/berakhot/2a");
        assert_eq!(found[1].reference, "girsa:shulchan-arukh/orach-chayim/58:1");
        // And the spans are where they are: a linkifier that reported the
        // wrong offsets would put the link on the words beside the citation.
        let one: String = "ברכות ב. ועיין שו\"ע או\"ח סימן נ\"ח סעיף א' בהגה"
            .chars()
            .skip(found[1].from)
            .take(found[1].to - found[1].from)
            .collect();
        assert_eq!(one, found[1].text);
    }
}
