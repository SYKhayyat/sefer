//! Writing real Ksav markup — the document language, in the shared repository.
//!
//! # Why this is not inside Ksav
//!
//! spec.md §10.3 is blunt about it: *lightweight means the UI, not the format.
//! The buffer writes real Ksav/Typst markup from the first keystroke. If it
//! invents its own note format, we get exactly the drift that embedding was
//! meant to prevent and the handoff becomes lossy.*
//!
//! Girsa has a Ksav buffer in it (W17). For that buffer to write real Ksav, the
//! two applications have to agree on what a quote block *is* — and an agreement
//! in prose between two repositories is the thing this whole shared repository
//! exists to replace. So the markup writer lives here, both applications
//! compile it, and Ksav's own `source` module is a wrapper around it.
//!
//! Every construct below is an existing command in Ksav's `typst/ksav.typ`:
//!
//! | | |
//! |---|---|
//! | [`quote_block`] | `#ציטוט[…]` — a block quote |
//! | [`mekor`] | `#מראה_מקום[…]` — the citation as a footnote, which is what a sefer does |
//! | [`inline_citation`] | `#מקור[…]` — the citation inline, in small grey type |
//! | [`editor_note`] | `#הערת_עורך[…]` — a note *about* the text, never part of it |
//! | [`heading`] | `#כותרת1[…]` … `#כותרת6[…]` |
//!
//! # Escaping is the whole of the danger
//!
//! A quote from a sefer is arbitrary text and routinely contains `#` (as a
//! numeral sign), `[`, `]` and `\`. Unescaped, a `[` opens a content block that
//! never closes, and Typst cannot report it until it reaches end of file —
//! thousands of characters from the quote, with the preview blank and nothing
//! pointing at what caused it.

#![doc(html_root_url = "https://docs.rs/girsa-ksav")]

pub mod read;

pub use read::{read, Block, NoteKind, ALIASES, PARAM_ALIASES};

use girsa_source::{Range, SourcePacket};

/// How the citation is placed relative to the quote.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CitationPlacement {
    /// A mekor footnote — `#מראה_מקום[…]`. What a sefer does.
    #[default]
    Mekor,
    /// Inline after the quote, in small type, keeping the ref —
    /// `#מקור_חי(מקור: "…")[…]`.
    Inline,
}

/// Turn a packet into real Ksav markup.
///
/// What lands in the buffer is a document, not an import format that has to be
/// converted later.
///
/// # A source with no words is a mareh makom
///
/// A packet whose `text` is empty is not a failed quote — it is a **citation on
/// its own**, which is what a page of a scan is until it has been OCR'd
/// (spec.md §6.3, W25): the daf is citable long before anything can read the
/// words off it. Written as a quote it would arrive in the document as
/// `#ציטוט[]`, an empty block that looks exactly like a paste that went wrong,
/// and the writer has no way to tell which end it happened at. So it arrives as
/// the mekor alone, which is the thing that was actually sent.
#[must_use]
pub fn to_ksav(packet: &SourcePacket, placement: CitationPlacement) -> String {
    let mut out = String::with_capacity(packet.text.len() + packet.display.len() + 64);
    let quoting = !packet.text.trim().is_empty();
    if quoting {
        out.push_str(&quote_block(&packet.text));
    }
    match placement {
        CitationPlacement::Mekor => out.push_str(&mekor_with_sources(
            &packet.display,
            Some(&packet.reference),
            packet.range,
            packet.was.as_deref(),
            &packet.quoted,
        )),
        CitationPlacement::Inline if quoting => {
            // The inline citation is still a citation: it keeps the ref it was
            // made from. Writing the printed display alone lost the place, so
            // the document could not regenerate or re-style what it quoted.
            out.push(' ');
            out.push_str(&live_citation(&packet.display, &packet.reference));
        }
        // With nothing in front of it there is nothing for a citation to be
        // *inline* with, and `#מקור[…]` alone is a source note floating in the
        // prose. A mareh makom is what a sefer writes here.
        CitationPlacement::Inline => out.push_str(&mekor_with_sources(
            &packet.display,
            Some(&packet.reference),
            packet.range,
            packet.was.as_deref(),
            &packet.quoted,
        )),
    }
    if let Some(note) = &packet.note {
        // A margin note that travelled with the source is the writer's own
        // words, so it arrives as an editor's comment rather than as part of
        // the quote.
        out.push_str(&editor_note(note));
    }
    out.push('\n');
    out
}

/// `#ציטוט[…]` — a block quote.
#[must_use]
pub fn quote_block(text: &str) -> String {
    format!("#ציטוט[{}]", escape(text))
}

/// `#מראה_מקום(מקור: "girsa:…")[…]` — the citation as a footnote, **carrying
/// the ref**.
///
/// The ref is stored and not printed, and it is the whole of the pairing's
/// promise (spec.md §10.2): a document that keeps the *place* can be re-printed
/// in another style, or have its quotes regenerated against a corrected
/// edition, without touching a word of the prose. A document that keeps only
/// the printed string can do neither — and until this argument existed, that is
/// exactly what Girsa was writing.
///
/// It is also what `#מראה_מקומות()` collects into a source list at the back:
/// the refs are already in the document, so a mareh mekomos is a sort and a
/// print.
/// `range` is which characters of the quoted place the quote actually was.
/// [`Range::is_all`] and `None` are both written as **nothing at all** — a
/// document that quotes a whole se'if says so by saying nothing, which is what
/// every document written before this argument existed already says, and what
/// makes them all still correct.
#[must_use]
pub fn mekor(citation: &str, reference: Option<&str>, range: Option<Range>) -> String {
    mekor_with_words(citation, reference, range, None)
}

/// The same, carrying the words the range named.
///
/// `was` is written as `מילים: "…"` beside `תווים: "…"`. The range is where
/// the words sat when the quote was made; the words say which characters the
/// range meant, so a correction above it cannot leave the citation pointing at
/// a plausible slice of somebody else's text. Written only where there is a
/// partial range to explain: a whole-place citation stays exactly as it was.
#[must_use]
pub fn mekor_with_words(
    citation: &str,
    reference: Option<&str>,
    range: Option<Range>,
    was: Option<&str>,
) -> String {
    mekor_with_sources(citation, reference, range, was, &[])
}

/// The same, carrying also the sources the quoted unit itself cites (#45).
///
/// `מצטט: "girsa:… girsa:…"` rides beside the anchor ref. A commentary is both
/// where it sits and what it points at, and a document that holds only the
/// first has lost the second.
#[must_use]
pub fn mekor_with_sources(
    citation: &str,
    reference: Option<&str>,
    range: Option<Range>,
    was: Option<&str>,
    quoted: &[String],
) -> String {
    match reference {
        Some(reference) => format!(
            "#מראה_מקום(מקור: \"{}\"{}{}{})[{}]",
            in_a_string(reference),
            characters(range),
            words(range, was),
            sources(quoted),
            escape(citation)
        ),
        None => format!("#מראה_מקום[{}]", escape(citation)),
    }
}

/// `מצטט: "…"` — the sources the quoted unit cites, or nothing when it cites
/// none this library could hold.
fn sources(quoted: &[String]) -> String {
    if quoted.is_empty() {
        String::new()
    } else {
        // #82: the sources are separated by spaces, so a ref that itself holds
        // a space escapes it (`\ `). Ref separators are never escaped, which
        // is what lets the reader tell `girsa:foo bar/1:1` from two refs.
        let refs: Vec<String> = quoted.iter().map(|r| in_a_ref(r)).collect();
        format!(", מצטט: \"{}\"", refs.join(" "))
    }
}

/// Escaping for one ref inside the space-separated `מצטט:` list: like
/// [`in_a_string`], and also escapes whitespace so the list separator stays
/// unambiguous on read-back (#82).
fn in_a_ref(r: &str) -> String {
    let mut out = String::with_capacity(r.len() + 4);
    for c in r.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_whitespace() => {
                out.push('\\');
                out.push(c);
            }
            c => out.push(c),
        }
    }
    out
}

/// The named argument that carries the range, or nothing.
///
/// `תווים: "4-19"` — characters, half-open, counted in the text **as
/// the reader was shown it**. `"4-"` is *from there to the end*, which is what
/// a highlight that runs off the last word means and what an editor who adds a
/// word to the se'if should still get.
fn characters(range: Option<Range>) -> String {
    match range {
        Some(range) if !range.is_all() => match range.to {
            Some(to) => format!(", תווים: \"{}-{to}\"", range.from),
            None => format!(", תווים: \"{}-\"", range.from),
        },
        _ => String::new(),
    }
}

