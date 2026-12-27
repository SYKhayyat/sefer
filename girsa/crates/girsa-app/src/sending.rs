//! Sending a source into a document: what one Ctrl+C puts down.
//!
//! spec.md §10.2, BUILDER.md W15. The design target is *AirDrop between two of
//! your own devices*: no export dialog, no file, no format decision, no
//! cleanup. **The user does nothing different** — one Ctrl+C, and where it is
//! pasted decides which of the three flavours is taken.
//!
//! | Flavour | Who takes it | What it has to survive |
//! |---|---|---|
//! | `text/plain` | WhatsApp, a terminal, anything | being read by a person with no formatting at all |
//! | `text/html` | Word, an email, a browser | keeping its shape *and its direction* — a Hebrew quote pasted LTR is unreadable |
//! | `application/x-girsa-source+json` | Ksav | carrying the **ref**, so the citation stays alive |
//!
//! # Why the ref and not only the printed string
//!
//! A document that stores `שולחן ערוך, אורח חיים סימן א' סעיף א'` has a string.
//! A document that stores `girsa:shulchan-arukh/orach-chayim/1:1` has a place:
//! it can be re-printed in another style, regenerated against a corrected
//! edition (spec.md §7), or followed back to the sefer. No paste-based workflow
//! can do that, and it is the whole argument for the pairing.
//!
//! # What is sent is what was shown
//!
//! The nikud toggle, the markup the corpus carries, the part of a passage the
//! reader highlighted — all of it is settled here, against the same
//! [`crate::display`] the pane drew with. A clipboard that put down the raw
//! corpus string would paste `<big><strong>מאימתי</strong></big>` into somebody's
//! WhatsApp; one that ignored the highlight would send the whole se'if when
//! four words were wanted.

use girsa_cite::{cite, CiteStyle, Sefer};
use girsa_corpus::segment::SegmentId;
use girsa_corpus::work::Work;
use girsa_ref::{Address, Ref};
use girsa_source::{Range, SourcePacket, Version};

use crate::display;
use crate::session::Pointing;
use crate::shelf::{address_of, Open};

/// What the reader highlighted.
///
/// Offsets are in **characters of the text as it was shown** — after the
/// markup came off and after the nikud toggle was applied — because that is
/// what the reader was looking at when they dragged the mouse. Counting in
/// bytes would put every offset in a Hebrew line one letter out of two on the
/// wrong side of a character, and `str::split_at` panics when it lands there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection {
    pub from: SegmentId,
    pub to: SegmentId,
    /// Where the highlight starts in the first segment.
    pub from_char: usize,
    /// Where it ends in the last segment, exclusive. `None` is *to the end*.
    pub to_char: Option<usize>,
}

impl Selection {
    /// A whole segment — what a reader gets by pressing Ctrl+C with nothing
    /// selected, standing on a line.
    #[must_use]
    pub fn whole(id: SegmentId) -> Self {
        Self {
            from: id.clone(),
            to: id,
            from_char: 0,
            to_char: None,
        }
    }

    /// A run of whole segments.
    #[must_use]
    pub fn run(from: SegmentId, to: SegmentId) -> Self {
        Self {
            from,
            to,
            from_char: 0,
            to_char: None,
        }
    }
}

/// Why a selection could not be sent.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum SendError {
    #[error("{0} is not in this sefer")]
    NotHere(String),
    /// A highlight of nothing. Refused rather than sent empty: a quote block
    /// with no words in it arrives in the document looking like a failure of
    /// the paste, and the reader has no way to tell which end it happened at.
    #[error("nothing is selected")]
    Empty,
    /// The sefer is here and the address is not in it. **Never rounded to the
    /// nearest one**: a quote taken from the se'if next door is exactly the
    /// silent wrongness this system exists to make impossible.
    #[error("{work} is on the shelf and has no {address}")]
    NoSuchPlace { work: String, address: String },
    /// The ref names a different sefer than the one handed over.
    ///
    /// [`Open::at`] matches on the **address** — `1:1` is `1:1` — so a ref for
    /// one work looked up in another resolves happily and comes back with the
    /// wrong sefer's words under the right sefer's citation. Every caller in
    /// this tree opens the sefer the ref names first; this is here so that the
    /// one that forgets gets an error rather than a plausible quote.
    #[error("{asked} is not {holding}")]
    NotThisSefer { asked: String, holding: String },
}

/// The three flavours, and the source they all say.
#[derive(Debug, Clone)]
pub struct Sent {
    /// Works in WhatsApp.
    pub plain: String,
    /// Keeps its shape, and its direction, in Word.
    pub html: String,
    /// The full packet. Ksav takes this one silently.
    pub packet: SourcePacket,
    /// Something the caller has to be told about this regeneration.
    ///
    /// **None for an ordinary send.** A `/quote` whose stored range no longer
    /// holds the words it named is regenerated whole and carries the reason
    /// here, so the row is a reason rather than a plausible slice of somebody
    /// else's text.
    pub trouble: Option<String>,
}

impl Sent {
    /// How the citation is printed — the same string in all three flavours.
    #[must_use]
    pub fn display(&self) -> &str {
        &self.packet.display
    }
}

/// What a citation needs to know about a sefer, from what the shelf knows.
///
/// The one place the two vocabularies meet. Everything past here is
/// [`girsa_cite`], and the app that produces a citation and the app that prints
/// it cannot disagree about what one is.
///
/// **Not because Ksav compiles this crate — it does not, and never has.** Its
/// manifests name `girsa-source`, `girsa-ksav`, `girsa-post` and `girsa-hebrew`,
/// and no `girsa-cite` at any depth. The real mechanism is stronger than the one
/// this comment used to claim: Ksav has no citation formatter at all. It prints
/// `packet.display` — a string formatted here — and asks the loopback for a
/// re-print in another style. A formatter Ksav cannot reach cannot disagree with
/// this one.
#[must_use]
pub fn about(work: &Work) -> Sefer {
    Sefer::new(work.he_title.trim(), work.en_title.trim()).with_sections(work.he_sections.clone())
}

/// **One address, printed the way a citation prints it.**
///
/// # Finding 9, and it is one function's worth of distance
///
/// Every line of Gemara was addressed in the margin in English daf notation —
/// `30b:11`, `31a:4` — down the side of a Hebrew daf, next to Hebrew text, while
/// `girsa_cite` sitting one call away renders the same place as
/// `שבת דף לא. שורה א'`. Two formatters, and the reading surface got the wrong
/// one: [`girsa_corpus::segment::SegmentId::address`], which is the **id's** own
/// spelling of where it is and was never meant to be read by a person. The
/// commentary header had it too — `רש״י על ברכות 2a:8:1` — and so did every
/// search result's row.
///
/// There is one formatter now, and this is the door to it. The margin and the
/// citation are the same call with the title left off, so they cannot come to
/// disagree about what daf you are on.
///
/// # Why the title is left off by giving an empty one
///
/// `girsa_cite` exports `cite`, which prints *title then address*, and no
/// address-only entry point. `Sefer::new("", "")` is not a trick around that —
/// it is the honest way to ask for the second half, because the section words
/// (`סימן`, `סעיף`, `דף`) live on the `Sefer` and have to come with it. Asking
/// any other way would mean a second implementation of exactly the thing this
/// exists to have only one of.
#[must_use]
pub fn printed_address(work: &Work, id: &SegmentId, style: CiteStyle) -> String {
    printed_address_in(work, None, id, style)
}

/// The same, for a work that **holds its chalakim inside itself**.
///
/// # The defect this exists for
///
/// Driven in the real window, every line of the Tur read `orach_chayim א' א'`
/// in its margin and every line of the Arukh HaShulchan read `orach_chaim א'
/// ט"ו`: a Latin slug, set left to right, inside a right-to-left Hebrew margin,
/// on 6,005 and 25,265 lines. The two seforim a person reaches for beside a
/// Shulchan Arukh were the two whose addresses could not be read — and the
/// paragraph above, about a Hebrew daf carrying `30b:11`, is the same complaint
/// answered once and left half-answered.
///
/// Two things were missing and both are in the work's own schema, which nothing
/// had ever read: the Hebrew name of the chelek, and the words for the levels
/// beneath it. See [`girsa_corpus::sections`] for why `Work::he_sections` is
/// empty on exactly these works.
///
/// # Why the chelek is printed and not cited
///
/// `girsa_cite` prints an address out of numbered levels and a list of words
/// for them. A chelek is neither — it is a **name**, and the sefer prints it as
/// one: *טור אורח חיים סימן א'*, not *טור חלק א' סימן א'*. So the named levels
/// at the front are taken off, said by name, and what is left is an ordinary
/// address which goes through the one formatter exactly as before. Nothing here
/// invents a word: a section the schema does not name keeps the slug it has, and
/// a work with no schema is unchanged.
#[must_use]
pub fn printed_address_in(
    work: &Work,
    sections: Option<&girsa_corpus::sections::Sections>,
    id: &SegmentId,
    style: CiteStyle,
) -> String {
    Addresser::new(work, sections).whole(id, style)
}

