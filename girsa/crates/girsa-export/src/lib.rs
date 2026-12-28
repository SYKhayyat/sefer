//! Handing somebody a sefer with your corrections in it (spec.md §7.4, W22).
//!
//! *Base text + applied patches → a clean `.txt`/`.docx`. Falls out of §4.1 for
//! free.* It does, and this module is the proof of that claim rather than a
//! feature in its own right: the text is already text, the corrections are
//! already an overlay, and a sefer read through [`girsa_app::shelf::Open`] is
//! already corrected. What is left is writing it down.
//!
//! # What "clean" means here
//!
//! - the words as the page shows them — the corpus's inline markup gone, the
//!   nikud as you are reading it;
//! - headings still headings, so the file has the shape the sefer has;
//! - and **four lines at the top saying what this is**: which sefer, from
//!   where, how many corrections were applied and how many were not.
//!
//! That header is not decoration. A corrected sefer that does not say it was
//! corrected is a text somebody will quote as though it were the printed
//! edition, and the whole design of §7.1 is that a correction is a claim
//! somebody made rather than a fact about the sefer.
//!
//! # Why the `.docx` is written by hand
//!
//! A `.docx` is a zip with an XML part in it, and `girsa-corpus` already opens
//! them to read a Word file you dropped on the window. Writing one is the same
//! two files backwards, and taking a docx library for it would be a dependency
//! carrying a rendering model this app has no use for. What matters is that the
//! paragraphs are marked **right-to-left** — `w:bidi` and `w:rtl`, which is what
//! Word needs in order not to lay a Hebrew line out backwards — and that a
//! heading declares `w:pStyle`, which is exactly what the importer reads back.

use std::io::Write;
use std::path::{Path, PathBuf};

use girsa_fix::{Layer, PatchId, Showing};

use girsa_app::display;
use girsa_app::shelf::Open;

/// What to write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Txt,
    Docx,
}

impl Format {
    #[must_use]
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Txt => "txt",
            Self::Docx => "docx",
        }
    }

    #[must_use]
    pub fn named(word: &str) -> Option<Self> {
        match word {
            "txt" => Some(Self::Txt),
            "docx" => Some(Self::Docx),
            _ => None,
        }
    }
}

/// What came out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exported {
    pub path: PathBuf,
    pub segments: usize,
    /// Corrections that are in the words of the file.
    pub corrections: usize,
    /// Corrections that are **not**, because the text they were made against is
    /// no longer there (W20). Counted here and named in the file: exporting is
    /// the moment somebody would otherwise never find out.
    pub stale: usize,
    /// Variants noted rather than applied, under the setting the sefer was read
    /// with.
    pub noted: usize,
}

/// Why a sefer could not be written out.
#[derive(Debug, thiserror::Error)]
pub enum ExportError {
    #[error("writing {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
}

fn io(path: &Path) -> impl Fn(std::io::Error) -> ExportError + '_ {
    move |source| ExportError::Io {
        path: path.display().to_string(),
        source,
    }
}

