//! Which characters are marks, which are letters, and which are punctuation.
//!
//! spec.md §9.1 says nikud and te'amim are stripped in every mode, no toggle,
//! and gives the range `U+0591–U+05C7`. That range is not all marks, and the
//! difference matters:
//!
//! | Code point | What it is | What we do |
//! |---|---|---|
//! | `U+05BE` ־ maqaf | joins two words, like a hyphen | **space** |
//! | `U+05C0` ׀ paseq | a divider between words | **space** |
//! | `U+05C3` ׃ sof pasuq | ends a verse, like a full stop | **space** |
//! | `U+05C6` ׆ nun hafukha | a scribal bracket around a passage | **space** |
//! | everything else in range | combining marks | **deleted** |
//!
//! Deleting maqaf instead of replacing it would turn `אֶת־הַשָּׁמַיִם` into the single
//! token `אתהשמים`, and searching for `השמים` would then not find the second
//! verse of the Torah. That is the exact failure mode §9.2 exists to prevent, so
//! the four punctuation marks break words rather than vanishing.

/// The block Hebrew combining marks live in, per spec.md §9.1.
const MARK_BLOCK: core::ops::RangeInclusive<char> = '\u{0591}'..='\u{05C7}';

/// Hebrew punctuation that sits inside the mark block but separates words.
const WORD_BREAKING: [char; 4] = [
    '\u{05BE}', // ־ MAQAF
    '\u{05C0}', // ׀ PASEQ
    '\u{05C3}', // ׃ SOF PASUQ
    '\u{05C6}', // ׆ NUN HAFUKHA
];

/// A nikud point, te'amim accent, or other Hebrew combining mark — something
/// that is stripped because nobody types it.
#[must_use]
pub fn is_mark(c: char) -> bool {
    c == '\u{FB1E}' || (MARK_BLOCK.contains(&c) && !WORD_BREAKING.contains(&c))
}

/// Hebrew punctuation that separates two words rather than decorating one.
#[must_use]
pub fn is_word_breaking_punctuation(c: char) -> bool {
    WORD_BREAKING.contains(&c)
}

/// A zero-width character whose only job is to steer the display direction in
/// mixed Hebrew/Arabic and Latin text.
///
/// It is invisible on the page and says nothing about the word it sits in, so
/// it vanishes like a mark rather than breaking the word — a pasted `ב\u{200F}ראשית`
/// is still one word.
#[must_use]
pub fn is_bidi_control(c: char) -> bool {
    matches!(
        c,
        '\u{061C}' // ARABIC LETTER MARK
            | '\u{200E}' // LEFT-TO-RIGHT MARK
            | '\u{200F}' // RIGHT-TO-LEFT MARK
            | '\u{202A}'..='\u{202E}' // EMBEDDING / OVERRIDE CONTROLS
            | '\u{2066}'..='\u{2069}' // ISOLATE CONTROLS
    )
}

/// A Hebrew consonant, `א` through `ת`, including the five final forms.
///
/// Deliberately excludes the Yiddish ligatures `װ ױ ײ` (`U+05F0`–`U+05F2`) and
/// the geresh/gershayim punctuation above them, which are handled separately.
#[must_use]
pub fn is_hebrew_letter(c: char) -> bool {
    ('\u{05D0}'..='\u{05EA}').contains(&c)
}

/// Final letters, paired with the medial form they fold to.
///
/// Which form a letter takes is decided by where it sits in the word, not by
/// what it means, so folding them costs nothing and buys a great deal: it is
/// what lets `מלך` be found inside `מלכים`, and what keeps a peeled prefix from
/// leaving a final letter stranded in the middle of a stem.
pub const FINAL_FORMS: [(char, char); 5] = [
    ('\u{05DA}', '\u{05DB}'), // ך → כ
    ('\u{05DD}', '\u{05DE}'), // ם → מ
    ('\u{05DF}', '\u{05E0}'), // ן → נ
    ('\u{05E3}', '\u{05E4}'), // ף → פ
    ('\u{05E5}', '\u{05E6}'), // ץ → צ
];

/// Fold a precomposed Hebrew presentation form to the ordinary letter it
/// stands for.
///
/// Word processors and old PDFs sometimes keep the compatibility characters
/// from the Alphabetic Presentation Forms block — `U+FB2A` is a shin with its
/// dot, `U+FB31` a bet with dagesh. They carry a letter and its nikud in one
/// code point; the letter is kept, the rest vanishes with the marks. A final
/// form is folded to its medial form by the caller.
///
/// `U+FB4F` (alef-lamed ligature) is two letters, not one, and is left to the
/// ordinary walker.
#[must_use]
pub fn fold_presentation_form(c: char) -> Option<char> {
    let base = match c {
        '\u{FB1D}' => '\u{05D9}',
        '\u{FB20}' => '\u{05E2}',
        '\u{FB21}' => '\u{05D0}',
        '\u{FB22}' => '\u{05D3}',
        '\u{FB23}' => '\u{05D4}',
        '\u{FB24}' => '\u{05DB}',
        '\u{FB25}' => '\u{05DC}',
        '\u{FB26}' => '\u{05DD}',
        '\u{FB27}' => '\u{05E8}',
        '\u{FB28}' => '\u{05EA}',
        '\u{FB2A}'..='\u{FB2D}' => '\u{05E9}',
        '\u{FB2E}'..='\u{FB30}' => '\u{05D0}',
        '\u{FB31}' => '\u{05D1}',
        '\u{FB32}' => '\u{05D2}',
        '\u{FB33}' => '\u{05D3}',
        '\u{FB34}' => '\u{05D4}',
        '\u{FB35}' => '\u{05D5}',
        '\u{FB36}' => '\u{05D6}',
        '\u{FB38}' => '\u{05D8}',
        '\u{FB39}' => '\u{05D9}',
        '\u{FB3A}' => '\u{05DA}',
        '\u{FB3B}' => '\u{05DB}',
        '\u{FB3C}' => '\u{05DC}',
        '\u{FB3E}' => '\u{05DE}',
        '\u{FB40}' => '\u{05E0}',
        '\u{FB41}' => '\u{05E1}',
        '\u{FB43}' => '\u{05E3}',
        '\u{FB44}' => '\u{05E4}',
        '\u{FB46}' => '\u{05E6}',
        '\u{FB47}' => '\u{05E7}',
        '\u{FB48}' => '\u{05E8}',
        '\u{FB49}' => '\u{05E9}',
        '\u{FB4A}' => '\u{05EA}',
        '\u{FB4B}' => '\u{05D5}',
        '\u{FB4C}' => '\u{05D1}',
        '\u{FB4D}' => '\u{05DB}',
        '\u{FB4E}' => '\u{05E4}',
        _ => return None,
    };
    Some(base)
}