/// `מילים: "…"` — the words the range named, or nothing when there is no
/// partial range to anchor (or a packet from before the field existed).
fn words(range: Option<Range>, was: Option<&str>) -> String {
    match (range, was) {
        (Some(range), Some(was)) if !range.is_all() && !was.is_empty() => {
            format!(", מילים: \"{}\"", in_a_string(was))
        }
        _ => String::new(),
    }
}

/// One `מקור:` a document stores: the place, which characters of it, and the
/// words those characters were.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cited {
    /// The `girsa:` ref.
    pub reference: String,
    /// The characters of it this citation quoted, if the document said.
    ///
    /// `None` is *the whole of what the ref names* — see [`mekor`]. It is not
    /// the packet's `None`, which means nobody recorded one; by the time a
    /// citation is in a document the two have the same answer, and only the
    /// document's spelling of it survives.
    pub range: Option<Range>,
    /// The words the range named, if the document said.
    ///
    /// `None` on a citation written before the field existed. That is *nobody
    /// recorded what was quoted*, and the only honest answer is the old one:
    /// place the range by its offsets. A citation that does carry the words
    /// can be found again after the text moved under the offsets — and
    /// `None` is not the same as words that are gone, which is a citation
    /// whose range cannot be placed at all.
    pub was: Option<String>,
    /// The sources the quoted unit itself cites, where the document said (#45).
    pub quoted: Vec<String>,
}

/// Every citation the document stores, in the order they appear.
///
/// [`refs_in`] is this with the ranges dropped and the repeats removed. It is
/// written that way round on purpose: a second scanner over the same markup
/// would be a second answer to *what does this document cite*, and the two
/// would disagree the first time either grew an argument.
#[must_use]
pub fn cited_in(markup: &str) -> Vec<Cited> {
    let mut out = Vec::new();
    for key in keys_in(markup) {
        // From the opening of the call's argument list, not from after the
        // ref: named arguments may be written in any order, and reading only
        // what followed the ref lost `תווים:`/`מילים:` when they came first.
        let args = call_args(&markup[key.args_from..]);
        // The ref goes through the same string reader as every other argument.
        // The writer escapes it for a Typst string ([`in_a_string`]), so the
        // two quotes that delimit it here are not the only ones it can contain:
        // a ref carrying a `"` ended the value at the escape and one carrying a
        // `\` came back with the writer's backslash still on it. Both read as a
        // ref — a *different* work — so nothing complained: the document cited
        // a place Girsa had never sent it to.
        let Some(found) = arg_string(args, KEY) else {
            continue;
        };
        if !found.starts_with("girsa:") {
            continue;
        }
        out.push(Cited {
            reference: found,
            range: range_in(args),
            was: words_in(args),
            quoted: quoted_in(args),
        });
    }
    out
}

/// If a Typst comment opens at the byte offset `at` of `s`, the byte offset
/// just past it.
///
/// A comment is not markup: `//` runs to the end of its line and `/* … */`
/// runs to the *matching* `*/`, nesting as Typst nests them. An unterminated
/// one runs to the end of the text, which is what the compressor reads too.
///
/// Both of this module's walks ask this before treating a `/` or a `מקור:` as
/// markup, so a citation-looking call inside a comment is not counted as a
/// citation and is not rewritten by [`retargeted`].
fn comment_end(s: &str, at: usize, markup: bool) -> Option<usize> {
    let rest = s.get(at..)?;
    let bytes = rest.as_bytes();
    if bytes.starts_with(b"//") {
        if markup
            && (s.as_bytes()[..at].ends_with(b"http:") || s.as_bytes()[..at].ends_with(b"https:"))
        {
            return None;
        }
        return Some(rest.find('\n').map_or(s.len(), |i| at + i + 1));
    }
    if !bytes.starts_with(b"/*") {
        return None;
    }
    let mut depth = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i..].starts_with(b"/*") {
            depth += 1;
            i += 2;
        } else if bytes[i..].starts_with(b"*/") {
            depth -= 1;
            i += 2;
            if depth == 0 {
                return Some(at + i);
            }
        } else {
            i += 1;
        }
    }
    Some(s.len())
}

/// One past the closing backticks of the raw block opened at byte offset `at`
/// of `s`, or `None` when no raw block opens there.
///
/// Typst's raw blocks are inert: a `//` inside them is text, not a comment, and
/// a bracket inside one does not open or close anything. An unterminated raw
/// block runs to the end of the text, as Typst reads it.
pub(crate) fn raw_end(s: &str, at: usize) -> Option<usize> {
    let bytes = s.as_bytes();
    if bytes.get(at) != Some(&b'`') {
        return None;
    }
    let mut run = 1usize;
    while bytes.get(at + run) == Some(&b'`') {
        run += 1;
    }
    if run == 2 {
        return Some(at + 2);
    }
    let mut found = 0usize;
    let mut i = at + run;
    while i < bytes.len() {
        if bytes[i] == b'`' {
            found += 1;
            if found == run {
                return Some(i + 1);
            }
        } else {
            found = 0;
        }
        i += 1;
    }
    Some(s.len())
}

/// The arguments of the call this `מקור:` sits in, from just after its
/// opening `(` up to the `)` that closes it — and never past that into the
/// citation's body, where the words of prose could hold anything.
fn call_args(rest: &str) -> &str {
    let mut depth = 1usize;
    let mut in_string = false;
    let mut escaped = false;
    let mut at = 0usize;
    while at < rest.len() {
        let Some(ch) = rest[at..].chars().next() else {
            break;
        };
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            at += ch.len_utf8();
            continue;
        }
        if ch == '`' {
            if let Some(end) = raw_end(rest, at) {
                at = end;
                continue;
            }
        }
        if ch == '/' {
            if let Some(end) = comment_end(rest, at, false) {
                at = end;
                continue;
            }
        }
        match ch {
            '"' => in_string = true,
            '(' => depth += 1,
            ')' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return &rest[..at];
                }
            }
            _ => {}
        }
        at += ch.len_utf8();
    }
    // A malformed call with no closing paren. Still only up to the body's
    // bracket, as before, so one broken citation cannot swallow the next one.
    let end = rest.find(']').unwrap_or(rest.len());
    &rest[..end]
}

/// The named argument that carries a citation's ref.
const KEY: &str = "מקור:";

/// Where in `markup` a `מקור:` sits that is really a citation's argument, by
/// byte offset of its first character.
///
/// # Why this is not `markup.find`
///
/// It was, and the scan had no idea whether what it found was markup of this
/// document or *words*. `מקור:` is a named argument, so it only means anything
/// inside a `(…)` argument list — and a quoted passage lives inside a `[…]`
/// content body, where a sefer that happens to discuss citations, or a document
/// quoting another document, prints those five characters as prose. Counted as
/// a citation, such a passage made [`cited_in`] disagree with the document and
/// made [`retargeted`] rewrite words somebody wrote, against its own promise
/// that *a `girsa:` ref sitting in the prose … is not this function's to
/// rewrite*.
///
/// So: inside parentheses, outside a string literal, and not behind a
/// backslash. That admits the citation Ksav writes wherever it is written —
/// including inside a footnote, which is a real citation at bracket depth one
/// and is why the test is the parenthesis and not the bracket.
///
/// One scanner, for the same reason [`cited_in`] gives: two answers to *which
/// of these is a citation* would disagree the first time either grew an
/// argument, and this one is asked by both walks.
/// One `מקור:` key and where its call's argument list starts. The whole
/// argument list is what both readers of a citation work from — the key's own
/// offset is not needed, and was not read.
struct Key {
    args_from: usize,
}