/// Write a sefer out, with whatever corrections were applied when it was read.
///
/// The `Open` handed in **is** the corrected sefer — that is where the patches
/// were applied (see [`Open::corrected`]) — so this does not apply anything. The
/// layer is here only to count what did not land.
///
/// # Errors
///
/// If the file cannot be written.
pub fn export(
    sefer: &Open,
    fixes: &Layer,
    format: Format,
    pointing: girsa_app::session::Pointing,
    shemos: girsa_app::shemos::Shemos,
    to: &Path,
) -> Result<Exported, ExportError> {
    let mut done = Exported {
        path: to.to_path_buf(),
        segments: sefer.segments.len(),
        corrections: 0,
        stale: 0,
        noted: 0,
    };
    for segment in &sefer.segments {
        if let Some(corrected) = sefer.correction(&segment.id) {
            done.corrections += corrected.applied.len();
            done.stale += corrected.stale.len();
            done.noted += corrected.noted.len();
        }
    }
    // What the sefer's own reading did not account for. The per-segment counts
    // above are the truth of what landed — `Open` re-finds patches stored
    // under older names, so a patch that *is* in the exported words can sit
    // there under a spelling `fixes.on(&id)` would never match. Reconciling by
    // exact id therefore counted the same landing patch as stale, and a
    // genuinely dead one twice: the header claimed הוחל and שלא חל about one
    // correction at the same time. So: collect every patch id the reading
    // accounted for — applied, noted, moved, stale alike — and only what it
    // never saw at all is stale here.
    let mut accounted: std::collections::HashSet<PatchId> = std::collections::HashSet::new();
    for segment in &sefer.segments {
        if let Some(corrected) = sefer.correction(&segment.id) {
            accounted.extend(corrected.applied.iter().map(|a| a.id.clone()));
            accounted.extend(corrected.noted.iter().map(|a| a.id.clone()));
            accounted.extend(corrected.moved.iter().cloned());
            accounted.extend(corrected.stale.iter().cloned());
        }
    }
    done.stale += fixes
        .in_work(sefer.slug())
        .filter(|patch| !accounted.contains(&patch.id))
        .count();

    if let Some(dir) = to.parent() {
        std::fs::create_dir_all(dir).map_err(io(dir))?;
    }
    let lines: Vec<Line> = sefer
        .segments
        .iter()
        .map(|segment| Line {
            heading: segment.kind == girsa_corpus::import::SegmentKind::Heading,
            // The shemos as the reader asked for them — and this is the file
            // that made the setting worth having. An export is printed, and a
            // printed page with a shem on it may not be thrown away.
            //
            // **A line break is a space here.** `Shown::text` is the pane's
            // own count, where a `<br>` is no character; copied into a file,
            // that glued the two words either side of every break into one.
            // `spaced` is the same drawing with the break written as a space,
            // which is the reading `display::plain` gives a quote.
            words: display::Shown::of(&girsa_app::shemos::written(&segment.text, shemos), pointing)
                .spaced()
                .0,
        })
        .filter(|line| !line.words.trim().is_empty())
        .collect();

    match format {
        Format::Txt => write_txt(sefer, &done, &lines, to),
        Format::Docx => write_docx(sefer, &done, &lines, to),
    }?;
    Ok(done)
}

struct Line {
    heading: bool,
    words: String,
}

/// The lines at the top: which sefer, its generated credits — source, edition,
/// provenance and licence where the record carries them — and what was done to
/// it.
fn header(sefer: &Open, done: &Exported) -> Vec<String> {
    let mut out = vec![sefer.work.he_title.clone()];
    if !sefer.work.en_title.is_empty() && sefer.work.en_title != sefer.work.he_title {
        out.push(sefer.work.en_title.clone());
    }
    // The same lines as `girsa_app::printing::header` and the book's page:
    // generated from the record, so the export cannot drift from either.
    out.extend(
        girsa_app::book::Credit::lines(&sefer.work)
            .into_iter()
            .map(|credit| credit.said()),
    );
    if done.corrections > 0 || done.stale > 0 || done.noted > 0 {
        out.push(what_was_done(done));
    }
    out
}

/// The one sentence that keeps a corrected sefer honest.
///
/// Counted in words rather than digits for the small numbers, because this is a
/// line a person reads at the top of a sefer and `1 תיקונים` is not Hebrew.
///
/// It leads with what was applied **only when something was**. A sefer whose
/// corrections all failed to land used to open with `הוחלו 0 תיקונים` before
/// going on to say what had not — announcing an application of nothing.
fn what_was_done(done: &Exported) -> String {
    let mut said = if done.corrections > 0 {
        format!(
            "{} {}",
            if done.corrections == 1 {
                "הוחל"
            } else {
                "הוחלו"
            },
            how_many(done.corrections, "תיקון", "תיקונים", Gender::Masculine),
        )
    } else {
        String::new()
    };
    let add = |said: &mut String, clause: String| {
        if !said.is_empty() {
            said.push_str(" · ");
        }
        said.push_str(&clause);
    };
    if done.noted > 0 {
        add(
            &mut said,
            format!(
                "{} {}",
                how_many(done.noted, "גרסה", "גרסאות", Gender::Feminine),
                if done.noted == 1 {
                    "שנרשמה ולא הוחלה"
                } else {
                    "שנרשמו ולא הוחלו"
                },
            ),
        );
    }
    if done.stale > 0 {
        add(
            &mut said,
            format!(
                "{} {}, משום שהטקסט שתוקן אינו שם עוד",
                how_many(done.stale, "תיקון", "תיקונים", Gender::Masculine),
                if done.stale == 1 {
                    "שלא חל"
                } else {
                    "שלא חלו"
                },
            ),
        );
    }
    said
}

