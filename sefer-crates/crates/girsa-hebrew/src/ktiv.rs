//! Ktiv male ↔ ktiv chaser.
//!
//! `כהן` and `כוהן` are one word spelled two ways: the `ו` is a *mater lectionis*
//! — a consonant standing in for a vowel because the vowel itself was not
//! written. Whether a given edition spells it in or out is an editorial habit,
//! not a difference in the word, and the corpus is inconsistent about it in
//! exactly the way that makes a search silently miss.
//!
//! Without nikud there is no way to tell a mater lectionis from a real `ו`
//! (`שור`, an ox, is not `שר`, a minister). So this generates *candidates* and
//! never rewrites: a spelling that no sefer contains simply matches nothing.

use std::collections::HashSet;

use crate::marks::is_hebrew_letter;

/// The two letters that do double duty as vowels.
const MATRES: [char; 2] = ['ו', 'י'];

/// Below this many letters a stem is not a word — `יום` is not `ים`.
const MIN_LETTERS: usize = 3;

/// Long enough that adding a letter is plausible; short enough that the
/// candidate set stays small. A word this long is a compound or a mistake.
const MAX_LETTERS: usize = 12;

/// Every spelling of a word that differs only in its matres lectionis.
///
/// Both directions: `כהן` yields `כוהן`, and `כוהן` yields `כהן`. Every `ו`
/// or `י` between the first letter and the last may be left out at once, and
/// one more may be written in wherever two letters meet — `קידושין` reaches
/// `קדשין`, and `דבר` reaches `דיבור`.
///
/// A first or last letter is never touched. A leading `ו` is a conjunction and
/// belongs to [`crate::peelings`]; a trailing `ו` or `י` is usually a suffix
/// that carries meaning — `רבו`, *his teacher*, is not `רב*`.
pub(crate) fn spellings(word: &str) -> Vec<String> {
    let letters: Vec<char> = word.chars().collect();
    if letters.len() < MIN_LETTERS || letters.len() > MAX_LETTERS {
        return Vec::new();
    }
    if !letters.iter().all(|c| is_hebrew_letter(*c)) {
        return Vec::new();
    }

    // A word is its fixed letters with the matres between them in gaps.
    let last = letters.len() - 1;
    let mut fixed: Vec<char> = vec![letters[0]];
    let mut gaps: Vec<Vec<char>> = vec![Vec::new()];
    for (i, &c) in letters.iter().enumerate().skip(1) {
        if i != last && MATRES.contains(&c) {
            if let Some(gap) = gaps.last_mut() {
                gap.push(c);
            }
        } else {
            fixed.push(c);
            if i != last {
                gaps.push(Vec::new());
            }
        }
    }

    // Every gap may be emptied, shortened, or given one more mater of its own.
    let mut built: Vec<Vec<char>> = vec![vec![fixed[0]]];
    for (i, gap) in gaps.iter().enumerate() {
        let options = gap_options(gap);
        let next_fixed = fixed[i + 1];
        let mut next = Vec::with_capacity(built.len() * options.len());
        for prefix in &built {
            for option in &options {
                let mut candidate = prefix.clone();
                candidate.extend_from_slice(option);
                candidate.push(next_fixed);
                next.push(candidate);
            }
        }
        built = next;
    }

    let mut out: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for candidate in built {
        if candidate.len() < MIN_LETTERS {
            continue;
        }
        let candidate: String = candidate.into_iter().collect();
        if candidate != word && seen.insert(candidate.clone()) {
            out.push(candidate);
        }
    }
    out
}

/// What one gap between two fixed letters may become.
///
/// Any of the matres already there may be left out, and one more may be
/// written in — but a mater is never swapped for the other one: `עיר` does not
/// become `עור`.
fn gap_options(gap: &[char]) -> Vec<Vec<char>> {
    let mut out: Vec<Vec<char>> = Vec::new();
    let mut keep = |candidate: Vec<char>| {
        if !out.contains(&candidate) {
            out.push(candidate);
        }
    };
    for mask in 0u32..(1u32 << gap.len()) {
        let candidate: Vec<char> = gap
            .iter()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(_, c)| *c)
            .collect();
        keep(candidate);
    }
    for at in 0..=gap.len() {
        for m in MATRES {
            let mut candidate = gap.to_vec();
            candidate.insert(at, m);
            keep(candidate);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_male_spelling_is_reachable_from_the_chaser_one() {
        assert!(spellings("כהנ").contains(&"כוהנ".to_string()));
    }

    #[test]
    fn the_chaser_spelling_is_reachable_from_the_male_one() {
        assert!(spellings("כוהנ").contains(&"כהנ".to_string()));
    }

    #[test]
    fn a_trailing_letter_is_left_alone() {
        // רבו is "his teacher". Dropping the ו changes the word.
        assert!(!spellings("רבו").contains(&"רב".to_string()));
    }

    #[test]
    fn a_word_carrying_punctuation_is_not_a_candidate() {
        // שו"ע is an abbreviation. Its ו is not a mater lectionis, and
        // rewriting it would be nonsense.
        assert!(spellings("שו\"ע").is_empty());
    }

    #[test]
    fn every_mater_may_be_left_out_at_once() {
        // spec.md §9.6: `קידושין` reaches `קדשין` — both the י and the ו
        // are left out together, not one at a time.
        assert!(
            spellings("קידושינ").contains(&"קדשינ".to_string()),
            "קידושינ offered {:?}",
            spellings("קידושינ")
        );
    }

    #[test]
    fn a_word_of_two_letters_is_not_offered() {
        // spec.md §9.6: `יום` is not `ים` — a two-letter stem is not a
        // spelling of a longer word.
        assert!(
            !spellings("יומ").contains(&"ימ".to_string()),
            "יומ offered ימ"
        );
        assert!(
            !spellings("עיר").contains(&"ער".to_string()),
            "עיר offered ער"
        );
    }

    #[test]
    fn a_mater_may_be_written_into_every_gap_that_needs_one() {
        // spec.md §9.6: `דבר` reaches `דיבור` — one more ו or י between
        // each pair of letters, not only one letter somewhere in the word.
        assert!(
            spellings("דבר").contains(&"דיבור".to_string()),
            "דבר offered {:?}",
            spellings("דבר")
        );
        // And a doubled mater is a real spelling: כונה / כוונה.
        assert!(
            spellings("כונה").contains(&"כוונה".to_string()),
            "כונה offered {:?}",
            spellings("כונה")
        );
    }
}