/// The sefer facts a page of addresses all share, prepared once.
///
/// Building a margin for a window of six hundred lines used to rebuild the
/// same things six hundred times over: split the slug, clone the work's
/// section words, construct a [`Sefer`], and do it **again** for the parent
/// address of every line's split (`printed_address_split_in` formats the whole
/// and the prefix separately so the two cannot disagree). Almost all of that
/// answer is a fact about the sefer, not about the line — so this holds the
/// prepared half and is handed to every line in the window. The public
/// functions above still build one of these for a single caller; the shell's
/// window commands build one and pass it to [`crate::view::Line::of_with`].
///
/// Nothing here decides a different answer from the public formatter: both
/// doors lead to [`Self::whole`] and [`Self::split`], which are the only
/// implementations of the string.
pub struct Addresser<'a> {
    slug: Vec<String>,
    /// The work's own section words, where it has them. A sefer whose schema
    /// branches has no one list until the path is known; that case still asks
    /// the sections object per line, as it must.
    fixed: Option<Sefer>,
    sections: Option<&'a girsa_corpus::sections::Sections>,
}

impl<'a> Addresser<'a> {
    #[must_use]
    pub fn new(work: &Work, sections: Option<&'a girsa_corpus::sections::Sections>) -> Self {
        Self {
            slug: work.slug.split('/').map(str::to_string).collect(),
            fixed: (!work.he_sections.is_empty())
                .then(|| Sefer::new("", "").with_sections(work.he_sections.iter().cloned())),
            sections,
        }
    }

    fn printed(&self, id: &SegmentId, path: &[String], style: CiteStyle) -> String {
        let named = self.sections.map_or(0, |s| s.named(path));
        // The address below the named sections. For a flat work this is the
        // whole of it and nothing changes.
        let below = path[named..].join(":");
        // A place that is **only** named sections — the row for אורח חיים in a
        // table of contents, which is a chelek and not an address inside one.
        // There is nothing for the formatter to count, and falling through to
        // it returns the id's own spelling, which is the slug this whole
        // function exists to stop printing.
        if named > 0 && below.is_empty() {
            return said_sections(path, named, self.sections);
        }
        let Some(address) = girsa_ref::Address::parse(&below) else {
            // An id whose address will not parse. Its own spelling is the only
            // thing anybody knows about where it is, and a blank margin is
            // worse than a machine-shaped one.
            return id.address();
        };
        // The schema's words where the catalogue has none, which is every work
        // whose schema branches. `fixed` is already constructed for the common
        // case; the branching case asks the sections object for this path.
        let dynamic: Sefer;
        let bare: &Sefer = if let Some(fixed) = &self.fixed {
            fixed
        } else {
            let words: Vec<String> = self
                .sections
                .map(|s| s.levels(path).to_vec())
                .unwrap_or_default();
            dynamic = Sefer::new("", "").with_sections(words);
            &dynamic
        };
        let said = cite(
            bare,
            &girsa_ref::Ref::point(self.slug.clone(), address),
            style,
        );
        let said = said.trim();
        let said = if said.is_empty() {
            below
        } else {
            said.to_string()
        };
        if named == 0 {
            return if said.is_empty() { id.address() } else { said };
        }
        let head = said_sections(path, named, self.sections);
        if said.is_empty() {
            head
        } else {
            format!("{head} {said}")
        }
    }

    /// The whole address, as a citation prints it.
    #[must_use]
    pub fn whole(&self, id: &SegmentId, style: CiteStyle) -> String {
        self.printed(id, id.path(), style)
    }

    /// One address, as a citation prints it, without an id to take it from.
    ///
    /// `/cite` and `/quote` arrive with a [`Ref`] and not a segment id — the
    /// document stores the ref — and the levels of an address are the same
    /// path a segment id carries. So the one formatter is handed an id-shaped
    /// carrier and answers exactly as it does for a line.
    fn of_address(&self, address: &Address, style: CiteStyle) -> String {
        let id = SegmentId::new(
            String::new(),
            address
                .levels()
                .iter()
                .map(|level| level.as_str().to_string())
                .collect(),
            girsa_corpus::segment::Ordinal::root(0),
        );
        self.printed(&id, id.path(), style)
    }

    /// The containing address and the leaf, as [`printed_address_split_in`] does.
    #[must_use]
    pub fn split(&self, id: &SegmentId, style: CiteStyle) -> (String, String) {
        let whole = self.whole(id, style);
        let path = id.path();
        if path.len() < 2 {
            return (String::new(), whole);
        }
        let above = SegmentId::new(
            id.work(),
            path[..path.len() - 1].to_vec(),
            id.ordinal().clone(),
        );
        let head = self.printed(&above, above.path(), style);
        if head.is_empty() {
            return (String::new(), whole);
        }
        match whole.strip_prefix(&head) {
            // The separator that follows the containing address is not part of
            // the leaf. `girsa_cite` joins levels with `", "` in the short form
            // — so a commentary addressed `2a:1:1` split as `above = "ב. א'"`
            // and `leaf = ", א'"`, and every Rashi line in the margin read
            // `, א'` with the comma belonging to nothing on that line. A leading
            // separator is punctuation of the *join*, not of the address.
            Some(leaf) => {
                let leaf = leaf
                    .trim_start_matches(|c: char| c.is_whitespace() || c == ',' || c == ':')
                    .trim();
                if leaf.is_empty() {
                    (String::new(), whole)
                } else {
                    (head, leaf.to_string())
                }
            }
            None => (String::new(), whole),
        }
    }
}

/// The address in two halves: what contains this line, and the line itself.
///
/// # The margin that ran into the words
///
/// > *"the header is right in front of the actual text and just runs into it.
/// > It is like this: `פרק ד משנה אחייב אדם`. It should be like this:*
/// > `פרק ד` *newline* `משנה א` *newline* `חייב אדם…` *(This is a separate
/// > thing - it should not mention the perek by each one.)"*
///
/// Both halves of that are one fact: **the whole address was printed on every
/// line**. A Mishnah's address is two levels, so every one of the six mishnayos
/// in a perek carried `פרק ד` in front of it, in a margin whose `min-width` is
/// `3.4em` and whose `flex` lets it grow — so the column that was supposed to
/// hold `ב.` held `פרק ד משנה א`, and the words started wherever that ended.
/// The reader did not misread it; there was nothing else it could look like.
///
/// A printed Mishnayos says `פרק ד` once, at the head of the perek, and then
/// numbers the mishnayos under it. That is what this returns: everything above
/// the deepest level, and the deepest level on its own. The caller says the
/// first only when it changes — see [`crate::view::Text`], which is the only
/// place that can see two lines at once.
///
/// # Why it is a strip and not a second formatter
///
/// Both halves come out of [`printed_address_in`]: the whole address, and the
/// address of the path with its last level cut off. The second is a prefix of
/// the first, so the leaf is what is left after taking it away. Rendering the
/// leaf on its own would mean a second path through `girsa_cite` that could
/// come to disagree with the first about a word, which is the failure
/// [`printed_address`]'s own header is about. If the prefix does not strip —
/// a formatter that reorders, an address that will not parse — the whole
/// address stays in the margin and nothing is hoisted, which is exactly the
/// behaviour of the day before this existed.
#[must_use]
pub fn printed_address_split_in(
    work: &Work,
    sections: Option<&girsa_corpus::sections::Sections>,
    id: &SegmentId,
    style: CiteStyle,
) -> (String, String) {
    Addresser::new(work, sections).split(id, style)
}