/// Which set of number words a noun takes.
///
/// Hebrew numerals are gendered and this file counts two different nouns with
/// one function, so `גרסה` — feminine — was being handed `אחד` and `שני`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Gender {
    Masculine,
    Feminine,
}

/// A count, in Hebrew, agreeing with what it counts.
///
/// The comment above [`what_was_done`] already argued the small half of this:
/// `1 תיקונים` is not Hebrew, so one and two are words. Two more agreements were
/// wrong underneath it and both are the same mistake — a form written once and
/// applied to everything.
///
/// **The numeral agrees with the noun's gender.** `תיקון` is masculine and takes
/// `אחד` and `שני`; `גרסה` is feminine and takes `אחת` and `שתי`. One function
/// handing the masculine forms to both wrote `גרסה אחד` and `שני גרסאות`.
///
/// **And the verb agrees with the count**, which is [`what_was_done`]'s half:
/// `הוחלו תיקון אחד` is *were applied one correction*, and it was the first line
/// of every exported sefer that carried exactly one correction. Its own test
/// asserted it, which is how it survived — a guard written to match the code
/// rather than the language.
fn how_many(n: usize, one: &str, many: &str, gender: Gender) -> String {
    let (a, two) = match gender {
        Gender::Masculine => ("אחד", "שני"),
        Gender::Feminine => ("אחת", "שתי"),
    };
    match n {
        1 => format!("{one} {a}"),
        2 => format!("{two} {many}"),
        _ => format!("{n} {many}"),
    }
}

fn write_txt(sefer: &Open, done: &Exported, lines: &[Line], to: &Path) -> Result<(), ExportError> {
    let mut body = String::new();
    for line in header(sefer, done) {
        body.push_str(&line);
        body.push('\n');
    }
    body.push('\n');
    for line in lines {
        if line.heading {
            body.push('\n');
        }
        body.push_str(&line.words);
        body.push('\n');
    }
    std::fs::write(to, body).map_err(io(to))
}

// ---------------------------------------------------------------------------
// .docx
// ---------------------------------------------------------------------------

const CONTENT_TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#;

const RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#;

fn write_docx(sefer: &Open, done: &Exported, lines: &[Line], to: &Path) -> Result<(), ExportError> {
    let mut document = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>"#,
    );
    for (n, line) in header(sefer, done).iter().enumerate() {
        // The title is a heading, so the file opens looking like a sefer; the
        // provenance under it is quiet, so it does not look like the text.
        document.push_str(&paragraph(line, n == 0, n > 0));
    }
    for line in lines {
        document.push_str(&paragraph(&line.words, line.heading, false));
    }
    document.push_str("</w:body></w:document>");

    let file = std::fs::File::create(to).map_err(io(to))?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (name, body) in [
        ("[Content_Types].xml", CONTENT_TYPES),
        ("_rels/.rels", RELS),
        ("word/document.xml", document.as_str()),
    ] {
        zip.start_file(name, options)
            .map_err(|e| zipped(to, &e.to_string()))?;
        zip.write_all(body.as_bytes()).map_err(io(to))?;
    }
    zip.finish().map_err(|e| zipped(to, &e.to_string()))?;
    Ok(())
}

