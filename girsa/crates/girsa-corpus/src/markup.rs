//! Taking tags off a line that is not a page.
//!
//! Two readers of the corpus strip markup off text that is never drawn on
//! screen: the title lists in [`crate::lexicon`] (`<i>Shulḥan Arukh, Oraḥ
//! Ḥayyim</i>` is one spelling of a sefer's name) and the Otzaria headings in
//! [`crate::import::otzaria`]. Each had its own copy of the same twelve-line
//! scanner, and both copies dropped every tag to nothing — a `<br>` included.
//!
//! **A line break is a space.** A title with a break in it is two pieces of one
//! title, and a heading is two lines of one heading; deleting the tag instead
//! of writing the space glued the last word before it to the first word after
//! it, and the glued word matches neither the title nor the heading it came
//! from. That is the same rule `girsa_app::display::plain` writes for the page,
//! one layer down: what a reader sees on two lines is two words.
//!
//! `girsa_app::display::plain` is the one other scanner in the workspace that
//! reads the corpus's markup (`bits`/`runs` there, because the pane needs the
//! style of every word as well as the words). This module is for the two that
//! only ever want the words.

/// The words of a marked-up string: every tag off, and a line break written as
/// one space.
///
/// A character that is not in a tag is kept as it is, so an entity and a stray
/// angle bracket survive the scan. The ends are trimmed, because a break at
/// either end of a title would otherwise leave a space on it.
#[must_use]
pub fn words(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '<' {
            out.push(c);
            continue;
        }
        // Only a `<` that starts a tag name opens one. A less-than followed by
        // a space, a digit or nothing at all is text, and the scan must not
        // swallow the rest of the line looking for a `>` that ends no tag.
        let opens_a_tag = chars
            .peek()
            .is_some_and(|n| n.is_ascii_alphabetic() || matches!(n, '/' | '!' | '?'));
        if !opens_a_tag {
            out.push('<');
            continue;
        }
        let mut tag = String::new();
        let mut closed = false;
        for inner in chars.by_ref() {
            if inner == '>' {
                closed = true;
                break;
            }
            tag.push(inner);
        }
        if !closed {
            // A truncated tag is not markup that can be taken off without
            // losing the words after it; keep what was written.
            out.push('<');
            out.push_str(&tag);
        } else if is_break(&tag) {
            out.push(' ');
        }
    }
    out.trim().to_string()
}

/// Whether the inside of a tag names a line break — `br`, `br/`, `br /`,
/// `<BR>`.
fn is_break(tag: &str) -> bool {
    tag.trim_start()
        .split([' ', '\t', '\n', '\r', '/'])
        .next()
        .is_some_and(|name| name.eq_ignore_ascii_case("br"))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn a_tag_goes_and_the_words_stay() {
        assert_eq!(
            words("<i>Shulḥan Arukh, Oraḥ Ḥayyim</i>"),
            "Shulḥan Arukh, Oraḥ Ḥayyim"
        );
        assert_eq!(words("<b>ברכות</b>"), "ברכות");
        assert_eq!(words("  <span class=\"x\">ברכות</span>  "), "ברכות");
        assert_eq!(words("ברכות"), "ברכות");
        assert_eq!(words(""), "");
    }

    #[test]
    fn a_line_break_is_a_space_and_not_a_glue() {
        // The defect: both copies of this scan dropped `<br>` like any other
        // tag, so a title or heading split over two lines became one word that
        // matches nothing.
        assert_eq!(words("ראשון<br>שני"), "ראשון שני");
        assert_eq!(words("ראשון<br/>שני"), "ראשון שני");
        assert_eq!(words("ראשון<br />שני"), "ראשון שני");
        assert_eq!(words("ראשון<BR>שני"), "ראשון שני");
        assert_eq!(words("<b>ראשון</b><br>שני"), "ראשון שני");
        // A break at either end is a space that is trimmed off, not words
        // glued together.
        assert_eq!(words("<br>ראשון<br>"), "ראשון");
    }
}
