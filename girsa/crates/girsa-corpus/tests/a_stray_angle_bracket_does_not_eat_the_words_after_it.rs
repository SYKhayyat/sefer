//! A stray `<` in a heading is text, not the start of a tag that swallows the
//! rest of the line.
//!
//! `markup::words` said "a character that is not in a tag is kept as it is, so
//! an entity and a stray angle bracket survive the scan", but on seeing `<` it
//! entered tag mode unconditionally and only left it at the next `>`. A heading
//! with a literal less-than either lost everything after it (no `>` on the
//! line) or lost everything between the two stray brackets. The words of a
//! heading are its address; eating them mints an address nobody wrote.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use girsa_corpus::markup::words;

#[test]
fn a_less_than_that_opens_no_tag_keeps_everything_after_it() {
    assert_eq!(words("ראשון < שני"), "ראשון < שני");
    assert_eq!(words("א < ב וגם > ג"), "א < ב וגם > ג");
}

#[test]
fn an_unclosed_tag_does_not_take_the_rest_of_the_line_with_it() {
    assert_eq!(words("ראשון <b שני"), "ראשון <b שני");
}

#[test]
fn real_tags_still_come_off() {
    assert_eq!(words("<b>ראשון</b> שני"), "ראשון שני");
    assert_eq!(words("ראשון<br>שני"), "ראשון שני");
}