fn zipped(to: &Path, why: &str) -> ExportError {
    ExportError::Io {
        path: to.display().to_string(),
        source: std::io::Error::other(why.to_string()),
    }
}

/// One paragraph, right to left.
///
/// `w:bidi` on the paragraph and `w:rtl` on the run: without them Word lays a
/// Hebrew line out left to right, which puts the punctuation at the wrong end
/// and reads as a broken file rather than as a setting.
fn paragraph(text: &str, heading: bool, quiet: bool) -> String {
    // **In schema order.** `CT_PPrBase` and `CT_RPr` are sequences, not bags:
    // `w:pStyle` comes before `w:bidi`, and `w:b`, `w:i`, `w:sz` all come
    // before `w:rtl`. Written the other way round the file is not valid
    // WordprocessingML, and Word is entitled to call the document unreadable
    // rather than lay it out. The importer that reads it back does not care
    // about order, which is why nothing in a round trip would have shown it.
    let mut properties = String::from("<w:pPr>");
    if heading {
        // The style the importer reads back (`girsa_corpus::import::mine`), and
        // the one Word knows.
        properties.push_str(r#"<w:pStyle w:val="Heading1"/>"#);
    }
    properties.push_str("<w:bidi/></w:pPr>");

    let mut run_properties = String::from("<w:rPr>");
    if heading {
        run_properties.push_str("<w:b/><w:sz w:val=\"32\"/>");
    }
    if quiet {
        run_properties.push_str("<w:i/><w:sz w:val=\"18\"/>");
    }
    run_properties.push_str("<w:rtl/></w:rPr>");

    let escaped = girsa_app::markup::text(text);
    let safe: String = escaped.chars().filter(|c| is_xml_char(*c)).collect();
    format!(
        "<w:p>{properties}<w:r>{run_properties}<w:t xml:space=\"preserve\">{safe}</w:t></w:r></w:p>"
    )
}

/// Whether XML 1.0 allows this character at all.
///
/// A text from a file somebody dropped in can carry a control character — a
/// vertical tab, a form feed, the `\u{1}` of a broken export — and `markup::
/// text` escapes only `&`, `<` and `>`. A raw control character is not legal
/// in an XML 1.0 document, so `document.xml` carrying one is a file Word says
/// it cannot open rather than one it lays out. Everything outside XML's
/// `Char` production is dropped here; tab, newline and carriage return are
/// legal and kept.
fn is_xml_char(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r') || (c >= ' ' && c != '\u{FFFE}' && c != '\u{FFFF}')
}

/// How much of a title the suggested file name keeps, in bytes.
///
/// A file name is one path component, and most filesystems stop at 255 bytes
/// (or 255 UTF-16 units on NTFS). A sefer's title can be a whole line — the
/// export is of something somebody dropped in, and nothing limited it — and a
/// name past the filesystem's limit cannot be written at all: `export` opened
/// the file and the write failed with `The file name is too long`, after the
/// reader chose the folder. Two hundred bytes leaves room for the extension
/// under either limit while keeping the whole of any real title.
const NAME_BYTES: usize = 200;

/// A file name for a sefer, for the window's save dialog to start from.
///
/// It has to be a name the filesystem will really accept, because it is handed
/// to `export` unchanged — and a title is the sefer's own, which may carry
/// anything a dropped file let in:
///
/// - the nine characters Windows forbids in a name become `-`;
/// - control characters (a newline from a title read off a file, a bidi mark)
///   become spaces, because a newline in a name is not one;
/// - leading and trailing spaces and dots are trimmed — Windows silently drops
///   them, so the file that was written is not at the path it was asked for;
/// - a reserved device name (`CON`, `NUL`, `COM1` …) gets a `-`, since Windows
///   refuses `CON.txt` as surely as `CON`;
/// - an over-long title is cut on a character boundary, never mid-letter.
///
/// A title that leaves nothing (all dots or spaces) falls back to `ספר` rather
/// than a bare `.txt`.
#[must_use]
pub fn suggested_name(sefer: &Open, format: Format) -> String {
    let title = if sefer.work.he_title.trim().is_empty() {
        sefer.work.slug.replace('/', "-")
    } else {
        sefer.work.he_title.trim().to_string()
    };
    let clean: String = title
        .chars()
        .map(|c| {
            if ['<', '>', ':', '"', '\\', '|', '?', '*', '/'].contains(&c) {
                '-'
            } else if c.is_control() {
                ' '
            } else {
                c
            }
        })
        .collect();
    let mut clean = clean
        .trim_matches(|c: char| c == '.' || c.is_whitespace())
        .to_string();
    if clean.is_empty() {
        clean.push_str("ספר");
    }
    if is_a_reserved_device_name(&clean) {
        clean.push('-');
    }
    if clean.len() > NAME_BYTES {
        let mut cut = NAME_BYTES;
        while cut > 0 && !clean.is_char_boundary(cut) {
            cut -= 1;
        }
        clean.truncate(cut);
        // In case the cut lands after a space or dot, which would put the
        // name back to one the filesystem strips.
        let kept = clean
            .trim_end_matches(|c: char| c == '.' || c.is_whitespace())
            .len();
        clean.truncate(kept);
    }
    format!("{clean}.{}", format.extension())
}

/// Whether this name is one Windows reserves for a device.
///
/// The check is on the stem before any dot, case-insensitively: `CON` and
/// `con.txt` are one name to Windows. Paths made of these characters cannot be
/// opened for writing, so a sefer titled either would always fail to export.
fn is_a_reserved_device_name(name: &str) -> bool {
    let stem = name
        .split('.')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    matches!(stem.as_str(), "con" | "prn" | "aux" | "nul")
        || stem
            .strip_prefix("com")
            .or_else(|| stem.strip_prefix("lpt"))
            .is_some_and(|n| n.len() == 1 && matches!(n.as_bytes()[0], b'1'..=b'9'))
}

/// Which corrections the sefer was read with, said in words for the window.
#[must_use]
pub fn showing_said(showing: Showing) -> &'static str {
    match showing {
        Showing::AsPrinted => "כפי שנדפס",
        Showing::Fixed => "מתוקן",
        Showing::FixedWithVariants => "מתוקן, עם גרסאות",
    }
}

