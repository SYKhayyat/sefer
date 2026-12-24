//! A text file that has blank lines is read by its blank lines.
//!
//! `paragraphs` chose between "split on blank lines" and "one line is one
//! paragraph" by asking whether the split produced **more than one** piece.
//! A file whose only paragraph is surrounded by blank lines — leading blank
//! lines, or a trailing blank line after a single multi-line paragraph —
//! produced exactly one piece, so it took the fallback and became one segment
//! per line instead of one paragraph. The author did leave blank lines; the
//! count of resulting pieces is not the question.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use girsa_corpus::import::mine::paragraphs;

#[test]
fn a_single_paragraph_surrounded_by_blank_lines_is_still_one_paragraph() {
    let got = paragraphs("\n\nראשון\nהמשך\n\n");
    assert_eq!(
        got.len(),
        1,
        "{:?}",
        got.iter().map(|s| &s.text).collect::<Vec<_>>()
    );
    assert_eq!(got[0].text, "ראשון המשך");
}

#[test]
fn a_file_with_no_blank_line_still_gets_one_segment_per_line() {
    let got = paragraphs("ראשון\nשני\nשלישי");
    assert_eq!(
        got.iter().map(|s| s.text.as_str()).collect::<Vec<_>>(),
        ["ראשון", "שני", "שלישי"]
    );
}
