//! A byte-order mark names the encoding, and a file cut short inside a
//! character is still that encoding.
//!
//! `mine::decode` only accepted the UTF-8-with-BOM branch when the rest was
//! valid UTF-8 and then fell through to the Hebrew code pages. A UTF-8 file
//! truncated mid-character is not valid UTF-8, so its own BOM bytes were read
//! as Windows-1255 letters and the whole sefer came out as plausible Hebrew
//! gibberish, labelled `windows-1255`. UTF-16 was decoded with
//! `chunks_exact(2)`, which drops an odd trailing byte without a word — the
//! truncated character vanished rather than being visibly U+FFFD.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use girsa_corpus::import::mine::decode;

#[test]
fn a_utf8_bom_file_cut_mid_character_is_utf8_with_a_replacement_mark() {
    // BOM, ש (D7 A9), and the first byte of the next letter.
    let bytes = [0xEF, 0xBB, 0xBF, 0xD7, 0xA9, 0xD7];
    let (text, encoding) = decode(&bytes);
    assert_eq!(
        encoding, "utf-8",
        "the file's own BOM was ignored and the bytes read as a code page"
    );
    assert_eq!(text, "ש\u{FFFD}", "the torn character was not made visible");
}

#[test]
fn a_utf16_file_with_an_odd_trailing_byte_makes_the_torn_character_visible() {
    // BOM LE, א (D0 05), and the first byte of the next unit.
    let bytes = [0xFF, 0xFE, 0xD0, 0x05, 0xE1];
    let (text, encoding) = decode(&bytes);
    assert_eq!(encoding, "utf-16");
    assert_eq!(
        text, "א\u{FFFD}",
        "the odd trailing byte was dropped rather than reported"
    );
}