fn keys_in(markup: &str) -> Vec<Key> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Mode {
        Content,
        Code,
    }
    let mut out = Vec::new();
    // Which mode each open delimiter put us in. Typst has two: content, where
    // `"` is a gershayim and `(` is a parenthesis, and code, where they are a
    // string and an argument list. Treating every quote as a string delimiter
    // let one שו"ע in a quote hide every citation after it. Each frame also
    // remembers where just after its opening `(` is, so the whole argument
    // list can be read whatever order its named arguments were written in.
    let mut stack: Vec<(Mode, usize)> = Vec::new();
    let mut in_string = false;
    let mut at = 0usize;
    while at < markup.len() {
        // A boundary check rather than an iterator, because the walk skips a
        // whole key when it finds one and `char_indices` cannot be told to.
        if !markup.is_char_boundary(at) {
            at += 1;
            continue;
        }
        let Some(ch) = markup[at..].chars().next() else {
            break;
        };
        if in_string {
            match ch {
                '\\' => {
                    at += ch.len_utf8();
                    if let Some(next) = markup[at..].chars().next() {
                        at += next.len_utf8();
                    }
                }
                '"' => {
                    in_string = false;
                    at += 1;
                }
                _ => at += ch.len_utf8(),
            }
            continue;
        }
        if ch == '\\' {
            // The escape covers whatever follows it, however wide.
            at += ch.len_utf8();
            if let Some(next) = markup[at..].chars().next() {
                at += next.len_utf8();
            }
            continue;
        }
        let in_markup = stack.last().is_none_or(|frame| frame.0 == Mode::Content);
        if ch == '`' {
            // A raw block is inert: `//` and `מקור:` inside it are text.
            if let Some(end) = raw_end(markup, at) {
                at = end;
                continue;
            }
        }
        if ch == '/' {
            // A comment is not markup: `// #מקור(מקור: "girsa:…")[…]` in a
            // comment is somebody's note, not a citation the document stores.
            // In markup, an `http://` or `https://` link is not a comment.
            if let Some(end) = comment_end(markup, at, in_markup) {
                at = end;
                continue;
            }
        }
        if stack.last().map(|frame| frame.0) == Some(Mode::Code) {
            match ch {
                '"' => {
                    in_string = true;
                    at += 1;
                }
                '(' => {
                    at += 1;
                    stack.push((Mode::Code, at));
                }
                ')' => {
                    if stack.last().map(|frame| frame.0) == Some(Mode::Code) {
                        stack.pop();
                    }
                    at += 1;
                }
                '[' => {
                    stack.push((Mode::Content, at));
                    at += 1;
                }
                ']' => {
                    if stack.last().map(|frame| frame.0) == Some(Mode::Content) {
                        stack.pop();
                    }
                    at += 1;
                }
                _ => {
                    if markup[at..].starts_with(KEY) {
                        let args_from = stack.last().map_or(at, |frame| frame.1);
                        out.push(Key { args_from });
                        at += KEY.len();
                        continue;
                    }
                    at += ch.len_utf8();
                }
            }
            continue;
        }
        // Content mode. A command name after `#` may open code arguments or a
        // content body; everything else is words, including quotes and parens.
        match ch {
            '#' => {
                at += ch.len_utf8();
                while let Some(name) = markup[at..].chars().next() {
                    if name == '_' || name.is_alphanumeric() {
                        at += name.len_utf8();
                    } else {
                        break;
                    }
                }
                match markup[at..].chars().next() {
                    Some('(') => {
                        at += 1;
                        stack.push((Mode::Code, at));
                    }
                    Some('[') => {
                        stack.push((Mode::Content, at));
                        at += 1;
                    }
                    _ => {}
                }
            }
            '[' => {
                stack.push((Mode::Content, at));
                at += 1;
            }
            ']' => {
                if stack.last().map(|frame| frame.0) == Some(Mode::Content) {
                    stack.pop();
                }
                at += 1;
            }
            _ => at += ch.len_utf8(),
        }
    }
    out
}
/// The same document, with every citation's ref sent through `moved`.
///
/// `moved` is asked about each `girsa:` ref the document stores and answers
/// with where it should point now, or `None` to leave it alone. What asks it is
/// `girsa_ref::RedirectTable::follow`, and this is the pen's half of that
/// errand: Girsa knows a mareh makom moved, and the document holding the old
/// name is over here.
///
/// # One scanner
///
/// [`cited_in`]'s own note says a second scanner over this markup would be a
/// second answer to *what does this document cite*, and that the two would
/// disagree the first time either grew an argument. Rewriting needs byte
/// offsets that `Cited` does not carry, and the resolution is this function
/// rather than a scanner in Ksav: the walk is written once, here, beside the
/// one that reads.
///
/// Only the value of a `מקור:` is touched. A `girsa:` ref sitting in the prose,
/// in a comment, or in somebody else's markup is not a citation this crate
/// stores and is not this function's to rewrite.
#[must_use]
pub fn retargeted(markup: &str, mut moved: impl FnMut(&str) -> Option<String>) -> String {
    let mut out = String::with_capacity(markup.len());
    // How much of `markup` is already in `out`. The offsets from `keys_in` are
    // into the whole document, so there is only the one of them now.
    let mut written = 0usize;
    for key in keys_in(markup) {
        let args = &markup[key.args_from..];
        let mut edits: Vec<(usize, usize, String)> = Vec::new();
        // The value's own offsets, with its Typst string escapes read back —
        // see [`cited_in`]: a ref read between the first two quote characters
        // is not the ref the writer wrote when one of them is an escape.
        if let Some((start, end, value)) = value_of(args, KEY) {
            if value.starts_with("girsa:") {
                if let Some(now) = moved(&value) {
                    edits.push((
                        key.args_from + start,
                        key.args_from + end,
                        // Escaped, because it is going into a Typst string and
                        // the replacement is a ref this function did not choose.
                        in_a_string(&now),
                    ));
                }
            }
        }
        // The sources the quoted unit cites are refs the document stores too,
        // and they move with the same re-segmentation. Leaving them behind sent
        // a retargeted citation to the old name in its own מצטט list.
        for (start, end, value) in quoted_tokens(args) {
            if let Some(now) = moved(&value) {
                edits.push((key.args_from + start, key.args_from + end, in_a_ref(&now)));
            }
        }
        edits.sort_by_key(|edit| edit.0);
        for (start, end, replacement) in edits {
            if start < written {
                continue;
            }
            out.push_str(&markup[written..start]);
            out.push_str(&replacement);
            written = end;
        }
    }
    out.push_str(&markup[written..]);
    out
}

/// `תווים: "4-19"` read back off the markup.
fn range_in(args: &str) -> Option<Range> {
    let value = arg_string(args, "תווים:")?;
    let (from, to) = value.split_once('-')?;
    Some(Range {
        from: from.trim().parse().ok()?,
        // Empty is *to the end*, which is a range and not a failure to write
        // one. `"4-"` and `"4-0"` are different documents.
        to: match to.trim() {
            "" => None,
            to => Some(to.parse().ok()?),
        },
    })
}

/// `מילים: "…"` read back off the markup.
fn words_in(args: &str) -> Option<String> {
    arg_string(args, "מילים:")
}

/// `מצטט: "…"` read back off the markup: the sources the unit cites.
///
/// #82: the list is split on unescaped whitespace over the raw string, so a
/// ref with a space in it (`girsa:foo bar/1:1`, written `girsa:foo\ bar/1:1`)
/// survives the round trip. Documents written before the escaping still split
/// at every space, exactly as they did.
fn quoted_in(args: &str) -> Vec<String> {
    quoted_tokens(args)
        .into_iter()
        .map(|(_, _, reference)| reference)
        .collect()
}

/// Where each ref in the `מצטט:` list sits in `args`, byte offsets into the
/// **raw** string (escapes still on) and the ref with them read back.
fn quoted_tokens(args: &str) -> Vec<(usize, usize, String)> {
    let Some((start, end, _)) = value_of(args, "מצטט:") else {
        return Vec::new();
    };
    let raw = &args[start..end];
    let mut out: Vec<(usize, usize, String)> = Vec::new();
    let mut token: String = Default::default();
    let mut token_start: Option<usize> = None;
    let mut at = 0usize;
    while at < raw.len() {
        let Some(c) = raw[at..].chars().next() else {
            break;
        };
        if c == '\\' {
            if token_start.is_none() {
                token_start = Some(at);
            }
            at += 1;
            if let Some(escaped) = raw[at..].chars().next() {
                token.push(match escaped {
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    other => other,
                });
                at += escaped.len_utf8();
            } else {
                token.push('\\');
            }
        } else if c.is_whitespace() {
            if let Some(from) = token_start.take() {
                if token.starts_with("girsa:") {
                    out.push((start + from, start + at, std::mem::take(&mut token)));
                } else {
                    token.clear();
                }
            }
            at += c.len_utf8();
        } else {
            if token_start.is_none() {
                token_start = Some(at);
            }
            token.push(c);
            at += c.len_utf8();
        }
    }
    if let Some(from) = token_start {
        if token.starts_with("girsa:") {
            out.push((start + from, start + raw.len(), token));
        }
    }
    out
}

/// The string value of `key:` in a call's arguments, with Typst string escapes
/// read back. Scanned outside string literals, so the words of one argument
/// cannot be mistaken for the next argument's key.
fn arg_string(args: &str, key: &str) -> Option<String> {
    value_of(args, key).map(|(_, _, value)| value)
}