#[cfg(test)]
mod tests {
    // A panic in a test is a failure report. The workspace denies these in
    // library code, where a panic would take the reader's window with it.
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn what_was_done_reads_as_hebrew_for_the_small_numbers() {
        let done = |corrections, stale, noted| Exported {
            path: PathBuf::new(),
            segments: 0,
            corrections,
            stale,
            noted,
        };
        // The verb agrees with the count. This line read `הוחלו תיקון אחד` —
        // *were applied one correction* — at the top of every exported sefer
        // carrying exactly one, and this assertion is where it was kept alive.
        assert_eq!(what_was_done(&done(1, 0, 0)), "הוחל תיקון אחד");
        assert_eq!(what_was_done(&done(2, 0, 0)), "הוחלו שני תיקונים");
        assert_eq!(what_was_done(&done(7, 0, 0)), "הוחלו 7 תיקונים");
        assert!(what_was_done(&done(1, 1, 0)).contains("תיקון אחד שלא חל,"));
        assert!(what_was_done(&done(1, 2, 0)).contains("שני תיקונים שלא חלו"));
        assert!(what_was_done(&done(1, 0, 3)).contains("3 גרסאות שנרשמו"));
        // And the numeral agrees with the noun's gender: `גרסה` is feminine and
        // was being handed `אחד` and `שני`.
        assert!(what_was_done(&done(1, 0, 1)).contains("גרסה אחת שנרשמה ולא הוחלה"));
        assert!(what_was_done(&done(1, 0, 2)).contains("שתי גרסאות שנרשמו ולא הוחלו"));
    }