/// Fold a final letter to its medial form. Any other character is returned
/// unchanged.
#[must_use]
pub fn fold_final(c: char) -> char {
    match FINAL_FORMS.iter().find(|(final_form, _)| *final_form == c) {
        Some((_, medial)) => *medial,
        None => c,
    }
}

/// Every character the corpus uses for a geresh — the mark on `גְּמָ׳` and `ה'`.
///
/// There are this many because the corpus genuinely uses them all: Berakhot
/// writes `גְּמָ׳` with `U+05F3`, while Mishnah Berurah writes `ה'` with an ASCII
/// apostrophe, and text pasted from a word processor arrives with curly quotes.
/// They are the same mark and must fold together, or an abbreviation found in
/// one sefer is invisible in another.
const GERESH_FORMS: [char; 4] = [
    '\u{05F3}', // ׳ HEBREW PUNCTUATION GERESH
    '\'',       // ' APOSTROPHE
    '\u{2018}', // ' LEFT SINGLE QUOTATION MARK
    '\u{2019}', // ' RIGHT SINGLE QUOTATION MARK
];

/// Every character the corpus uses for gershayim — the mark inside `שו"ע`.
const GERSHAYIM_FORMS: [char; 4] = [
    '\u{05F4}', // ״ HEBREW PUNCTUATION GERSHAYIM
    '"',        // " QUOTATION MARK
    '\u{201C}', // " LEFT DOUBLE QUOTATION MARK
    '\u{201D}', // " RIGHT DOUBLE QUOTATION MARK
];

/// The single character every geresh folds to.
pub const CANONICAL_GERESH: char = '\'';
/// The single character every gershayim folds to.
pub const CANONICAL_GERSHAYIM: char = '"';

/// Is this any of the four spellings of a geresh?
///
/// Separate from [`is_gershayim`] because Hebrew uses the two marks
/// differently, and a reader that cannot tell them apart gets both rules wrong:
/// gershayim sit **between** letters in an acronym (`שו״ע`, `ע״ב`), while a
/// geresh is also an abbreviation marker at the **end** of a word (`תוס׳`,
/// `סי׳`). Ksav's speller turns on exactly that distinction — see its `joins`.
#[must_use]
pub fn is_geresh(c: char) -> bool {
    GERESH_FORMS.contains(&c)
}

/// Is this any of the four spellings of gershayim?
#[must_use]
pub fn is_gershayim(c: char) -> bool {
    GERSHAYIM_FORMS.contains(&c)
}

/// Fold any of the geresh or gershayim spellings to its canonical character.
///
/// They are *folded*, not removed. The mark says "this is an abbreviation", and
/// that is worth keeping: it is what tells [`crate::variants`] to look `שו"ע` up
/// in the abbreviation table. Removing it is offered separately, as
/// [`crate::VariantKind::GershayimDropped`].
#[must_use]
pub fn fold_quote_mark(c: char) -> Option<char> {
    if GERESH_FORMS.contains(&c) {
        Some(CANONICAL_GERESH)
    } else if GERSHAYIM_FORMS.contains(&c) {
        Some(CANONICAL_GERSHAYIM)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_four_punctuation_marks_in_the_range_are_not_treated_as_marks() {
        for c in WORD_BREAKING {
            assert!(
                !is_mark(c),
                "{c:?} (U+{:04X}) must not be stripped",
                c as u32
            );
            assert!(is_word_breaking_punctuation(c));
        }
    }

    #[test]
    fn nikud_and_teamim_are_marks() {
        for c in ['\u{05B0}', '\u{05B7}', '\u{05BC}', '\u{0591}', '\u{05C7}'] {
            assert!(is_mark(c), "U+{:04X} must be stripped", c as u32);
        }
    }

    #[test]
    fn every_spelling_of_a_quote_mark_folds_to_one_character() {
        for c in GERESH_FORMS {
            assert_eq!(fold_quote_mark(c), Some(CANONICAL_GERESH));
        }
        for c in GERSHAYIM_FORMS {
            assert_eq!(fold_quote_mark(c), Some(CANONICAL_GERSHAYIM));
        }
        assert_eq!(fold_quote_mark('א'), None);
    }

    #[test]
    fn final_letters_fold_and_ordinary_letters_do_not() {
        assert_eq!(fold_final('ך'), 'כ');
        assert_eq!(fold_final('ץ'), 'צ');
        assert_eq!(fold_final('א'), 'א');
    }
}