/// Where the value of `key:` sits inside a call's arguments — the byte offsets
/// of its contents, quotes off — and what it says once its Typst string escapes
/// are read back.
///
/// Both halves, because the two readers of a citation need different ones:
/// [`cited_in`] wants the words, and [`retargeted`] has to splice the old ones
/// out of the document by offset. One scanner, so the two cannot disagree about
/// where a value begins — the disagreement that let a ref with an escape in it
/// be read as a shorter one.
fn value_of(args: &str, key: &str) -> Option<(usize, usize, String)> {
    let mut at = 0usize;
    let mut in_string = false;
    while at < args.len() {
        if !args.is_char_boundary(at) {
            at += 1;
            continue;
        }
        let Some(ch) = args[at..].chars().next() else {
            break;
        };
        if in_string {
            at += ch.len_utf8();
            if ch == '\\' {
                if let Some(next) = args.get(at..).and_then(|rest| rest.chars().next()) {
                    at += next.len_utf8();
                }
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        if ch == '"' {
            in_string = true;
            at += ch.len_utf8();
            continue;
        }
        if ch == '`' {
            if let Some(end) = raw_end(args, at) {
                at = end;
                continue;
            }
        }
        if ch == '/' {
            if let Some(end) = comment_end(args, at, false) {
                at = end;
                continue;
            }
        }
        if args[at..].starts_with(key) {
            let after_key = at + key.len();
            let trimmed = args[after_key..].trim_start();
            let indent = args[after_key..].len() - trimmed.len();
            if let Some(after) = trimmed.strip_prefix('"') {
                let start = after_key + indent + 1;
                let mut out = String::new();
                let mut chars = after.char_indices();
                while let Some((i, c)) = chars.next() {
                    match c {
                        '\\' => match chars.next() {
                            Some((_, 'n')) => out.push('\n'),
                            Some((_, 'r')) => out.push('\r'),
                            Some((_, 't')) => out.push('\t'),
                            Some((_, '\\')) => out.push('\\'),
                            Some((_, '"')) => out.push('"'),
                            Some((_, other)) => out.push(other),
                            None => out.push('\\'),
                        },
                        '"' => return Some((start, start + i, out)),
                        _ => out.push(c),
                    }
                }
                return None;
            }
        }
        at += ch.len_utf8();
    }
    None
}

/// Escaping for a Typst **string**, which is not the same as for markup.
///
/// A ref carries `:` and `/` and neither matters here; what would end the
/// string early is a quote mark, and what would eat the next character is a
/// backslash. Refs contain neither today — and "today" is not a thing to rely
/// on when the alternative is two lines.
fn in_a_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

/// `#מקור_חי(מקור: "girsa:…")[…]` — a citation in the flow of the prose that
/// keeps its ref.
///
/// What linkify writes (spec.md §10.5): the words are printed exactly as they
/// were written and the ref rides underneath, so the citation counts in the
/// mareh mekomos and — because Ksav renders it as a `link` — **opens the page
/// it names when it is clicked in a compiled PDF** (§10.6).
#[must_use]
pub fn live_citation(citation: &str, reference: &str) -> String {
    format!(
        "#מקור_חי(מקור: \"{}\")[{}]",
        in_a_string(reference),
        escape(citation)
    )
}

/// `#מקור[…]` — the citation inline, in small grey type.
#[must_use]
pub fn inline_citation(citation: &str) -> String {
    format!("#מקור[{}]", escape(citation))
}

/// `#הערת_עורך[…]` — a note *about* the text.
#[must_use]
pub fn editor_note(note: &str) -> String {
    format!("#הערת_עורך[{}]", escape(note))
}

/// `#כותרת1[…]` … `#כותרת6[…]`.
#[must_use]
pub fn heading(level: u8, text: &str) -> String {
    format!("#כותרת{}[{}]\n", level.clamp(1, 6), escape(text))
}

/// The words of a Ksav document, with the commands taken off.
///
/// # What this is and is not
///
/// It is a **reading**, not an evaluation: Typst is the only thing that can
/// say what a document *renders* as, and running the compiler to put a
/// paragraph on a shelf would put the whole engine inside the library.
///
/// This is [`read`] rendered flat, and is deliberately not a second parser.
/// The one it replaced took the command names and their arguments off and kept
/// what was between the brackets, which lost a document's lists and tables
/// **entirely** — they live in the arguments — and spliced its footnotes into
/// the middle of the sentences that carried them. See [`read`] for the
/// measurements.
///
/// The file stays the truth, as everywhere else here. This is what a reader
/// sees; the `.ksav` beside it is the document.
#[must_use]
pub fn to_text(markup: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    for block in read(markup) {
        match block {
            Block::Heading { text, .. } | Block::Paragraph(text) | Block::Quote(text) => {
                out.push(text);
            }
            Block::Item { ordinal, text, .. } => out.push(match ordinal {
                Some(n) => format!("{n}. {text}"),
                None => text,
            }),
            // Tab-separated, which is what a cell boundary is in every plain
            // rendering of a table and what a reader can still see columns in.
            Block::Row { cells, .. } => out.push(cells.join("	")),
            Block::Note { marker, text, .. } => out.push(format!("{marker}. {text}")),
        }
    }
    out.join(
        "
",
    )
}

/// Every ref the document stores.
///
/// The other half of `מקור:` (see [`mekor`]): because the refs are *in* the
/// document, "where did I use this?" is a scan rather than a guess, and a
/// mareh mekomos is a sort and a print (spec.md §10.4).
#[must_use]
pub fn refs_in(markup: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for cited in cited_in(markup) {
        if !out.contains(&cited.reference) {
            out.push(cited.reference);
        }
    }
    out
}

/// Every character Typst reads as markup inside a `[…]` body.
///
/// Public so it can be *checked*. The same list exists in Ksav — in
/// `engine/src/escape.rs`, which owns it, because the escaper is needed in
/// Ksav's browser build and this crate is a native-only dependency there — and
/// in the editor's TypeScript, which had **five** of the ten. Both write
/// `#מראה_מקום(מקור: …)[…]` out of the same Girsa `display` string, so the five
/// missing ones (`*` strong, `_` emph, `<`/`>` a label, `@` a ref, all of which
/// occur in Sefaria titles) were the difference between one door and the other.
///
/// Ksav's `engine/tests/from_girsa.rs` holds the two lists together. That is the
/// direction that can be run: Ksav compiles this crate, and this crate cannot
/// compile Ksav.
pub const MARKUP: &[char] = &['#', '[', ']', '\\', '$', '*', '_', '<', '>', '@'];

/// Every character Typst reads as markup **only at the start of a line**.
///
/// [`MARKUP`] is the list of characters that are special wherever they appear.
/// These four are special only in the first column, and they are the other half
/// of the same job, because [`quote_block`] embeds corpus text into `#ציטוט[…]`
/// **verbatim, newlines and all**. A quoted line beginning with one of them
/// stops being a line of the quote and becomes a heading, a list item or a term
/// — which changes the *structure* of the reader's document rather than its
/// content, and is exactly the failure the escaper exists to prevent.
///
/// `=` is a heading, `-` a list item, `+` an enum item, `/` a term list. Typst
/// wants whitespace after each of them and this escapes them regardless: a
/// backslash before a character Typst does not read specially yields that
/// character, so over-escaping costs nothing and under-escaping mangles a
/// document.
///
/// Not on this list, and handled separately in [`escape`]: a leading run of
/// digits followed by `.`, which is Typst's other enum syntax. A digit cannot
/// carry a backslash — `\1` is not an escape Typst knows — so it is the dot
/// that takes it, which is the spelling Typst's own documentation gives.
pub const LINE_STARTS: &[char] = &['=', '-', '+', '/'];

/// Escape the characters Typst reads as markup.
///
/// See the module note: an unclosed `[` from an unescaped quote is reported at
/// end of file, nowhere near the quote that caused it.
///
/// Two lists, because Typst has two kinds of special character: [`MARKUP`],
/// which is special anywhere, and [`LINE_STARTS`], which is special in the
/// first column. Corpus text arrives here with its newlines in it — see
/// [`quote_block`] — so both kinds are reachable from one quoted passage.
#[must_use]
pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    // Where we are in the line. `at_line_start` stays true through spaces and
    // tabs, because Typst reads an *indented* list item as a list item.
    // `digits` counts the leading digits on this line, which is how the `.`
    // that would close an enum marker is told from every other dot.
    let mut at_line_start = true;
    let mut digits = 0usize;
    let mut chars = s.chars().peekable();
    let mut previous = None;
    while let Some(c) = chars.next() {
        let mut escaped = false;
        let opens_comment = c == '/'
            && (matches!(chars.peek(), Some('/' | '*')) || matches!(previous, Some('/' | '*')));
        previous = Some(c);
        match c {
            '\n' => {
                at_line_start = true;
                digits = 0;
            }
            ' ' | '\t' if at_line_start => {}
            _ => {
                if at_line_start && LINE_STARTS.contains(&c) {
                    out.push('\\');
                    escaped = true;
                }
                if c.is_ascii_digit() && (at_line_start || digits > 0) {
                    digits += 1;
                } else {
                    if c == '.' && digits > 0 {
                        out.push('\\');
                        escaped = true;
                    }
                    digits = 0;
                }
                at_line_start = false;
            }
        }
        // `//` and `/*` open comments anywhere in a content body, and a
        // backtick opens raw text. Left unescaped they silently eat the words
        // after them — including the closing bracket — rather than rendering.
        // A slash on its own is ordinary text.
        if !escaped && (MARKUP.contains(&c) || c == '`' || opens_comment) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use girsa_source::Ref;

    fn packet() -> SourcePacket {
        let r: girsa_source::Ref = "girsa:shulchan-arukh/orach-chayim/1:1"
            .parse()
            .expect("the ref parses");
        SourcePacket::new(
            &r,
            "שו\"ע או\"ח סימן א' סעיף א'",
            "יתגבר כארי לעמוד בבוקר לעבודת בוראו",
        )
    }

    #[test]
    fn a_whole_seif_says_nothing_about_characters() {
        // Every document written before this argument existed says exactly
        // this, which is why they are all still right.
        let markup = mekor("שו\"ע", Some("girsa:shulchan-arukh/orach-chayim/1:1"), None);
        assert!(!markup.contains("תווים"));
        assert_eq!(
            markup,
            mekor(
                "שו\"ע",
                Some("girsa:shulchan-arukh/orach-chayim/1:1"),
                Some(Range::all())
            )
        );
    }

    #[test]
    fn half_a_seif_says_which_half_and_can_be_read_back() {
        let markup = mekor(
            "שו\"ע",
            Some("girsa:shulchan-arukh/orach-chayim/1:1"),
            Some(Range {
                from: 4,
                to: Some(19),
            }),
        );
        assert!(markup.contains("תווים: \"4-19\""));
        let cited = cited_in(&markup);
        assert_eq!(cited.len(), 1);
        assert_eq!(
            cited[0].range,
            Some(Range {
                from: 4,
                to: Some(19)
            })
        );
    }

    #[test]
    fn a_document_written_before_the_words_were_recorded_still_reads_its_range() {
        // A `#מראה_מקום` with `תווים:` and no `מילים:` is what every document
        // written between the two fields holds, and it is still a citation.
        // The words are `None` — *nobody recorded them* — and a refresh has to
        // say so rather than pretend the range was checked.
        let markup = mekor(
            "שו\"ע",
            Some("girsa:shulchan-arukh/orach-chayim/1:1"),
            Some(Range {
                from: 4,
                to: Some(19),
            }),
        );
        let cited = cited_in(&markup);
        assert_eq!(cited.len(), 1, "{markup}");
        assert_eq!(
            cited[0].range,
            Some(Range {
                from: 4,
                to: Some(19)
            })
        );
        assert_eq!(cited[0].was, None);
    }

    #[test]
    fn the_words_a_range_named_are_written_beside_it_and_read_back() {
        let words = "כארי \"לעמוד\"\nבבוקר";
        let markup = mekor_with_words(
            "שו\"ע",
            Some("girsa:shulchan-arukh/orach-chayim/1:1"),
            Some(Range {
                from: 4,
                to: Some(19),
            }),
            Some(words),
        );
        assert!(markup.contains("מילים:"), "{markup}");
        let cited = cited_in(&markup);
        assert_eq!(cited.len(), 1);
        assert_eq!(cited[0].was.as_deref(), Some(words));
        assert_eq!(
            cited[0].range,
            Some(Range {
                from: 4,
                to: Some(19)
            })
        );
    }

    #[test]
    fn a_whole_place_citation_carries_no_words_argument() {
        let markup = mekor_with_words(
            "שו\"ע",
            Some("girsa:shulchan-arukh/orach-chayim/1:1"),
            Some(Range::all()),
            Some("כארי"),
        );
        assert!(!markup.contains("מילים"), "{markup}");
        assert!(!markup.contains("תווים"), "{markup}");
    }

    #[test]
    fn to_the_end_is_a_range_and_not_a_missing_one() {
        // `"4-"` and `"4-0"` are different documents, and reading the first as
        // the second would quote nothing at all.
        let markup = mekor(
            "שו\"ע",
            Some("girsa:shulchan-arukh/orach-chayim/1:1"),
            Some(Range { from: 4, to: None }),
        );
        assert!(markup.contains("תווים: \"4-\""));
        assert_eq!(
            cited_in(&markup)[0].range,
            Some(Range { from: 4, to: None })
        );
    }

    #[test]
    fn one_citation_s_characters_are_not_the_next_one_s() {
        let document = format!(
            "{}\nוכן\n{}\n",
            mekor(
                "א'",
                Some("girsa:shulchan-arukh/orach-chayim/1:1"),
                Some(Range {
                    from: 0,
                    to: Some(10)
                })
            ),
            mekor("ב'", Some("girsa:shulchan-arukh/orach-chayim/1:2"), None),
        );
        let cited = cited_in(&document);
        assert_eq!(cited.len(), 2);
        assert_eq!(
            cited[0].range,
            Some(Range {
                from: 0,
                to: Some(10)
            })
        );
        assert_eq!(
            cited[1].range, None,
            "the second one quotes the whole se'if"
        );
    }

    #[test]
    fn the_range_travels_from_the_packet_into_the_document() {
        let mut packet = packet();
        packet.range = Some(Range {
            from: 0,
            to: Some(10),
        });
        packet.was = Some("יתגבר כארי".into());
        let markup = to_ksav(&packet, CitationPlacement::Mekor);
        assert_eq!(
            cited_in(&markup)[0].range,
            Some(Range {
                from: 0,
                to: Some(10)
            })
        );
        assert_eq!(cited_in(&markup)[0].was.as_deref(), Some("יתגבר כארי"));
    }

    #[test]
    fn the_ranges_do_not_change_which_refs_a_document_cites() {
        // `refs_in` is `cited_in` with the ranges dropped. The same sefer
        // quoted twice at two different ranges is one entry in a mareh
        // mekomos, because it is one place.
        let document = format!(
            "{}\n{}\n",
            mekor(
                "א'",
                Some("girsa:shulchan-arukh/orach-chayim/1:1"),
                Some(Range {
                    from: 0,
                    to: Some(4)
                })
            ),
            mekor("א'", Some("girsa:shulchan-arukh/orach-chayim/1:1"), None),
        );
        assert_eq!(
            refs_in(&document),
            ["girsa:shulchan-arukh/orach-chayim/1:1"]
        );
        assert_eq!(cited_in(&document).len(), 2);
    }

    #[test]
    fn a_source_becomes_a_quote_with_a_mekor() {
        let markup = to_ksav(&packet(), CitationPlacement::Mekor);
        assert!(markup.contains("#ציטוט["));
        assert!(markup.contains("#מראה_מקום("));
        assert!(markup.contains("יתגבר כארי"));
    }

    #[test]
    fn the_document_keeps_the_place_and_not_only_the_printed_string() {
        // spec.md §10.2, and for three work orders this was quietly false:
        // the markup carried `#מראה_מקום[שו"ע או"ח סימן א' סעיף א']` and the
        // ref went nowhere. A document like that cannot be re-styled, cannot
        // have its quotes regenerated, and cannot answer *where did I use
        // this* — every one of which the spec promises.
        let markup = to_ksav(&packet(), CitationPlacement::Mekor);
        assert!(
            markup.contains("מקור: \"girsa:shulchan-arukh/orach-chayim/1:1\""),
            "{markup}"
        );
    }

    #[test]
    fn an_inline_citation_still_keeps_the_place_it_quoted() {
        // `#מקור[…]` kept only the printed display, so an inline quote was a
        // string with no ref behind it — it could not be regenerated,
        // re-styled or found by `refs_in`. The inline form is the live one,
        // which prints the same words and keeps the ref underneath.
        let markup = to_ksav(&packet(), CitationPlacement::Inline);
        assert!(markup.contains("#מקור_חי("), "{markup}");
        assert!(
            markup.contains("girsa:shulchan-arukh/orach-chayim/1:1"),
            "{markup}"
        );
        assert_eq!(refs_in(&markup), ["girsa:shulchan-arukh/orach-chayim/1:1"]);
        assert_eq!(cited_in(&markup).len(), 1, "{markup}");
    }

    #[test]
    fn a_source_with_no_words_arrives_as_a_mareh_makom_and_not_as_an_empty_quote() {
        // A page of a scan (W25). The daf is citable the moment somebody says
        // which page it is on, and there is nothing to quote until the scan has
        // been OCR'd — so what is sent is a mekor, and `#ציטוט[]` in the middle
        // of somebody's chaburah reads as a paste that failed.
        let r: Ref = "girsa:bavli/berakhot/2a".parse().expect("the ref parses");
        let page = SourcePacket::new(&r, "ברכות ב.", "");
        for placement in [CitationPlacement::Mekor, CitationPlacement::Inline] {
            let markup = to_ksav(&page, placement);
            assert!(!markup.contains("#ציטוט"), "{markup}");
            assert!(markup.contains("#מראה_מקום("), "{markup}");
            assert!(markup.contains("girsa:bavli/berakhot/2a"), "{markup}");
        }
        // And a quote that has words still has both halves.
        assert!(to_ksav(&packet(), CitationPlacement::Mekor).contains("#ציטוט["));
    }

    #[test]
    fn named_arguments_before_the_ref_do_not_hide_the_range_or_words() {
        // Named arguments may be written in any order. Scanning only after the
        // ref found no `תווים:`/`מילים:` when they came before it, so a quoted
        // half-se'if read back as a whole-place citation.
        let markup = concat!(
            "#מראה_מקום(מילים: \"כארי\", תווים: \"4-8\", ",
            "מקור: \"girsa:shulchan-arukh/orach-chayim/1:1\")[שו\"ע]"
        );
        let cited = cited_in(markup);
        assert_eq!(cited.len(), 1, "{markup}");
        assert_eq!(
            cited[0].range,
            Some(Range {
                from: 4,
                to: Some(8)
            })
        );
        assert_eq!(cited[0].was.as_deref(), Some("כארי"));
    }

    #[test]
    fn a_citation_with_no_ref_behind_it_still_prints() {
        // Linkified prose and a citation typed by hand have no ref until
        // somebody resolves one. The command takes both shapes rather than
        // making the caller invent a ref to satisfy it.
        assert_eq!(
            mekor("שו\"ע או\"ח א' א'", None, None),
            "#מראה_מקום[שו\"ע או\"ח א' א']"
        );
    }

    #[test]
    fn a_quote_carrying_typst_markup_does_not_open_a_block_that_never_closes() {
        // Real seforim contain `[`, `#` and `*`. Unescaped, the error lands at
        // end of file with the preview blank.
        let mut p = packet();
        p.text = "וכתב [הרמב\"ם] #ד' *כאן* עיין _שם_".into();
        let markup = to_ksav(&p, CitationPlacement::Mekor);
        assert!(markup.contains("\\[הרמב"));
        assert!(markup.contains("\\#ד'"));
        // The property, rather than a count of characters: every bracket Typst
        // *reads* is matched. A count would pass while the escaped ones were
        // doing the balancing, which is the bug this guards against.
        assert_eq!(open_blocks(&markup), 0, "{markup}");
    }

    /// How many content blocks are still open — counting only the brackets
    /// Typst reads, which is to say the unescaped ones.
    fn open_blocks(markup: &str) -> i32 {
        let mut depth = 0;
        let mut escaped = false;
        for c in markup.chars() {
            if escaped {
                escaped = false;
                continue;
            }
            match c {
                '\\' => escaped = true,
                '[' => depth += 1,
                ']' => depth -= 1,
                _ => {}
            }
        }
        depth
    }

    #[test]
    fn a_note_is_a_comment_about_the_text_and_not_part_of_the_quote() {
        let mut p = packet();
        p.note = Some("צריך עיון".into());
        let markup = to_ksav(&p, CitationPlacement::Mekor);
        assert!(markup.contains("#הערת_עורך[צריך עיון]"));
        // Inside the quote block it is not.
        let quote = markup.split("#מראה_מקום").next().unwrap_or_default();
        assert!(!quote.contains("צריך עיון"));
    }

    #[test]
    fn a_linkified_citation_prints_the_same_words_and_keeps_the_place() {
        let markup = live_citation(
            "שו\"ע או\"ח סימן א' סעיף ג'",
            "girsa:shulchan-arukh/orach-chayim/1:3",
        );
        assert!(markup.contains("שו\"ע או\"ח סימן א' סעיף ג'"), "{markup}");
        assert_eq!(refs_in(&markup), ["girsa:shulchan-arukh/orach-chayim/1:3"]);
        // And it reads back as the words, with nothing of the markup in them.
        assert_eq!(to_text(&markup).trim(), "שו\"ע או\"ח סימן א' סעיף ג'");
    }

    #[test]
    fn a_document_reads_back_as_the_words_somebody_wrote() {
        // A real document: a heading, a quote with its mekor, and a line of
        // the writer's own with an escaped `#` in it — which is a numeral sign
        // in Hebrew and turns up constantly.
        let markup = r#"#כותרת1[השכמת הבוקר]
#ציטוט[ראוי לכל ירא שמים]#מראה_מקום(מקור: "girsa:x/1:3")[שו"ע א' ג']

וצריך עיון על מה שכתב \#ד'.
"#;
        let text = to_text(markup);
        assert!(text.contains("השכמת הבוקר"), "{text}");
        assert!(text.contains("ראוי לכל ירא שמים"), "{text}");
        assert!(text.contains("וצריך עיון על מה שכתב #ד'."), "{text}");
        // The command names and their arguments are not words anybody wrote.
        assert!(!text.contains("כותרת1"), "{text}");
        assert!(!text.contains("girsa:x/1:3"), "{text}");
        assert!(!text.contains('#') || text.contains("#ד'"), "{text}");
    }

    #[test]
    fn the_refs_a_document_stores_can_be_read_back_out_of_it() {
        // *Where did I use this?* is a scan, because the refs are in the
        // document rather than only in the printed string.
        let markup = to_ksav(&packet(), CitationPlacement::Mekor).repeat(2)
            + "#מראה_מקום(מקור: \"girsa:bavli/berakhot/2a:1\")[ברכות ב.]";
        assert_eq!(
            refs_in(&markup),
            [
                "girsa:shulchan-arukh/orach-chayim/1:1",
                "girsa:bavli/berakhot/2a:1"
            ]
        );
        assert!(refs_in("prose with no citations at all").is_empty());
    }

    #[test]
    fn a_heading_is_a_ksav_heading_and_the_level_is_one_that_exists() {
        assert_eq!(heading(2, "סוגיא"), "#כותרת2[סוגיא]\n");
        assert_eq!(heading(9, "סוגיא"), "#כותרת6[סוגיא]\n");
        assert_eq!(heading(0, "סוגיא"), "#כותרת1[סוגיא]\n");
    }
}

#[cfg(test)]
mod retargeting {
    // A panic in a test is a failure report. The workspace bans these in
    // library code, where a panic would take the reader's window with it.
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn a_citation_that_moved_is_rewritten_and_nothing_else_is() {
        let markup = concat!(
            "כתב #מקור(מקור: \"girsa:shulchan-arukh/orach-chayim/1:3\", תווים: \"0-12\")[דברים]\n",
            "ועוד #מקור(מקור: \"girsa:bavli/berakhot/2a:1\")[דברים אחרים]\n",
            "וכאן girsa:shulchan-arukh/orach-chayim/1:3 בגוף הטקסט, שאינו ציטוט.\n",
        );
        let after = retargeted(markup, |old| {
            (old == "girsa:shulchan-arukh/orach-chayim/1:3")
                .then(|| "girsa:shulchan-arukh/orach-chayim/1:4".to_string())
        });

        assert!(after.contains("מקור: \"girsa:shulchan-arukh/orach-chayim/1:4\""));
        assert!(
            after.contains("girsa:shulchan-arukh/orach-chayim/1:3 בגוף הטקסט"),
            "a ref in the prose is not a citation: {after}"
        );
        assert!(
            after.contains("girsa:bavli/berakhot/2a:1"),
            "a citation nobody moved is untouched: {after}"
        );
        assert!(
            after.contains("תווים: \"0-12\""),
            "the range is not ours to move"
        );

        // And the scanner still reads what it wrote, which is the property that
        // makes rewriting safe at all.
        let cited = cited_in(&after);
        assert_eq!(cited.len(), 2);
        assert_eq!(cited[0].reference, "girsa:shulchan-arukh/orach-chayim/1:4");
        assert_eq!(cited[1].reference, "girsa:bavli/berakhot/2a:1");
    }

    /// A ref the writer had to escape is read back as itself, and not as the
    /// escaped spelling of itself.
    ///
    /// `in_a_string` is the writer: a ref goes into a Typst string, so a `\`
    /// is doubled and a `"` is backslashed. The reader between the first two
    /// quote characters does not undo that, so a work whose slug carries either
    /// character was stored as a *different* work — and nothing complained,
    /// because the mangled string is a well-formed ref too. The document then
    /// asked Girsa for a place that is not the one the reader was reading, and
    /// the mareh mekomos printed it.
    ///
    /// `Ref::from_str` accepts both characters (`is_well_formed` is true for
    /// them), so this is a shape the packet can really carry — a reader's own
    /// sefer named with a gershayim in it is enough.
    #[test]
    fn a_ref_with_an_escape_in_it_is_read_back_as_the_ref_that_was_written() {
        for reference in [r#"girsa:foo\bar/1:1"#, r#"girsa:foo"bar/1:1"#] {
            let parsed: girsa_source::Ref = reference.parse().expect("a ref");
            assert!(parsed.is_well_formed(), "{reference}");
            let mut sent = SourcePacket::new(&parsed, "ד", "words");
            sent.reference = parsed.to_string();
            let markup = to_ksav(&sent, CitationPlacement::Mekor);

            let cited = cited_in(&markup);
            assert_eq!(cited.len(), 1, "{markup}");
            assert_eq!(cited[0].reference, reference, "{markup}");
            assert_eq!(
                cited[0].reference.parse::<girsa_source::Ref>().ok(),
                Some(parsed),
                "the document must cite the work Girsa sent, not another one"
            );

            // And the rewriter splices the same span the reader read, so a
            // move lands in the whole of the old ref and nowhere else.
            let after = retargeted(&markup, |_| Some("girsa:bavli/berakhot/2a:2".into()));
            assert_eq!(cited_in(&after)[0].reference, "girsa:bavli/berakhot/2a:2");
            assert!(
                !after.contains("foo"),
                "the old ref was left behind: {after}"
            );
        }
    }

    /// The ref a move writes back into the document is escaped like the ref it
    /// replaces. A replacement chosen by the redirect table is still a ref this
    /// function did not type, and one holding a `"` closed the string early.
    #[test]
    fn a_moved_ref_is_written_escaped_and_reads_back_whole() {
        let markup = mekor("מקור", Some("girsa:bavli/berakhot/2a:1"), None);
        let after = retargeted(&markup, |_| Some(r#"girsa:foo"bar/1:1"#.to_string()));
        let cited = cited_in(&after);
        assert_eq!(cited.len(), 1, "{after}");
        assert_eq!(cited[0].reference, r#"girsa:foo"bar/1:1"#);
    }

    #[test]
    fn a_moved_source_inside_the_quoted_list_is_retargeted_too() {
        // The sources the quoted unit cites are refs stored in the document,
        // so a re-segmentation that moved one had to move it here as well —
        // leaving it behind sent the citation to the old name.
        let markup = mekor_with_sources(
            "מקור",
            Some("girsa:bavli/berakhot/2a:1"),
            None,
            None,
            &[
                "girsa:foo bar/1:1".to_string(),
                "girsa:shulchan-arukh/orach-chayim/1:3".to_string(),
            ],
        );
        let after = retargeted(&markup, |old| match old {
            "girsa:foo bar/1:1" => Some("girsa:foo bar/1:2".into()),
            "girsa:shulchan-arukh/orach-chayim/1:3" => {
                Some("girsa:shulchan-arukh/orach-chayim/1:4".into())
            }
            _ => None,
        });
        let cited = cited_in(&after);
        assert_eq!(cited.len(), 1, "{after}");
        assert_eq!(cited[0].reference, "girsa:bavli/berakhot/2a:1");
        assert_eq!(
            cited[0].quoted,
            [
                "girsa:foo bar/1:2".to_string(),
                "girsa:shulchan-arukh/orach-chayim/1:4".to_string()
            ],
            "{after}"
        );
    }

    #[test]
    fn moving_nothing_returns_the_document_byte_for_byte() {
        // The ordinary case — a refresh where nothing was re-segmented — must
        // not touch the file. A rewriter that normalised whitespace or quoting
        // on the way through would dirty every document it looked at.
        let markup = "#מקור(מקור: \"girsa:bavli/berakhot/2a:1\")[מאימתי]";
        assert_eq!(retargeted(markup, |_| None), markup);
        assert_eq!(retargeted("", |_| None), "");
        assert_eq!(retargeted("שום ציטוט כאן", |_| None), "שום ציטוט כאן");
    }

    #[test]
    fn the_same_place_cited_twice_moves_twice() {
        // Two citations of one se'if are two citations, and a rewriter that
        // stopped at the first would leave the document half-updated — which is
        // worse than not offering, because it looks done.
        let markup = concat!(
            "#מקור(מקור: \"girsa:bavli/berakhot/2a:1\")[א]\n",
            "#מקור(מקור: \"girsa:bavli/berakhot/2a:1\")[ב]\n",
        );
        let after = retargeted(markup, |_| Some("girsa:bavli/berakhot/2a:2".to_string()));
        assert_eq!(after.matches("2a:2").count(), 2, "{after}");
        assert!(!after.contains("2a:1"), "{after}");
    }

    #[test]
    fn a_citation_inside_a_comment_is_not_a_citation() {
        // A comment is not markup, and the module contract says a ref in a
        // comment is not this function's to rewrite. A citation-looking call
        // kept in a comment for the writer's own reference was counted as a
        // citation the document stores — and then rewritten — so `cited_in`
        // disagreed with the document and `retargeted` edited a note nobody
        // had written as a citation.
        for comment in [
            "// #מקור(מקור: \"girsa:bavli/berakhot/2a:1\")[א]\n",
            "/* #מקור(מקור: \"girsa:bavli/berakhot/2a:1\")[א] */\n",
            "/* outer /* inner #מקור(מקור: \"girsa:bavli/berakhot/2a:1\")[א] */ still */\n",
        ] {
            let document = format!("{comment}טקסט");
            assert!(cited_in(&document).is_empty(), "{document:?}");
            assert_eq!(
                retargeted(&document, |_| Some("girsa:bavli/berakhot/9a:9".into())),
                document,
                "a comment was rewritten: {document:?}"
            );
        }
        // And a real citation on the same document is still read and rewritten.
        let document = format!(
            "// #מקור(מקור: \"girsa:bavli/berakhot/2a:1\")[הערה]\n{}",
            mekor("ברכות ב.", Some("girsa:bavli/berakhot/2a:1"), None)
        );
        assert_eq!(cited_in(&document).len(), 1, "{document}");
        let after = retargeted(&document, |_| Some("girsa:bavli/berakhot/2a:2".into()));
        assert_eq!(cited_in(&after)[0].reference, "girsa:bavli/berakhot/2a:2");
        assert!(
            after.contains("// #מקור(מקור: \"girsa:bavli/berakhot/2a:1\")[הערה]"),
            "the comment changed: {after}"
        );
    }

    #[test]
    fn urls_strings_raws_and_escapes_are_not_comments() {
        // A markup URL is a link, not the start of a comment: a citation after
        // it on the same line is still read and rewritten.
        let citation = mekor("ברכות ב.", Some("girsa:bavli/berakhot/2a:1"), None);
        for link in ["https://example.org/a", "http://example.org/b"] {
            let document = format!("ראה {link} {citation}");
            assert_eq!(cited_in(&document).len(), 1, "{document}");
            let after = retargeted(&document, |_| Some("girsa:bavli/berakhot/2a:2".into()));
            assert_eq!(cited_in(&after)[0].reference, "girsa:bavli/berakhot/2a:2");
            assert!(after.contains(link), "the link changed: {after}");
        }
        // Inside a code string `//` is text, not a comment, so the citation
        // that follows on the same line is still seen.
        let document = format!("#קישור(\"https://example.org\")[א] {citation}");
        assert_eq!(cited_in(&document).len(), 1, "{document}");
        // Inside a raw block `//` is text too.
        let document = format!("טקסט `// לא הערה` {citation}");
        assert_eq!(cited_in(&document).len(), 1, "{document}");
        // An escaped `\/\/` in markup is two slashes of prose, not a comment.
        let document = format!("א \\/\\/ ב {citation}");
        assert_eq!(cited_in(&document).len(), 1, "{document}");
        // A real comment still hides the citation that follows it on its line.
        let document = format!("// {citation}\n{citation}");
        assert_eq!(cited_in(&document).len(), 1, "{document}");
    }

    #[test]
    fn a_retargeted_round_trip_with_urls_strings_and_comments_is_byte_identical() {
        let citation = mekor("ברכות ב.", Some("girsa:bavli/berakhot/2a:1"), None);
        let document = format!(
            concat!(
                "ראה https://example.org/a #קישור(\"http://example.org/b\")[קישור]\n",
                "// {c}\n",
                "א \\/\\/ ב `https://example.org/c // טקסט`\n",
                "{c}\n",
            ),
            c = citation
        );
        assert_eq!(retargeted(&document, |_| None), document);
        let moved = retargeted(&document, |_| Some("girsa:bavli/berakhot/2a:2".into()));
        let old = format!("\n{citation}");
        let new = format!(
            "\n{}",
            mekor("ברכות ב.", Some("girsa:bavli/berakhot/2a:2"), None)
        );
        assert_eq!(moved, document.replace(&old, &new));
        assert!(
            moved.contains(&format!("// {citation}")),
            "the comment changed: {moved}"
        );
        assert_eq!(cited_in(&moved).len(), 1);
    }

    #[test]
    fn a_quoted_line_that_starts_with_a_list_marker_stays_a_line_of_the_quote() {
        // Corpus text arrives with its newlines in it and goes into
        // `#ציטוט[…]` verbatim. Before `LINE_STARTS`, a passage whose
        // second line opened with `-` turned that line into a list item: the
        // structure of somebody's document changed, which is the failure the
        // escaper exists to prevent.
        for marker in ["=", "-", "+", "/"] {
            let text = format!(
                "אחד
{marker} שניים"
            );
            let out = quote_block(&text);
            assert!(
                out.contains(&format!("\\{marker} ")),
                "{marker} at a line start is escaped: {out}"
            );
        }
    }

    #[test]
    fn an_indented_marker_is_still_a_marker() {
        // Typst reads an indented list item as a list item, so the escaper
        // cannot stop looking at the first space.
        let out = escape(
            "אחד
   - שניים",
        );
        assert!(out.contains(r"   \- "), "{out}");
    }

    #[test]
    fn comment_openers_and_backticks_in_a_quote_are_escaped() {
        // Typst reads `//` and `/*` as comments anywhere in a content body and
        // a backtick as the start of raw text. Unescaped, each eats the words
        // after it — including the quote's own closing bracket.
        let out = escape("ראה // כאן /* גם כאן */ `ועוד`");
        let mut escaped = false;
        for c in out.chars() {
            if escaped {
                escaped = false;
                continue;
            }
            if c == '\\' {
                escaped = true;
                continue;
            }
            assert!(c != '/' && c != '`', "unescaped {c:?} in {out}");
        }
        assert!(out.contains("\\/\\/"));
        assert!(out.contains("\\`"));
    }

    #[test]
    fn a_number_that_opens_a_line_does_not_open_a_list() {
        // `1.` is Typst's other enum syntax. A digit cannot carry a backslash,
        // so the dot takes it.
        let out = escape("12. דבר");
        assert!(out.starts_with(r"12\. "), "{out}");
        // And a dot that is not closing a leading number is left alone, which
        // is every other dot in every sefer.
        let out = escape("דבר. ועוד 12.5");
        assert!(!out.contains(r"\."), "{out}");
    }

    #[test]
    fn a_citation_printed_inside_a_quote_is_words_and_not_a_citation() {
        // A sefer that discusses Girsa citations, or a document quoting another
        // document, prints these five characters as prose. Counting them made
        // `cited_in` disagree with the document and made `retargeted` rewrite
        // somebody's words.
        let markup = quote_block("כותבים מקור: \"girsa:bavli/berakhot/2a:1\" וזהו הכלל");
        assert!(cited_in(&markup).is_empty(), "{markup}");
        assert_eq!(
            retargeted(&markup, |_| Some("girsa:bavli/berakhot/99a:9".into())),
            markup,
            "somebody else's words are not this function's to rewrite"
        );
    }

    #[test]
    fn a_gershayim_in_a_quote_does_not_hide_the_citation_after_it() {
        // A double quote in a content body is an ordinary character in Typst —
        // it is the gershayim of שו"ע — and it must not be read as opening a
        // string literal that swallows the citation after it.
        let document = format!(
            "{}\n{}\n",
            quote_block("וכתב בשו\"ע כך"),
            mekor(
                "שו\"ע א' א'",
                Some("girsa:shulchan-arukh/orach-chayim/1:1"),
                None
            )
        );
        assert_eq!(cited_in(&document).len(), 1, "{document}");
        assert_eq!(
            refs_in(&document),
            ["girsa:shulchan-arukh/orach-chayim/1:1"]
        );
    }

    #[test]
    fn a_printed_display_with_a_gershayim_does_not_hide_the_next_citation() {
        // The same defect one step earlier: the display of the first citation
        // ends in a content body, and a quote there is prose too.
        let document = format!(
            "{}\n{}\n",
            mekor(
                "שו\"ע א' א'",
                Some("girsa:shulchan-arukh/orach-chayim/1:1"),
                None
            ),
            mekor("ברכות ב'.", Some("girsa:bavli/berakhot/2a:1"), None)
        );
        assert_eq!(cited_in(&document).len(), 2, "{document}");
        assert_eq!(
            refs_in(&document),
            [
                "girsa:shulchan-arukh/orach-chayim/1:1",
                "girsa:bavli/berakhot/2a:1"
            ]
        );
    }

    #[test]
    fn a_citation_inside_a_footnote_is_still_a_citation() {
        // The test is the parenthesis and not the bracket, because a citation
        // written inside a note is a real citation at bracket depth one.
        let inner = mekor("שו\"ע", Some("girsa:bavli/berakhot/2a:1"), None);
        let markup = format!("#הערה[וראה {inner}]");
        assert_eq!(cited_in(&markup).len(), 1, "{markup}");
    }

    #[test]
    fn the_sources_a_quoted_unit_cites_travel_on_its_citation() {
        // #45: a commentary's packet carries its anchor and what it cites.
        let r: girsa_source::Ref = "girsa:shulchan-arukh/orach-chayim/1:1"
            .parse()
            .expect("the ref parses");
        let plain = SourcePacket::new(&r, "שו\"ע או\"ח סימן א' סעיף א'", "יתגבר כארי");
        let mut one = plain.clone();
        one.quoted = vec![
            "girsa:bavli/berakhot/2a:1".to_string(),
            "girsa:shulchan-arukh/orach-chayim/1:3".to_string(),
        ];
        let document = to_ksav(&one, CitationPlacement::Mekor);
        assert!(document.contains("מצטט:"), "{document}");
        let read = cited_in(&document);
        assert_eq!(read.len(), 1, "{document}");
        assert_eq!(read[0].quoted, one.quoted);
        assert_eq!(read[0].reference, one.reference);

        // A packet that cites nothing writes exactly what it wrote before.
        let plain = to_ksav(&plain, CitationPlacement::Mekor);
        assert!(!plain.contains("מצטט:"), "{plain}");
    }

    #[test]
    fn a_quoted_ref_containing_a_space_survives_read_back() {
        // #82: sources were joined with a space and split on whitespace, so a
        // ref with a space in it came back as two non-refs and vanished.
        let r: girsa_source::Ref = "girsa:shulchan-arukh/orach-chayim/1:1"
            .parse()
            .expect("the ref parses");
        let mut packet = SourcePacket::new(&r, "שו\"ע או\"ח סימן א' סעיף א'", "יתגבר כארי");
        packet.quoted = vec![
            "girsa:foo bar/1:1".to_string(),
            "girsa:bavli/berakhot/2a:1".to_string(),
            "girsa:baz qux/2:3".to_string(),
        ];
        let document = to_ksav(&packet, CitationPlacement::Mekor);
        let read = cited_in(&document);
        assert_eq!(read.len(), 1, "{document}");
        assert_eq!(read[0].quoted, packet.quoted, "{document}");
    }

    #[test]
    fn the_old_space_separated_quoted_list_still_reads() {
        // Documents written before #82 carry no escapes and must keep reading
        // as the list of refs they always were.
        let document = mekor_with_sources(
            "סימן א",
            Some("girsa:shulchan-arukh/orach-chayim/1:1"),
            None,
            None,
            &[
                "girsa:bavli/berakhot/2a:1".to_string(),
                "girsa:shulchan-arukh/orach-chayim/1:3".to_string(),
            ],
        );
        // The same bytes the old writer produced: no backslashes in the list.
        let old = document.replace("\\ ", " ");
        let read = cited_in(&old);
        assert_eq!(read.len(), 1, "{old}");
        assert_eq!(
            read[0].quoted,
            [
                "girsa:bavli/berakhot/2a:1".to_string(),
                "girsa:shulchan-arukh/orach-chayim/1:3".to_string()
            ]
        );
    }
}