    #[test]
    fn a_sefer_whose_corrections_all_missed_does_not_announce_applying_zero() {
        // The smaller sibling: `corrections == 0` with `noted > 0` opened the
        // header with `הוחלו 0 תיקונים` — an announcement of applying nothing —
        // before getting to what had actually happened.
        let done = |corrections, stale, noted| Exported {
            path: PathBuf::new(),
            segments: 0,
            corrections,
            stale,
            noted,
        };
        let said = what_was_done(&done(0, 1, 0));
        assert!(!said.contains("הוחל"), "{said}");
        assert!(said.starts_with("תיקון אחד שלא חל"), "{said}");

        let said = what_was_done(&done(0, 2, 3));
        // No applied clause, so nothing announces an application of nothing;
        // both facts are still said, in the order they always were.
        assert!(!said.contains("0 "), "{said}");
        assert!(said.starts_with("3 גרסאות שנרשמו ולא הוחלו"), "{said}");
        assert!(said.contains("שני תיקונים שלא חלו"), "{said}");
    }

    #[test]
    fn a_paragraph_is_right_to_left_and_a_heading_says_so() {
        let plain = paragraph("שלום", false, false);
        assert!(plain.contains("<w:bidi/>"), "{plain}");
        assert!(plain.contains("<w:rtl/>"), "{plain}");
        assert!(!plain.contains("pStyle"), "{plain}");

        let heading = paragraph("סימן א", true, false);
        assert!(
            heading.contains(r#"<w:pStyle w:val="Heading1"/>"#),
            "{heading}"
        );
    }

    #[test]
    fn the_properties_of_a_paragraph_are_written_in_the_order_the_schema_asks_for() {
        // `CT_PPrBase` is a sequence: `w:pStyle` comes before `w:bidi`. `CT_RPr`
        // is one too: `w:b`, `w:i` and `w:sz` all come before `w:rtl`. The
        // heading and the quiet lines were written the other way round — bidi
        // first, rtl first — which is not valid WordprocessingML, and the
        // importer's round trip cannot see it because it reads elements in any
        // order. Word is the reader that enforces the schema.
        let before = |xml: &str, first: &str, then: &str| {
            let at = |needle: &str| {
                xml.find(needle)
                    .unwrap_or_else(|| panic!("{needle} is not in {xml}"))
            };
            assert!(
                at(first) < at(then),
                "{first} must come before {then}: {xml}"
            );
        };
        let heading = paragraph("סימן א", true, false);
        before(&heading, "<w:pStyle", "<w:bidi/>");
        before(&heading, "<w:b/>", "<w:sz");
        before(&heading, "<w:sz", "<w:rtl/>");

        let quiet = paragraph("מקור", false, true);
        before(&quiet, "<w:bidi/>", "</w:pPr>");
        before(&quiet, "<w:i/>", "<w:sz");
        before(&quiet, "<w:sz", "<w:rtl/>");

        let plain = paragraph("שלום", false, false);
        assert!(plain.contains("<w:rPr><w:rtl/></w:rPr>"), "{plain}");
    }

    #[test]
    fn the_markup_of_a_word_file_cannot_be_broken_by_the_text_in_it() {
        // A sefer really does contain `<`, and a segment carrying one would end
        // the run element and produce a file Word refuses to open.
        let escaped = paragraph("שווה < משהו & עוד", false, false);
        assert!(escaped.contains("שווה &lt; משהו &amp; עוד"), "{escaped}");
    }

    #[test]
    fn a_control_character_never_reaches_the_word_file() {
        // XML 1.0 does not allow U+0001 or a vertical tab in character data,
        // and `markup::text` escapes only `&`, `<` and `>`. A segment from a
        // file somebody dropped in can carry one.
        let dirty = paragraph("א\u{0001}ב\u{000B}ג\u{0008}", false, false);
        for bad in ['\u{0001}', '\u{0008}', '\u{000B}'] {
            assert!(!dirty.contains(bad), "{bad:?} is in {dirty}");
        }
        assert!(dirty.contains("אבג"), "the letters survive: {dirty}");
        // What XML does allow is still there: a tab and a line break.
        let legal = paragraph("א\tב\nג", false, false);
        assert!(legal.contains("א\tב\nג"), "{legal}");
    }
}