/// The named sections at the front of a path, said the way the sefer says them.
///
/// A section the schema does not name keeps the slug it has, which is at least
/// something a reader can look up — this does not invent a Hebrew name for a
/// section nobody named, for the same reason `girsa_cite` does not invent an
/// abbreviation.
fn said_sections(
    path: &[String],
    named: usize,
    sections: Option<&girsa_corpus::sections::Sections>,
) -> String {
    path[..named]
        .iter()
        .map(|level| {
            sections
                .and_then(|s| s.titled(level))
                .unwrap_or(level.as_str())
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The whole citation — title and address — for a segment of a known work.
///
/// What the resolver's landing shows, and what a tab is called. The same call as
/// [`printed_address`] with the sefer's name left on.
#[must_use]
pub fn cite_of(work: &Work, id: &SegmentId, style: CiteStyle) -> String {
    cite_of_in(work, None, id, style)
}

/// The same, for a work that holds its chalakim inside itself.
///
/// # Found in the running window, after the margin was already fixed
///
/// Typing `טור אורח חיים סימן א` at the search bar resolves, lands on
/// `girsa:tur/orach_chayim:1:1#9`, and the sentence above it read
/// **`טור orach_chayim א' א'`**. The margin of every line of the Tur had been
/// through [`printed_address_in`] that morning; the *landing* went through
/// `cite_of`, which is the same formatter with the title left on and knew
/// nothing about sections. One surface fixed, its neighbour not — which is why
/// this is one function calling the other rather than a second copy of the
/// argument.
#[must_use]
pub fn cite_of_in(
    work: &Work,
    sections: Option<&girsa_corpus::sections::Sections>,
    id: &SegmentId,
    style: CiteStyle,
) -> String {
    let address = printed_address_in(work, sections, id, style);
    // The title, said in whichever language the style asks for. Asked of
    // `girsa_cite` rather than picked here, because *which of a sefer's two
    // titles a citation prints* is that crate's decision and has been since the
    // first draft.
    let name = cite(
        &about(work),
        &girsa_ref::Ref::whole_work(vec![work.slug.clone()]),
        style,
    );
    let name = name.trim();
    if name.is_empty() {
        return address;
    }
    if address.is_empty() {
        return name.to_string();
    }
    format!("{name} {address}")
}

/// The same citation — title and address, or both ends of a span — for a
/// [`Ref`] rather than a segment id.
///
/// This is the door the loopback's `/cite` and `/quote` come through: a
/// document hands over the ref it stores, not an id inside this shelf. And it
/// is the same formatter as [`cite_of_in`] and [`printed_address_in`] — a
/// sefer whose schema names its chalakim prints *טור אורח חיים סימן א' סעיף
/// א'* here too, rather than the Latin slug the document was quoted under.
/// Until this existed, `/cite`, `/quote` and the clipboard all printed
/// `טור orach_chayim א' א'` for exactly the works the margin had already been
/// taught to name, because they went straight to `girsa_cite::about` — whose
/// `Sefer` carries the root's `he_sections`, which is empty for every branch
/// schema.
#[must_use]
pub fn cite_of_ref_in(
    work: &Work,
    sections: Option<&girsa_corpus::sections::Sections>,
    reference: &Ref,
    style: CiteStyle,
) -> String {
    let title = match style {
        CiteStyle::English => work.en_title.trim(),
        CiteStyle::HebrewFull | CiteStyle::HebrewShort => work.he_title.trim(),
    };
    let mut out = title.to_string();
    if reference.from().is_empty() {
        return out;
    }
    let addresser = Addresser::new(work, sections);
    out.push(' ');
    out.push_str(&addresser.of_address(reference.from(), style));
    if let Some(to) = reference.to() {
        out.push('-');
        out.push_str(&addresser.of_address(to, style));
    }
    out
}

/// Build the three flavours for a selection.
///
/// # Errors
///
/// If either end of the selection is not in this sefer, or the highlight is
/// empty.
pub fn send(
    sefer: &Open,
    selection: &Selection,
    style: CiteStyle,
    pointing: Pointing,
    shemos: crate::shemos::Shemos,
    note: Option<String>,
) -> Result<Sent, SendError> {
    let first = sefer
        .position_of(&selection.from)
        .ok_or_else(|| SendError::NotHere(selection.from.to_string()))?;
    let last = sefer
        .position_of(&selection.to)
        .ok_or_else(|| SendError::NotHere(selection.to.to_string()))?;
    // A highlight dragged upwards arrives with its ends the other way round.
    // Reading order is what a quote is in, so they are put back into it here
    // rather than at every later point that would have to remember.
    //
    // **And the offsets travel with the ends they belong to.** They used to be
    // replaced with `0` and `None` — which silently widened the quote from a
    // partial selection to whole segments, and a quote that is wider than the
    // reader chose is the same class of wrongness as one that is next door.
    // Unreachable from the window, where a DOM `Range` is always in document
    // order; reachable from the MCP server and the loopback, which both take
    // the offsets from a caller and are the two callers with no `Range` to keep
    // them honest.
    //
    // Swapped rather than dropped: the far end's offset is where the quote now
    // starts, and the near end's is where it now ends.
    let (first, last, from_char, to_char) = if first <= last {
        (first, last, selection.from_char, selection.to_char)
    } else {
        (
            last,
            first,
            selection.to_char.unwrap_or(0),
            // A selection that began at the start of its first line covers
            // that whole line; after reversal it is the last line, so its
            // end is the end of the line, not character zero.
            (selection.from_char > 0).then_some(selection.from_char),
        )
    };
    // A drag that went backwards **inside one line** has both ends in the same
    // segment, so the segment swap above does not see it: `first == last` and
    // the larger character offset came first. `slice` from the larger to the
    // smaller returned nothing and the quote was refused as empty, though the
    // reader had selected everything between the two. A multi-segment span
    // whose end is before its start has already been put in reading order by
    // the swap, and a forward span may legitimately have `to_char` smaller
    // than `from_char` (the head of one line to the middle of the next), so
    // this is only for the one-segment case.
    let (from_char, to_char) = match to_char {
        Some(to) if first == last && from_char > to => (to, Some(from_char)),
        _ => (from_char, to_char),
    };

    let mut lines: Vec<String> = Vec::new();
    for (at, segment) in sefer
        .segments
        .get(first..=last)
        .unwrap_or_default()
        .iter()
        .enumerate()
    {
        let shown = shown(&segment.text, pointing, shemos);
        // The reader's offsets count no character for a `<br>`, and the plain
        // text writes one space for it — so the ends are moved into the plain
        // text's own count before the slice, and a highlight starting after a
        // line break does not lose its first letter.
        let head = if at == 0 {
            display::plain_offset(&segment.text, pointing, from_char)
        } else {
            0
        };
        let tail = if first + at == last {
            to_char.map(|to| display::plain_offset(&segment.text, pointing, to))
        } else {
            None
        };
        let line = slice(&shown, head, tail);
        if !line.is_empty() {
            lines.push(line);
        }
    }
    if lines.is_empty() {
        return Err(SendError::Empty);
    }

    let (Some(from), Some(to)) = (sefer.segments.get(first), sefer.segments.get(last)) else {
        return Err(SendError::Empty);
    };
    let work: Vec<String> = sefer.work.slug.split('/').map(str::to_string).collect();
    // A quote is a range, so a ref is a range (spec.md §4.2). `Ref::span`
    // collapses a range of one back to a point, so a one-segment quote is not
    // a second spelling of the same place.
    let reference = Ref::span(work, address_of(&from.id), address_of(&to.id));
    let text = lines.join("\n");
    // The sefer's own schema goes with it: `about` carries the root's
    // `he_sections` and a branch schema has none there, so a quote from the
    // Tur used to be sent as `טור orach_chayim א' א'`.
    let display = cite_of_ref_in(&sefer.work, Some(sefer.sections()), &reference, style);

    // The ref names places; the range names which characters of them this
    // quote actually is. Without it, a corrected edition regenerates the
    // **whole** se'if for a reader who highlighted half of one — spec.md §7
    // and §10.2 contradicting each other at the regeneration step.
    let mut packet = SourcePacket::part(
        &reference,
        display.clone(),
        text.clone(),
        Range {
            from: from_char,
            to: to_char,
        },
    );
    // Read off the text being sent rather than off the toggle: a sefer with no
    // nikud in it sends none whatever the toggle says, and the receiving
    // document should not be told to expect any.
    packet.nikud = display::has_marks(&text);
    packet.version = provenance(&sefer.work);
    packet.note = note.clone();

    Ok(Sent {
        plain: plain_flavour(&text, &display, note.as_deref()),
        html: html_flavour(&lines, &display, &reference, note.as_deref()),
        packet,
        trouble: None,
    })
}

/// Everything a ref names, as a packet.
///
/// What the loopback's `/quote` answers (spec.md §10.6): Ksav has a ref in a
/// document and asks the library for the words again — after a correction
/// (§7), or into a fresh document. The address is turned into segments by the
/// **same index the link graph was built with**, so a quote regenerated a year
/// later is the same passage the citation always meant.
///
/// `range` is the packet's own [`Range`], handed back: the characters the
/// reader highlighted the first time. `None` — a packet written before the
/// field existed, or a ref typed by hand — regenerates the whole place, which
/// is the only honest answer when nobody recorded what was highlighted.
///
/// The range comes back **on the returned packet**, so a quote regenerated
/// twice is still the same half-se'if the reader chose. Losing it on the first
/// regeneration would make the second one whole, which is the same bug one
/// round later and much harder to see.
///
/// # A packet from before the words were recorded
///
/// `was` is what lets a range whose offsets rotted under a correction be found
/// again. A packet written between the two fields carries a range and **no**
/// words (issue #64). There is nothing to check its offsets against, so the
/// words come back from those offsets — and the result says in `trouble` that
/// they were regenerated unverified. Reading such a packet is still right; what
/// is not allowed is handing back a slice that may be somebody else's words
/// with no sign that nobody checked.
///
/// # Errors
///
/// If the sefer has no such address. Never the nearest thing: a quote silently
/// taken from the se'if next door is the failure this whole system is built to
/// make impossible.
pub fn quote(
    sefer: &Open,
    reference: &Ref,
    range: Option<Range>,
    was: Option<&str>,
    style: CiteStyle,
    pointing: Pointing,
    shemos: crate::shemos::Shemos,
) -> Result<Sent, SendError> {
    if reference.work_slug() != sefer.work.slug {
        return Err(SendError::NotThisSefer {
            asked: reference.work_slug(),
            holding: sefer.work.slug.clone(),
        });
    }
    let missing = |address: &Address| SendError::NoSuchPlace {
        work: sefer.work.he_title.clone(),
        address: address.to_string(),
    };
    let head = sefer.at(reference.from());
    let Some(from) = head.first() else {
        return Err(missing(reference.from()));
    };
    // A span ref names two ends. `to()` was not being read at all, so a quote
    // of three se'ifim regenerated as its first se'if — the same words the
    // reader chose, minus most of them, and no error to say so.
    let tail = match reference.to() {
        Some(address) => sefer.at(address),
        None => head.clone(),
    };
    let Some(to) = tail.last() else {
        return Err(missing(reference.to().unwrap_or(reference.from())));
    };
    let from = from.clone();
    let to = to.clone();
    let mut from_char = range.map_or(0, |range| range.from);
    let mut to_char = range.and_then(|range| range.to);
    let mut trouble: Option<String> = None;
    // A span whose middle changed under a correction: anchoring the first and
    // last words is not enough to say the stored quote is still there.
    let mut expected_words: Option<&str> = None;

    // A range is where the words were when the quote was made, and the text
    // may have moved under it since — a correction above it, a corpus update.
    // The words the packet carried are what say whether the offsets still name
    // the quote, and `girsa_corpus::span::Anchored` is the one rule for *where
    // are these words now*: the offsets while they still hold the words, the
    // words if the offsets have rotted, and nothing if the words are gone or
    // there twice. Nothing means the whole place, with a reason — never the
    // plausible slice that happens to sit at the old offsets.
    if let Some(range) = range.filter(|range| !range.is_all()) {
        if let Some(words) = was.filter(|words| !words.is_empty()) {
            if from == to {
                let placed = shown_of(sefer, &from, pointing, shemos).and_then(|shown_text| {
                    let letters: Vec<char> = shown_text.chars().collect();
                    let chars = letters.len();
                    let span = span_of(&letters, range.from, range.to);
                    let anchored = girsa_corpus::span::Anchored::new(from.clone(), span, words);
                    let standing = sefer.standing(&from);
                    anchored.place(&standing, &shown_text).map(|found| {
                        let to = if range.to.is_none() && found.span.end == chars {
                            None
                        } else {
                            Some(found.span.end)
                        };
                        (found.span.start, to)
                    })
                });
                match placed {
                    Some((start, end)) => {
                        from_char = start;
                        to_char = end;
                    }
                    None => {
                        from_char = 0;
                        to_char = None;
                        trouble = Some(WORDS_LOST.to_string());
                    }
                }
            } else {
                let old = Selection {
                    from: from.clone(),
                    to: to.clone(),
                    from_char,
                    to_char,
                };
                if let Ok(attempt) = send(sefer, &old, style, pointing, shemos, None) {
                    if attempt.packet.text == words {
                        return Ok(attempt);
                    }
                }
                let placed = anchor_span_ends(sefer, &from, &to, range, words, pointing, shemos);
                match placed {
                    Some((start, end)) => {
                        from_char = start;
                        to_char = end;
                        expected_words = Some(words);
                    }
                    None => {
                        from_char = 0;
                        to_char = None;
                        trouble = Some(WORDS_LOST.to_string());
                    }
                }
            }
        } else {
            // A packet from before the words were recorded. The range is all
            // there is, so it is what the words come from — and the row says
            // they were regenerated without anything to check them against.
            trouble = Some(WORDS_UNRECORDED.to_string());
        }
    }

    let mut sent = send(
        sefer,
        &Selection {
            from: from.clone(),
            to: to.clone(),
            from_char,
            to_char,
        },
        style,
        pointing,
        shemos,
        None,
    )?;
    if let Some(words) = expected_words {
        if sent.packet.text != words {
            // The ends still hold their words, but something between them is
            // no longer what the citation quoted. Do not hand back a plausible
            // slice of somebody else's text: regenerate the whole place and
            // say why.
            from_char = 0;
            to_char = None;
            sent = send(
                sefer,
                &Selection {
                    from,
                    to,
                    from_char,
                    to_char,
                },
                style,
                pointing,
                shemos,
                None,
            )?;
            trouble = Some(WORDS_LOST.to_string());
        }
    }
    sent.trouble = trouble;
    Ok(sent)
}

/// What a citation whose stored words are gone — or are there twice — says in
/// the row's `trouble`.
const WORDS_LOST: &str = "the words this citation quoted are gone or are there more than once, so the whole place was regenerated";

/// What a citation written before the words were recorded says in the row's
/// `trouble`.
///
/// Its range still names which characters were quoted, so the words come back
/// from those offsets — but with no stored words to check them against, a
/// correction above the quote moves them and nothing can tell. The row is a
/// regeneration the reader can act on rather than a slice silently trusted.
const WORDS_UNRECORDED: &str = "this citation was quoted before its words were recorded, so its words were regenerated from the stored range and could not be checked";

/// Where a span quote's two ends now are, when the words at the ends can be
/// found again in their own segments.
fn anchor_span_ends(
    sefer: &Open,
    from: &SegmentId,
    to: &SegmentId,
    range: Range,
    words: &str,
    pointing: Pointing,
    shemos: crate::shemos::Shemos,
) -> Option<(usize, Option<usize>)> {
    if !words.contains('\n') {
        return None;
    }
    let first_word = words.split('\n').next().unwrap_or("");
    let last_word = words.rsplit('\n').next().unwrap_or("");
    if first_word.is_empty() || last_word.is_empty() {
        return None;
    }
    let head_text = shown_of(sefer, from, pointing, shemos)?;
    let head_letters: Vec<char> = head_text.chars().collect();
    let head_span = span_of(&head_letters, range.from, None);
    let head = girsa_corpus::span::Anchored::new(from.clone(), head_span, first_word)
        .place(&sefer.standing(from), &head_text)?;
    let tail_text = shown_of(sefer, to, pointing, shemos)?;
    let tail_letters: Vec<char> = tail_text.chars().collect();
    let tail_chars = tail_letters.len();
    let tail_span = span_of(&tail_letters, 0, range.to);
    let tail = girsa_corpus::span::Anchored::new(to.clone(), tail_span, last_word)
        .place(&sefer.standing(to), &tail_text)?;
    let to_char = if range.to.is_none() && tail.span.end == tail_chars {
        None
    } else {
        Some(tail.span.end)
    };
    Some((head.span.start, to_char))
}

/// The characters a stored range names, clamped to the text and tightened to
/// the words `slice` actually sent.
///
/// Clamping is the enthusiasm rule `slice` states. The trimming is what lets
/// `Anchored::place` believe offsets that still hold their words: `slice`
/// trims, so a selection that caught a space at either edge names the words
/// without it, and asking for the untrimmed span would read as rotted offsets
/// and fall through to a search — which calls a word that occurs twice
/// ambiguous even when the quote never moved.
fn span_of(letters: &[char], from_char: usize, to_char: Option<usize>) -> std::ops::Range<usize> {
    let chars = letters.len();
    let mut start = from_char.min(chars);
    let mut end = to_char.unwrap_or(chars).min(chars).max(start);
    while start < end && letters[start].is_whitespace() {
        start += 1;
    }
    while end > start && letters[end - 1].is_whitespace() {
        end -= 1;
    }
    start..end
}

/// The sources the quoted line names in its own words, where the graph holds
/// them (#45).
///
/// Canonical refs — the place each quoted source is today, so a citation to a
/// se'if upstream pushed down names where it moved. This travels on the
/// [`SourcePacket`] beside the anchor: the packet says both where the quoted
/// unit sits and what it cites.
///
/// Counted over the same drawn text the pane shows, so a citation split by a
/// line break or hidden by markup is still found. A quoted source the graph
/// no longer holds, or one upstream deleted, contributes nothing: a link to an
/// address that is now somebody else's reads as a citation and is not one.
#[must_use]
pub fn quoted_sources(
    shelf: &crate::Shelf,
    sefer: &Open,
    from: &SegmentId,
    to: &SegmentId,
    pointing: Pointing,
    shemos: crate::shemos::Shemos,
    lexicon: &girsa_ref::Lexicon,
) -> Vec<String> {
    let (Some(first), Some(last)) = (sefer.position_of(from), sefer.position_of(to)) else {
        return Vec::new();
    };
    let mut out: Vec<String> = Vec::new();
    for segment in sefer.segments.get(first..=last).unwrap_or_default().iter() {
        let standing = sefer.standing(&segment.id);
        let touching = crate::links::touching(shelf, shelf.repairs(), &standing);
        let said = crate::shemos::written(&segment.text, shemos);
        let drawn = display::Shown::of(&said, pointing);
        for cited in crate::quoted::in_the_words(shelf, lexicon, &drawn, &touching.links) {
            for place in cited.places {
                let Some(reference) = place.reference() else {
                    continue;
                };
                if !out.contains(&reference) {
                    out.push(reference);
                }
            }
        }
    }
    out
}

/// One segment's text as the reader was shown it, for placing a quote's words
/// against it.
fn shown_of(
    sefer: &Open,
    id: &SegmentId,
    pointing: Pointing,
    shemos: crate::shemos::Shemos,
) -> Option<String> {
    let at = sefer.position_of(id)?;
    let segment = sefer.segments.get(at)?;
    Some(shown(&segment.text, pointing, shemos))
}

/// A segment as it was shown: markup off, the shemos written the way the reader
/// asked for them, and as much pointing as the reader has on.
///
/// The shemos before the pointing, for the reason `view::Line::of` gives: the
/// only thing that tells `אֵל` from `אֶל` is the nikud on it, so a quote taken
/// off a page drawn without nikud would have nothing left to decide on. The
/// substitution is one letter for one letter, so the order costs nothing.
///
/// **A quote carries the setting the reader was reading under.** That is the
/// point of it: what this hands back goes into a document and onto paper, and
/// paper with a shem on it cannot be thrown away.
fn shown(text: &str, pointing: Pointing, shemos: crate::shemos::Shemos) -> String {
    let plain = display::plain(text);
    let said = crate::shemos::written(&plain, shemos);
    display::pointed(&said, pointing)
}

/// `text[from_char..to_char]`, counted in characters and clamped.
///
/// Clamped rather than checked: an offset past the end of a line is what
/// arrives when the reader drags past the last word, and refusing to send
/// their selection because they were enthusiastic about it would be absurd.
fn slice(text: &str, from_char: usize, to_char: Option<usize>) -> String {
    let mut out: String = text
        .chars()
        .skip(from_char)
        .take(to_char.unwrap_or(usize::MAX).saturating_sub(from_char))
        .collect();
    // The corpus is full of trailing spaces around markup, and a quote that
    // starts with one is a quote block that looks indented by mistake.
    out = out.trim().to_string();
    out
}

/// Which edition this is and under what terms, carried onto the packet.
///
/// spec.md §13: it costs nothing now and it is the only thing preserving the
/// option to distribute publicly later. A quote whose provenance was dropped
/// cannot be un-dropped.
pub(crate) fn provenance(work: &Work) -> Version {
    work.version
        .as_ref()
        .map_or_else(Version::default, |v| Version {
            edition: v.edition.clone(),
            license: v.license.clone().unwrap_or_default(),
            provenance: v.provenance.clone().unwrap_or_default(),
        })
}

/// The flavour that has to survive having no formatting at all.
fn plain_flavour(text: &str, display: &str, note: Option<&str>) -> String {
    let mut out = String::with_capacity(text.len() + display.len() + 8);
    out.push_str(text);
    out.push('\n');
    out.push('(');
    out.push_str(display);
    out.push(')');
    if let Some(note) = note {
        out.push('\n');
        out.push_str(note);
    }
    out
}

/// The flavour that has to keep its shape *and its direction*.
///
/// `dir="rtl"` is on the elements rather than left to the receiving
/// application: Word decides direction from the paragraph it is pasted into,
/// so a Hebrew quote dropped into an English document comes out with its
/// punctuation at the wrong end and the lines in the wrong order unless the
/// markup says otherwise.
///
/// The citation is a link to the ref, which is what makes a mekor in a Word
/// document — or in a PDF printed from one — clickable back into the library
/// (spec.md §10.6).
fn html_flavour(lines: &[String], display: &str, reference: &Ref, note: Option<&str>) -> String {
    let mut out = String::new();
    out.push_str("<blockquote dir=\"rtl\" lang=\"he\" style=\"direction:rtl;text-align:right\">");
    for line in lines {
        out.push_str("<p dir=\"rtl\">");
        out.push_str(&crate::markup::text(line));
        out.push_str("</p>");
    }
    out.push_str("<footer dir=\"rtl\"><cite><a href=\"");
    out.push_str(&crate::markup::attr(&reference.to_string()));
    out.push_str("\">");
    out.push_str(&crate::markup::text(display));
    out.push_str("</a></cite></footer>");
    if let Some(note) = note {
        out.push_str("<p dir=\"rtl\"><small>");
        out.push_str(&crate::markup::text(note));
        out.push_str("</small></p>");
    }
    out.push_str("</blockquote>");
    out
}

#[cfg(test)]
mod tests {
    // A panic in a test is a failure report. The workspace denies these in
    // library code, where a panic would take the reader's window with it.
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::pretend::{sefer, shulchan_arukh};

    #[test]
    fn a_ref_for_another_sefer_is_refused_and_not_answered() {
        // `Open::at` matches on the address, and every sefer has a `1:1`. A ref
        // for משנה ברורה looked up in שולחן ערוך used to come back with the
        // Shulchan Arukh's words under the Shulchan Arukh's citation — a quote
        // nobody asked for, printed as though somebody had.
        //
        // Found by `girsa_desk::refreshing`, whose test hands one sefer to
        // every ref in a document on purpose.
        let sefer = shulchan_arukh();
        let elsewhere: Ref = "girsa:mishnah-berurah/1:1".parse().expect("a ref");
        let refused = quote(
            &sefer,
            &elsewhere,
            None,
            None,
            CiteStyle::HebrewFull,
            Pointing::Plain,
            crate::shemos::Shemos::AsWritten,
        );
        assert!(
            matches!(refused, Err(SendError::NotThisSefer { .. })),
            "{refused:?}"
        );
    }

    fn id(n: u32) -> SegmentId {
        format!("girsa:shulchan-arukh/orach-chayim/1:{n}#{n}")
            .parse()
            .expect("a segment id")
    }

    /// > *"the header is right in front of the actual text and just runs into
    /// > it: `פרק ד משנה אחייב אדם`."*
    ///
    /// Both halves of the address were printed in a `3.4em` margin on every one
    /// of a perek's mishnayos. Split, the margin holds `משנה א'` and the perek
    /// is a heading the caller says once.
    #[test]
    fn a_perek_is_not_part_of_a_mishnahs_own_address() {
        let mishnah = sefer(
            "mishnah-bava-kamma",
            "משנה בבא קמא",
            &["פרק", "משנה"],
            &[""],
        );
        let at = SegmentId::new(
            "mishnah-bava-kamma",
            vec!["4".into(), "1".into()],
            girsa_corpus::segment::Ordinal::root(1),
        );
        let whole = printed_address_in(&mishnah.work, None, &at, CiteStyle::HebrewFull);
        let (above, leaf) =
            printed_address_split_in(&mishnah.work, None, &at, CiteStyle::HebrewFull);
        assert!(!above.is_empty(), "the perek has to come off: {whole:?}");
        assert!(above.contains('פ'), "and it is the perek: {above:?}");
        assert!(
            !leaf.contains(above.as_str()),
            "the margin must not still hold it: {leaf:?}"
        );
        assert_eq!(
            format!("{above} {leaf}"),
            whole,
            "and the two halves are the whole thing, with nothing invented"
        );
    }

    /// A commentary's leaf is its own level, not the comma that joins it to
    /// the daf above.
    ///
    /// Found in the window: every line of Rashi on Berakhot showed `, א'` in
    /// the margin, because `girsa_cite`'s short form joins levels with `", "`
    /// and `split` took everything after the containing address. The daf is
    /// hoisted as `ב. א'`; what is left for the line is `א'`.
    #[test]
    fn the_separator_after_the_containing_address_is_not_part_of_the_leaf() {
        let open = sefer(
            "bavli/commentary",
            "פירוש",
            &["דף", "שורה", "פירוש"],
            &["words"],
        );
        let at = SegmentId::new(
            "bavli/commentary",
            vec!["2a".into(), "1".into(), "1".into()],
            girsa_corpus::segment::Ordinal::root(1),
        );
        for style in [CiteStyle::HebrewShort, CiteStyle::HebrewFull] {
            let whole = printed_address_in(&open.work, None, &at, style);
            let (above, leaf) = printed_address_split_in(&open.work, None, &at, style);
            assert!(
                !above.is_empty(),
                "{style:?}: the daf/amud is the above half: {whole:?}"
            );
            assert!(
                !leaf.starts_with(',') && !leaf.starts_with(':'),
                "{style:?}: the join's separator is not the leaf: {leaf:?} from {whole:?}"
            );
            assert!(
                !leaf.trim().is_empty(),
                "{style:?}: the leaf is the level itself: {leaf:?}"
            );
            assert!(
                whole.ends_with(&leaf),
                "{style:?}: the leaf is the tail of the whole address: {leaf:?} from {whole:?}"
            );
        }
    }

    /// A flat sefer has nothing above its lines, and nothing is hoisted out of
    /// its margin. The daf a reader reads a Gemara *by* stays where it is.
    #[test]
    fn a_one_level_address_is_left_where_it_was() {
        let flat = sefer("flat", "ספר", &["סימן"], &[""]);
        let at = SegmentId::new(
            "flat",
            vec!["7".into()],
            girsa_corpus::segment::Ordinal::root(1),
        );
        let whole = printed_address_in(&flat.work, None, &at, CiteStyle::HebrewFull);
        let (above, leaf) = printed_address_split_in(&flat.work, None, &at, CiteStyle::HebrewFull);
        assert_eq!(above, "");
        assert_eq!(leaf, whole);
    }

    /// The pass that empties the repeats. Six mishnayos, one `פרק ד'`.
    #[test]
    fn a_perek_is_said_once_and_not_six_times() {
        use crate::view::{only_when_it_changes, Line};
        let line = |above: &str| Line {
            id: String::new(),
            address: String::new(),
            above: above.to_string(),
            kind: "text",
            runs: Vec::new(),
            opens: 0,
            fixed: Vec::new(),
            printed: None,
        };
        let mut lines = vec![
            line("פרק ד'"),
            line("פרק ד'"),
            line("פרק ד'"),
            line("פרק ה'"),
            line("פרק ה'"),
        ];
        only_when_it_changes(&mut lines);
        let said: Vec<&str> = lines.iter().map(|l| l.above.as_str()).collect();
        assert_eq!(said, ["פרק ד'", "", "", "פרק ה'", ""]);
    }

    fn sent(selection: &Selection, pointing: Pointing) -> Sent {
        send(
            &shulchan_arukh(),
            selection,
            CiteStyle::HebrewFull,
            pointing,
            crate::shemos::Shemos::AsWritten,
            None,
        )
        .expect("sends")
    }

    #[test]
    fn a_source_travels_as_its_words_and_the_place_they_are_from() {
        let one = sent(&Selection::whole(id(1)), Pointing::Full);
        assert_eq!(one.packet.text, "יִתְגַּבֵּר כָּאֲרִי לַעֲמוֹד בַּבֹּקֶר לַעֲבוֹדַת בּוֹרְאוֹ");
        assert_eq!(one.display(), "שולחן ערוך, אורח חיים סימן א' סעיף א'");
        // And the place is kept as a *place*, not only as the printed string.
        assert_eq!(
            one.packet.reference,
            "girsa:shulchan-arukh/orach-chayim/1:1"
        );
    }

    #[test]
    fn a_quote_across_a_line_break_keeps_the_two_words_apart() {
        // `<br>` carries no text of its own, so joining the runs' words glued
        // the lines together in everything that reads the page flat — a quote
        // sent to Ksav, and a contents title with a break in it.
        let sefer = sefer(
            "shulchan-arukh/orach-chayim",
            "שולחן ערוך, אורח חיים",
            &["סימן", "סעיף"],
            &["ראשון<br>שני שלישי"],
        );
        let at = sefer.segments[0].id.clone();
        let whole = send(
            &sefer,
            &Selection::whole(at.clone()),
            CiteStyle::HebrewFull,
            Pointing::Plain,
            crate::shemos::Shemos::AsWritten,
            None,
        )
        .expect("sends");
        assert_eq!(whole.packet.text, "ראשון שני שלישי");

        // And a highlight taken mid-word after the break still starts on the
        // letter it was dragged from: the pane's count has no character for the
        // break, the flat text has the space it wrote there.
        let part = send(
            &sefer,
            &Selection {
                from: at.clone(),
                to: at,
                from_char: 6,
                to_char: Some(8),
            },
            CiteStyle::HebrewFull,
            Pointing::Plain,
            crate::shemos::Shemos::AsWritten,
            None,
        )
        .expect("sends");
        assert_eq!(part.packet.text, "ני");
    }

    #[test]
    fn only_the_highlighted_part_travels() {
        // spec.md §10.2 — *highlight part of a passage; only that goes.* The
        // module was written first with the offsets ignored, which sends the
        // whole se'if and looks entirely reasonable until you compare it with
        // what the reader had highlighted.
        let selection = Selection {
            from: id(1),
            to: id(1),
            from_char: 0,
            to_char: Some(10),
        };
        let sent = sent(&selection, Pointing::Plain);
        assert_eq!(sent.packet.text, "יתגבר כארי");
        assert!(sent.plain.starts_with("יתגבר כארי\n("));
        assert!(sent.html.contains("<p dir=\"rtl\">יתגבר כארי</p>"));
        // The citation still names the segment: the ref is as fine-grained as
        // the corpus is addressed, and a character span is W24's to add.
        assert_eq!(sent.display(), "שולחן ערוך, אורח חיים סימן א' סעיף א'");
    }

    #[test]
    fn a_selection_across_seifim_takes_the_head_of_one_and_the_tail_of_another() {
        let selection = Selection {
            from: id(1),
            to: id(3),
            from_char: 11,
            to_char: Some(6),
        };
        let sent = sent(&selection, Pointing::Plain);
        assert_eq!(
            sent.packet.text,
            "לעמוד בבקר לעבודת בוראו\nשויתי ה' לנגדי תמיד\nהמשכים"
        );
        // A quote is a range, so the ref is one.
        assert_eq!(
            sent.packet.reference,
            "girsa:shulchan-arukh/orach-chayim/1:1-1:3"
        );
        assert_eq!(
            sent.display(),
            "שולחן ערוך, אורח חיים סימן א' סעיף א'-סימן א' סעיף ג'"
        );
    }

    #[test]
    fn a_highlight_dragged_upwards_is_read_in_reading_order() {
        let backwards = Selection::run(id(3), id(1));
        assert_eq!(
            sent(&backwards, Pointing::Plain).packet.reference,
            "girsa:shulchan-arukh/orach-chayim/1:1-1:3"
        );
    }

    #[test]
    fn a_whole_lines_selection_dragged_upwards_keeps_every_word() {
        // The ends were swapped, but `from_char == 0` means the start of the
        // line and must become *the end* once that line is the last one —
        // `Some(0)` made it empty and dropped the whole first se'if.
        let backwards = Selection::run(id(3), id(1));
        let sent = sent(&backwards, Pointing::Plain);
        assert!(
            sent.packet.text.contains("יתגבר כארי"),
            "the first se'if was dropped: {:?}",
            sent.packet.text
        );
        assert!(
            sent.packet.text.contains("המשכים"),
            "the last se'if was dropped: {:?}",
            sent.packet.text
        );
    }

    #[test]
    fn a_highlight_dragged_backwards_inside_one_line_is_read_in_reading_order() {
        // The same dragged-upwards selection, both ends in one line: the segment
        // swap above cannot see it, because both positions are equal. Read
        // literally the range ran from 10 to 0, `slice` took nothing, and the
        // quote was refused as empty.
        let backwards = Selection {
            from: id(1),
            to: id(1),
            from_char: 10,
            to_char: Some(0),
        };
        let sent = sent(&backwards, Pointing::Plain);
        assert_eq!(sent.packet.text, "יתגבר כארי");
        let range = sent.packet.range.expect("a range");
        assert_eq!(range.from, 0);
        assert_eq!(range.to, Some(10));
    }

    #[test]
    fn what_is_sent_is_what_was_shown() {
        // The nikud toggle is a reading decision, and a quote that arrived
        // pointed in a document written without nikud is a paste the writer
        // has to go and clean up by hand — which is the cleanup this whole
        // design exists to remove.
        let with = sent(&Selection::whole(id(1)), Pointing::Full);
        assert!(with.packet.nikud);
        assert!(with.packet.text.contains('\u{05B4}'));

        let without = sent(&Selection::whole(id(1)), Pointing::Plain);
        assert!(!without.packet.nikud);
        assert_eq!(without.packet.text, "יתגבר כארי לעמוד בבקר לעבודת בוראו");
    }

    #[test]
    fn the_corpus_markup_never_reaches_the_clipboard() {
        // `<b>שויתי</b>` is a dibur hamatchil in the file. Pasted raw into
        // WhatsApp it is four characters of angle brackets.
        let sent = sent(&Selection::whole(id(2)), Pointing::Plain);
        assert_eq!(sent.packet.text, "שויתי ה' לנגדי תמיד");
        assert!(!sent.html.contains("<b>"), "{}", sent.html);
    }

    #[test]
    fn a_character_the_receiving_document_would_read_as_markup_is_escaped() {
        let sefer = sefer("x", "סֵפֶר", &[], &["א < ב & ג \"ד\""]);
        let sent = send(
            &sefer,
            &Selection::whole(sefer.segments[0].id.clone()),
            CiteStyle::HebrewShort,
            Pointing::Plain,
            crate::shemos::Shemos::AsWritten,
            None,
        )
        .expect("sends");
        assert!(
            sent.html.contains("א &lt; ב &amp; ג \"ד\""),
            "{}",
            sent.html
        );
        // And the plain flavour is exactly what it says it is.
        assert!(sent.plain.starts_with("א < ב & ג \"ד\""));
    }

    #[test]
    fn the_html_says_which_way_the_words_run() {
        // Word takes its direction from the paragraph the quote is pasted
        // into. A Hebrew quote landing in an English document without this
        // comes out with its punctuation at the wrong end.
        let sent = sent(&Selection::whole(id(1)), Pointing::Plain);
        assert!(sent.html.contains("dir=\"rtl\""));
        assert!(sent.html.contains("direction:rtl"));
    }

    #[test]
    fn the_citation_in_a_word_document_is_a_way_back_into_the_library() {
        let sent = sent(&Selection::whole(id(1)), Pointing::Plain);
        assert!(
            sent.html
                .contains("href=\"girsa:shulchan-arukh/orach-chayim/1:1\""),
            "{}",
            sent.html
        );
    }

    #[test]
    fn the_packet_survives_the_wire_as_a_place_and_not_only_as_words() {
        let sent = sent(&Selection::whole(id(1)), Pointing::Full);
        let json = sent.packet.to_json().expect("serializes");
        let back = SourcePacket::from_json(&json).expect("deserializes");
        assert_eq!(back, sent.packet);
        let reference = back.reference().expect("the ref survived");
        assert_eq!(reference.work_slug(), "shulchan-arukh/orach-chayim");
        assert_eq!(reference.from().to_string(), "1:1");
    }

    #[test]
    fn provenance_travels_with_the_quote() {
        let sent = sent(&Selection::whole(id(1)), Pointing::Plain);
        assert_eq!(sent.packet.version.license, "Public Domain");
        assert!(sent.packet.version.edition.contains("Lemberg"));
    }

    #[test]
    fn a_note_of_yours_travels_beside_the_quote_and_not_inside_it() {
        let sent = send(
            &shulchan_arukh(),
            &Selection::whole(id(1)),
            CiteStyle::HebrewShort,
            Pointing::Plain,
            crate::shemos::Shemos::AsWritten,
            Some("צריך עיון".into()),
        )
        .expect("sends");
        assert_eq!(sent.packet.note.as_deref(), Some("צריך עיון"));
        assert!(!sent.packet.text.contains("צריך עיון"));
        assert!(sent.plain.ends_with("צריך עיון"));
        assert!(sent.html.contains("<small>צריך עיון</small>"));
    }

    #[test]
    fn a_highlight_that_runs_past_the_end_of_the_line_is_clamped_rather_than_fatal() {
        // Hebrew is two bytes a letter, so an offset counted anywhere else
        // lands mid-character about half the time and `split_at` panics. These
        // are characters, and a reader who dragged past the last word gets
        // what they meant.
        let selection = Selection {
            from: id(1),
            to: id(1),
            from_char: 0,
            to_char: Some(9_999),
        };
        assert_eq!(
            sent(&selection, Pointing::Plain).packet.text,
            "יתגבר כארי לעמוד בבקר לעבודת בוראו"
        );
    }

    #[test]
    fn a_ref_can_be_asked_for_again_and_comes_back_as_the_same_passage() {
        // The loopback's `/quote`: Ksav has a ref in a document and asks the
        // library for the words. This is what makes a citation alive — the
        // quote can be regenerated against a corrected edition without
        // touching the prose (spec.md §7).
        let sefer = shulchan_arukh();
        let reference: girsa_ref::Ref = "girsa:shulchan-arukh/orach-chayim/1:2"
            .parse()
            .expect("a ref");
        let sent = quote(
            &sefer,
            &reference,
            None,
            None,
            CiteStyle::HebrewFull,
            Pointing::Plain,
            crate::shemos::Shemos::AsWritten,
        )
        .expect("quotes");
        assert_eq!(sent.packet.text, "שויתי ה' לנגדי תמיד");
        assert_eq!(sent.display(), "שולחן ערוך, אורח חיים סימן א' סעיף ב'");
    }

    #[test]
    fn half_a_seif_says_it_is_half_a_seif() {
        // The ref names the se'if. Without the range on the packet, the ref is
        // everything the receiving document is told, and there is no reading
        // of it that gets these five words back.
        let selection = Selection {
            from: id(1),
            to: id(1),
            from_char: 0,
            to_char: Some(10),
        };
        let sent = sent(&selection, Pointing::Plain);
        assert_eq!(sent.packet.text, "יתגבר כארי");
        let range = sent.packet.range.expect("a range");
        assert_eq!(range.from, 0);
        assert_eq!(range.to, Some(10));
        assert!(!range.is_all());
    }

    #[test]
    fn a_whole_line_still_says_the_whole_line() {
        let sent = sent(&Selection::whole(id(1)), Pointing::Plain);
        assert!(sent.packet.range.expect("a range").is_all());
    }

    #[test]
    fn the_half_seif_regenerates_as_half_a_seif() {
        // The promise this whole field exists for: the same words back after a
        // correction, not the whole place around them. Before the range, the
        // second assertion here was the first line entire.
        let sefer = shulchan_arukh();
        let selection = Selection {
            from: id(1),
            to: id(1),
            from_char: 0,
            to_char: Some(10),
        };
        let first = sent(&selection, Pointing::Plain);
        let reference = first.packet.reference().expect("a ref");
        let again = quote(
            &sefer,
            &reference,
            first.packet.range,
            first.packet.was.as_deref(),
            CiteStyle::HebrewFull,
            Pointing::Plain,
            crate::shemos::Shemos::AsWritten,
        )
        .expect("quotes");
        assert_eq!(again.packet.text, first.packet.text);
        // And it can be asked a third time: the range came back on the packet.
        assert_eq!(again.packet.range, first.packet.range);
    }

    #[test]
    fn a_quote_with_no_range_recorded_comes_back_whole() {
        // A packet written by a Girsa older than the field. Whole is the only
        // honest answer — nobody knows what was highlighted — and it must not
        // be an error.
        let sefer = shulchan_arukh();
        let reference: girsa_ref::Ref = "girsa:shulchan-arukh/orach-chayim/1:1"
            .parse()
            .expect("a ref");
        let sent = quote(
            &sefer,
            &reference,
            None,
            None,
            CiteStyle::HebrewFull,
            Pointing::Plain,
            crate::shemos::Shemos::AsWritten,
        )
        .expect("quotes");
        assert_eq!(sent.packet.text, "יתגבר כארי לעמוד בבקר לעבודת בוראו");
    }

    #[test]
    fn a_packet_with_a_range_and_no_words_still_reads_and_says_it_was_regenerated() {
        // Issue #64 as it was filed: a packet carrying a range and no words.
        // It still reads — the offsets are what the document recorded, and
        // throwing it away would be a second fault — but nothing can check
        // those offsets, so the result says the words were regenerated.
        let sefer = shulchan_arukh();
        let reference: girsa_ref::Ref = "girsa:shulchan-arukh/orach-chayim/1:1"
            .parse()
            .expect("a ref");
        let sent = quote(
            &sefer,
            &reference,
            Some(Range {
                from: 0,
                to: Some(10),
            }),
            None,
            CiteStyle::HebrewFull,
            Pointing::Plain,
            crate::shemos::Shemos::AsWritten,
        )
        .expect("quotes");
        assert_eq!(sent.packet.text, "יתגבר כארי");
        let why = sent.trouble.expect("an old packet says how it was quoted");
        assert!(why.contains("regenerated"), "{why}");
        assert!(why.contains("could not be checked"), "{why}");
    }

    #[test]
    fn a_whole_place_from_an_old_packet_carries_no_trouble() {
        // The other shape an old packet can have: no partial range at all. The
        // whole place is what the reference names, so there is no unverified
        // slice to warn about. Ordinary hand-written citations look the same
        // and must stay quiet.
        let sefer = shulchan_arukh();
        let reference: girsa_ref::Ref = "girsa:shulchan-arukh/orach-chayim/1:1"
            .parse()
            .expect("a ref");
        let sent = quote(
            &sefer,
            &reference,
            Some(Range::all()),
            None,
            CiteStyle::HebrewFull,
            Pointing::Plain,
            crate::shemos::Shemos::AsWritten,
        )
        .expect("quotes");
        assert!(sent.trouble.is_none(), "{:?}", sent.trouble);
    }

    #[test]
    fn a_span_regenerates_both_of_its_ends() {
        // `Ref::to()` was not read at all: a quote of two se'ifim came back as
        // its first se'if, with no error to say the rest had been dropped.
        let sefer = shulchan_arukh();
        let whole = sent(&Selection::run(id(1), id(2)), Pointing::Plain);
        let reference = whole.packet.reference().expect("a ref");
        assert!(reference.is_span());
        let again = quote(
            &sefer,
            &reference,
            None,
            None,
            CiteStyle::HebrewFull,
            Pointing::Plain,
            crate::shemos::Shemos::AsWritten,
        )
        .expect("quotes");
        assert_eq!(again.packet.text, whole.packet.text);
        assert!(again.packet.text.contains(char::from(10)));
    }

    #[test]
    fn a_span_whose_far_end_is_missing_is_refused_and_not_shortened() {
        let sefer = shulchan_arukh();
        let reference: girsa_ref::Ref = "girsa:shulchan-arukh/orach-chayim/1:1-1:99"
            .parse()
            .expect("a ref");
        assert!(matches!(
            quote(
                &sefer,
                &reference,
                None,
                None,
                CiteStyle::HebrewFull,
                Pointing::Plain,
                crate::shemos::Shemos::AsWritten
            ),
            Err(SendError::NoSuchPlace { .. })
        ));
    }

    #[test]
    fn an_address_the_sefer_does_not_have_is_refused_and_not_rounded() {
        let sefer = shulchan_arukh();
        let reference: girsa_ref::Ref = "girsa:shulchan-arukh/orach-chayim/1:99"
            .parse()
            .expect("a ref");
        assert!(matches!(
            quote(
                &sefer,
                &reference,
                None,
                None,
                CiteStyle::HebrewFull,
                Pointing::Plain,
                crate::shemos::Shemos::AsWritten
            ),
            Err(SendError::NoSuchPlace { .. })
        ));
    }

    #[test]
    fn a_highlight_of_nothing_is_refused_rather_than_sent_empty() {
        let selection = Selection {
            from: id(1),
            to: id(1),
            from_char: 4,
            to_char: Some(4),
        };
        assert_eq!(
            send(
                &shulchan_arukh(),
                &selection,
                CiteStyle::HebrewShort,
                Pointing::Plain,
                crate::shemos::Shemos::AsWritten,
                None
            )
            .err(),
            Some(SendError::Empty)
        );
    }

    #[test]
    fn a_segment_from_another_sefer_is_refused_rather_than_guessed_at() {
        let stranger: SegmentId = "girsa:bavli/berakhot/2a:1#1".parse().expect("an id");
        assert_eq!(
            send(
                &shulchan_arukh(),
                &Selection::whole(stranger),
                CiteStyle::HebrewShort,
                Pointing::Plain,
                crate::shemos::Shemos::AsWritten,
                None
            )
            .err(),
            Some(SendError::NotHere("girsa:bavli/berakhot/2a:1#1".into()))
        );
    }

    #[test]
    fn the_three_flavours_are_three_ways_of_saying_one_thing() {
        // The promise of the layered clipboard: paste anywhere and get
        // something sane, paste into Ksav and get everything.
        let sent = sent(&Selection::whole(id(1)), Pointing::Plain);
        for flavour in [&sent.plain, &sent.html] {
            assert!(flavour.contains("יתגבר כארי"), "{flavour}");
            assert!(flavour.contains(sent.display()), "{flavour}");
        }
        assert!(sent.packet.text.contains("יתגבר כארי"));
        assert_eq!(sent.packet.display, sent.display());
    }
    #[test]
    fn a_sefer_that_holds_its_chalakim_says_which_one_in_hebrew() {
        // Driven in the real window: every line of the Tur read
        // `orach_chayim א' א'` in its margin and every line of the Arukh
        // HaShulchan read `orach_chaim א' ט"ו`. A Latin slug, set left to
        // right, inside a right-to-left Hebrew margin, on 6,005 and 25,265
        // lines — the two seforim a person reaches for beside a Shulchan Arukh.
        //
        // Both halves came out of the work's own schema, which nothing had read:
        // `אורח חיים` for the chelek, and `סימן`/`סעיף` for the levels under it.
        // `Work::he_sections` is empty here because a **branch** schema carries
        // `heSectionNames` on its leaves — `girsa-cite` counts 1,101 of
        // Sefaria's 6,595 in that shape.
        let sections = tur_sections();
        let tur = tur_work();
        let at: SegmentId = "girsa:tur/orach_chayim:1:1#9".parse().expect("an id");
        assert_eq!(
            printed_address_in(&tur, Some(&sections), &at, CiteStyle::HebrewFull),
            "אורח חיים סימן א' סעיף א'"
        );

        // A chelek is allowed to disagree with its neighbour about how it is
        // counted: the Tur's הקדמה is in פסקאות and its body in סימנים.
        let intro: SegmentId = "girsa:tur/orach_chayim:introduction:1#1"
            .parse()
            .expect("an id");
        assert_eq!(
            printed_address_in(&tur, Some(&sections), &intro, CiteStyle::HebrewFull),
            "אורח חיים הקדמה פסקה א'"
        );

        // A place that is **only** named sections — the row a table of contents
        // draws for the chelek itself. There is no address inside it to count,
        // and returning the id's own spelling here is the slug coming straight
        // back.
        let chelek: SegmentId = "girsa:tur/orach_chayim#9".parse().expect("an id");
        assert_eq!(
            printed_address_in(&tur, Some(&sections), &chelek, CiteStyle::HebrewFull),
            "אורח חיים"
        );

        // And with nothing read, it is exactly what it was — this decorates an
        // address and never refuses to print one.
        assert_eq!(
            printed_address_in(&tur, None, &at, CiteStyle::HebrewFull),
            printed_address(&tur, &at, CiteStyle::HebrewFull),
        );
    }

    #[test]
    fn a_flat_sefer_is_untouched_by_any_of_it() {
        // The Shulchan Arukh is four separate works and its schema is flat, so
        // `he_sections` has always been right for it. Nothing above may change
        // what it prints.
        let mut sa = tur_work();
        sa.slug = "shulchan-arukh/yoreh-deah".to_string();
        sa.he_sections = vec!["סימן".to_string(), "סעיף".to_string()];
        let at: SegmentId = "girsa:shulchan-arukh/yoreh-deah/1:1#1"
            .parse()
            .expect("an id");
        let sections = tur_sections();
        assert_eq!(
            printed_address_in(&sa, Some(&sections), &at, CiteStyle::HebrewFull),
            "סימן א' סעיף א'"
        );
        assert_eq!(
            printed_address(&sa, &at, CiteStyle::HebrewFull),
            "סימן א' סעיף א'"
        );
    }

    /// What a quote or a citation of a sefer that holds its chalakim says.
    ///
    /// The margin and the landing were taught this, and `/cite`, `/quote` and
    /// Ctrl+C were not: they went straight to `girsa_cite::about`, whose
    /// `Sefer` carries the root's `he_sections` — empty for every branch schema
    /// — so the Tur came out of the clipboard and the loopback as
    /// `טור orach_chayim א' א'`, a Latin slug in Hebrew text.
    #[test]
    fn a_quote_or_citation_from_a_branch_work_prints_the_chelek_and_its_siman_words() {
        let tur = tur_work();
        let sections = tur_sections();
        let point: Ref = "girsa:tur/orach_chayim:1:1".parse().expect("a ref");
        assert_eq!(
            cite_of_ref_in(&tur, Some(&sections), &point, CiteStyle::HebrewFull),
            "טור אורח חיים סימן א' סעיף א'"
        );
        let span: Ref = "girsa:tur/orach_chayim:1:1-orach_chayim:1:3"
            .parse()
            .expect("a ref");
        assert_eq!(
            cite_of_ref_in(&tur, Some(&sections), &span, CiteStyle::HebrewFull),
            "טור אורח חיים סימן א' סעיף א'-אורח חיים סימן א' סעיף ג'"
        );
        // A flat work is unchanged by the door: the same string `girsa_cite`
        // printed before this existed.
        let sa = shulchan_arukh();
        let reference: Ref = "girsa:shulchan-arukh/orach-chayim/1:2"
            .parse()
            .expect("a ref");
        assert_eq!(
            cite_of_ref_in(
                &sa.work,
                Some(sa.sections()),
                &reference,
                CiteStyle::HebrewFull
            ),
            cite(&about(&sa.work), &reference, CiteStyle::HebrewFull)
        );
    }

    #[test]
    fn a_selection_copied_from_a_branch_work_carries_the_printed_citation() {
        use girsa_corpus::import::{Segment, SegmentKind};

        let dir = std::env::temp_dir().join(format!("girsa-sending-tur-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a directory");
        let schema = dir.join("Tur.json");
        std::fs::write(&schema, tur_schema_text()).expect("the schema writes");

        let mut work = tur_work();
        work.schema = Some(schema);
        let id: SegmentId = "girsa:tur/orach_chayim:1:1#9".parse().expect("an id");
        let segments = vec![Segment {
            id: id.clone(),
            kind: SegmentKind::Text,
            text: "יתגבר כארי".to_string(),
            anchors: Vec::new(),
        }];
        let open = Open::new(work, segments).with_sections_from(&dir);
        let sent = send(
            &open,
            &Selection::whole(id),
            CiteStyle::HebrewFull,
            Pointing::Plain,
            crate::shemos::Shemos::AsWritten,
            None,
        )
        .expect("sends");
        assert_eq!(sent.display(), "טור אורח חיים סימן א' סעיף א'");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The Tur's catalogue entry, as the corpus records it: no `he_sections`,
    /// because its schema branches.
    fn tur_work() -> Work {
        Work {
            slug: "tur".to_string(),
            he_title: "טור".to_string(),
            en_title: "Tur".to_string(),
            categories: vec!["Halakhah".to_string(), "Tur".to_string()],
            order: Vec::new(),
            source: girsa_corpus::work::Source::Sefaria,
            origin: std::path::PathBuf::new(),
            schema: None,
            he_sections: Vec::new(),
            author: None,
            era: None,
            comp_date: None,
            version: None,
            commentary_on: Vec::new(),
            representations: Vec::new(),
        }
    }

    fn tur_schema_text() -> String {
        serde_json::json!({
            "schema": {
                "title": "Tur",
                "heTitle": "טור",
                "nodes": [{
                    "key": "Orach Chaim",
                    "title": "Orach Chayim",
                    "heTitle": "אורח חיים",
                    "nodes": [
                        { "title": "Introduction", "heTitle": "הקדמה",
                          "heSectionNames": ["פסקה"] },
                        { "title": "default", "heTitle": "",
                          "heSectionNames": ["סימן", "סעיף"] },
                    ],
                }],
            }
        })
        .to_string()
    }

    fn tur_sections() -> girsa_corpus::sections::Sections {
        girsa_corpus::sections::Sections::of(&tur_schema_text()).expect("it reads")
    }

    #[test]
    fn the_prepared_addresser_answers_exactly_like_the_per_call_formatter() {
        let work = Work {
            slug: "tur/orach_chayim".into(),
            he_title: "טור".into(),
            en_title: "Tur".into(),
            categories: Vec::new(),
            order: Vec::new(),
            source: girsa_corpus::work::Source::Sefaria,
            origin: std::path::PathBuf::new(),
            schema: None,
            author: None,
            era: None,
            comp_date: None,
            version: None,
            he_sections: Vec::new(),
            commentary_on: Vec::new(),
            representations: Vec::new(),
        };
        let sections = tur_sections();
        let ids: [SegmentId; 3] = [
            "girsa:tur/orach_chayim:orach_chayim:1:1#1"
                .parse()
                .expect("id"),
            "girsa:tur/orach_chayim:orach_chayim:intro:3#2"
                .parse()
                .expect("id"),
            "girsa:tur/orach_chayim:orach_chayim:1#3"
                .parse()
                .expect("id"),
        ];
        let addresser = Addresser::new(&work, Some(&sections));
        for id in &ids {
            for style in [
                CiteStyle::HebrewFull,
                CiteStyle::HebrewShort,
                CiteStyle::English,
            ] {
                assert_eq!(
                    addresser.whole(id, style),
                    printed_address_in(&work, Some(&sections), id, style),
                    "whole {} {:?}",
                    id,
                    style
                );
                assert_eq!(
                    addresser.split(id, style),
                    printed_address_split_in(&work, Some(&sections), id, style),
                    "split {} {:?}",
                    id,
                    style
                );
            }
        }
    }
}
