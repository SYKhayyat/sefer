//! Turning any way a human writes a citation into a canonical ref.
//!
//! Offline, local, and — the part that matters — **never a guess**.
//!
//! # The rule
//!
//! spec.md §4.3 and BUILDER.md rule 6: *ambiguity is surfaced as a choice,
//! never resolved silently*. A wrong ref is worse than no ref everywhere in
//! this system, because a wrong ref does not look wrong. It resolves, it opens
//! a page, and the page is the wrong one — and if it has been written into a
//! Ksav document, it is wrong in a printed sefer.
//!
//! So [`Resolution`] has three arms and the middle one is not a failure mode.
//! `או"ח` genuinely means the Orach Chayim of the Shulchan Arukh *and* of the
//! Tur *and* of a hundred sets of responsa. The honest answer is all of them.
//!
//! # What it reads
//!
//! ```text
//! שו"ע או"ח א' א'          gershayim, Hebrew numerals
//! שוע אוח סימן א סעיף א     no gershayim at all
//! רמב"ם הל' תפילה פ"ד ה"א   rabbinic shorthand, label-and-number in one token
//! ברכות ב.                  daf, printed notation
//! ברכות ב ע"א               daf, written out
//! Berakhot 2a               Sefaria's own
//! Shulchan Arukh, Orach Chayim 1:1
//! סעיף ה                    partial, against where the reader is standing
//! ```

use crate::address::{Address, Level};
use crate::lexicon::Lexicon;
use crate::numerals;
use crate::reference::Ref;
use girsa_hebrew::normalize;

/// What a citation turned out to be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resolution {
    /// One work, one place. Safe to follow without asking.
    Exact(Ref),
    /// Several places it could equally be. **Always** shown to the reader as a
    /// choice; never narrowed by picking the first.
    Ambiguous(Vec<Ref>),
    /// Nothing in the lexicon matched. Better than a wrong answer.
    Unresolved,
}

impl Resolution {
    /// The single ref, if there is exactly one.
    #[must_use]
    pub fn exact(&self) -> Option<&Ref> {
        match self {
            Self::Exact(r) => Some(r),
            _ => None,
        }
    }

    /// Every candidate, however many there are.
    #[must_use]
    pub fn candidates(&self) -> &[Ref] {
        match self {
            Self::Exact(r) => std::slice::from_ref(r),
            Self::Ambiguous(rs) => rs,
            Self::Unresolved => &[],
        }
    }

    fn from_candidates(mut refs: Vec<Ref>) -> Self {
        refs.sort();
        refs.dedup();
        match refs.len() {
            0 => Self::Unresolved,
            1 => Self::Exact(refs.remove(0)),
            _ => Self::Ambiguous(refs),
        }
    }
}

/// Where the reader currently is, for completing a partial citation.
///
/// This is the only context the resolver is allowed to use, and it is allowed
/// because the reader supplied it by being there: "see se'if 5" while standing
/// in Orach Chayim siman 1 means `1:5` and cannot mean anything else.
#[derive(Debug, Clone, Default)]
pub struct Context {
    pub work: Option<Vec<String>>,
    pub address: Option<Address>,
}

/// Resolve a citation as written.
#[must_use]
pub fn resolve(lexicon: &Lexicon, citation: &str) -> Resolution {
    resolve_in_context(lexicon, citation, &Context::default())
}

/// Which of the two readings of a level word this pass is taking.
///
/// A level word followed by a number is read as a **label** — `סימן א'` is
/// siman one, and the word carries no address of its own. That is right almost
/// always, and there is one population where it is wrong: a work whose schema
/// names a section by exactly that word. `עטרת זקנים` has a section called
/// `שער`, so `עטרת זקנים שער א'` is its first paragraph — and read as a label
/// it is perek א' of the body instead, which is a real place and the wrong one.
///
/// Nothing here can tell those apart, because telling them apart needs the
/// schema and this crate has never had one. So both readings are available and
/// **the caller that holds the schema chooses**: see
/// [`resolve_labels_as_names`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reading {
    /// A level word before a number is a label, and is dropped. The reading
    /// every caller has always had.
    Labelled,
    /// A level word is part of the name of a section, wherever it stands.
    Named,
}

/// Resolve a citation, completing a partial one against where the reader is.
#[must_use]
pub fn resolve_in_context(lexicon: &Lexicon, citation: &str, context: &Context) -> Resolution {
    resolve_reading(lexicon, citation, context, Reading::Labelled, &[], &[])
}

/// The same citation, read as though every level word were part of a name.
///
/// **A second opinion for a caller that has the schema**, and nothing else. It
/// is not a better reading and it must not be preferred blindly: on
/// `שו"ע או"ח סימן א'` it says `סימן` names a section, which no schema will
/// match — so a caller that checks its answer against a schema gets nothing
/// back and keeps the ordinary reading.
///
/// It exists because the ordinary reading is **lossy**. The label word is gone
/// from the address by the time anybody holding a schema sees it, so
/// `girsa_corpus::sections` cannot ask *is `שער` a section of this sefer* — it
/// has nothing left to ask about. Measured on Girsa's shelf: 166 chalakim of
/// 7,627 land somewhere real and wrong for want of that word.
///
/// The rule the caller applies is the schema's and not a guess: take this
/// reading when the word is **not** one of the level names this work's schema
/// uses, and **is** the title of one of its sections.
#[must_use]
pub fn resolve_labels_as_names(lexicon: &Lexicon, citation: &str, context: &Context) -> Resolution {
    resolve_reading(lexicon, citation, context, Reading::Named, &[], &[])
}

/// The same citation, with the section titles of the work's schema known.
///
/// **A second opinion for a caller that has the schema**, like
/// [`resolve_labels_as_names`], and for the same reason.
///
/// The whitespace grammar cannot tell a named level that holds a numeral from
/// a named level followed by a numbered one: `Part 2:12:1` and
/// `Exodus 27:20:1` are the same shape of tokens, and the first is three
/// levels while the second is four. Only the schema knows which titles its
/// sections have. A caller that has read it passes them here, and a run of
/// tokens that spells one of those titles is kept as a single named level.
///
/// Without the names the reading is exactly what [`resolve_in_context`] gives.
#[must_use]
pub fn resolve_with_section_names(
    lexicon: &Lexicon,
    citation: &str,
    context: &Context,
    sections: &[String],
) -> Resolution {
    resolve_reading(lexicon, citation, context, Reading::Labelled, sections, &[])
}

/// The same citation, with the work's own level vocabulary known.
///
/// The vocabulary is the ordered list of level names a work's schema uses —
/// `["סימן", "סעיף"]` for the Shulchan Arukh, `["פרק", "הלכה"]` for the
/// Mishneh Torah, `["דף", "עמוד"]` for the Bavli. It settles two readings
/// the resolver's grammar cannot tell from the tokens alone: whether a
/// gershayim token that can be both a numeral and a label is labelling the
/// level the schema uses, and whether two numerals after a title name a daf
/// and its amud.
#[must_use]
pub fn resolve_with_level_words(
    lexicon: &Lexicon,
    citation: &str,
    context: &Context,
    levels: &[String],
) -> Resolution {
    resolve_reading(lexicon, citation, context, Reading::Labelled, &[], levels)
}

fn resolve_reading(
    lexicon: &Lexicon,
    citation: &str,
    context: &Context,
    reading: Reading,
    known: &[String],
    level_words: &[String],
) -> Resolution {
    let typed = as_typed(citation);
    // A citation quoted or bracketed in prose arrives with its wrappers on.
    let citation = trim_token_punctuation(typed.trim());
    if citation.is_empty() {
        return Resolution::Unresolved;
    }

    // Something already canonical resolves to itself. This is the paste path:
    // a ref copied out of a Ksav document has to come back unchanged.
    if let Ok(parsed) = citation.parse::<Ref>() {
        return Resolution::Exact(parsed);
    }

    let words: Vec<&str> = citation.split_whitespace().collect();
    if words.is_empty() {
        return Resolution::Unresolved;
    }

    // Longest title first. `שו"ע או"ח` has to beat `שו"ע`, or every citation
    // into Orach Chayim resolves to the whole Shulchan Arukh.
    let max_title_words = words.len().min(lexicon.longest_variant_words());
    for take in (1..=max_title_words).rev() {
        let title = words[..take].join(" ");
        let works = lexicon.lookup(&title);
        if works.is_empty() {
            continue;
        }

        let rest = words[take..].join(" ");
        let span = if rest.trim().is_empty() {
            None
        } else {
            match parse_span(&rest, reading, known, level_words) {
                Some(s) => Some(s),
                // Text after the title that is not an address. Falling back to
                // a ref for the whole sefer would silently drop it and open the
                // work at its first page — `ברכות שבת` would resolve, look
                // fine, and be somewhere the reader never asked for. A shorter
                // title might still explain the whole string, so keep looking.
                None => continue,
            }
        };
        let refs = works
            .into_iter()
            .map(|work| {
                let path: Vec<String> = work.slug.split('/').map(str::to_string).collect();
                // A partial address is completed against the reader's place
                // only in the sefer the reader is standing in. A citation that
                // names another sefer says where it points on its own:
                // `Berakhot 2a` while standing in Orach Chayim 121:3 is
                // Berakhot 2a, not Berakhot 121:2a.
                let here = if context.work.as_deref() == Some(path.as_slice()) {
                    context.address.as_ref()
                } else {
                    None
                };
                match (&span, here) {
                    (Some((from, Some(to))), Some(here)) => {
                        Ref::span(path, completed_in_context(from.clone(), here), to.clone())
                    }
                    (Some((from, Some(to))), None) => Ref::span(path, from.clone(), to.clone()),
                    (Some((from, None)), Some(here)) => {
                        Ref::point(path, completed_in_context(from.clone(), here))
                    }
                    (Some((from, None)), None) => Ref::point(path, from.clone()),
                    (None, _) => Ref::whole_work(path),
                }
            })
            .collect();
        return Resolution::from_candidates(refs);
    }

    // `מסכת ברכות` and `גמ' ברכות` name `ברכות`. Only asked once no title
    // matched the words as written, so a sefer really called by them keeps them.
    let head = normalize(words[0]);
    if words.len() > 1 && WORDS_BEFORE_A_NAME.iter().any(|w| normalize(w) == head) {
        let rest = words[1..].join(" ");
        let found = resolve_reading(lexicon, &rest, context, reading, known, level_words);
        if found != Resolution::Unresolved {
            return found;
        }
    }

    // No title at all. If the reader is standing in a sefer, a bare address is
    // a citation into it — "see se'if 5".
    if let (Some(work), Some(here)) = (&context.work, &context.address) {
        if let Some((from, to)) = parse_span(citation, reading, known, level_words) {
            return Resolution::Exact(match to {
                // The range survives: the reader asked for a span, and dropping
                // its end would open only the first place it names.
                Some(to) => Ref::span(work.clone(), completed_in_context(from, here), to),
                None => Ref::point(work.clone(), completed_in_context(from, here)),
            });
        }
    }

    Resolution::Unresolved
}

/// Said in front of a sefer's name without being part of it.
const WORDS_BEFORE_A_NAME: [&str; 3] = ["מסכת", "גמ'", "גמרא"];

/// What was typed or pasted, without what the keyboard or the paste added:
/// direction marks, and a gershayim typed as two gereshes (`ע''א`, which the
/// numeral reader took for a number in the thousands).
fn as_typed(citation: &str) -> String {
    let mut out = String::with_capacity(citation.len());
    for c in citation
        .chars()
        .filter(|c| !girsa_hebrew::is_bidi_control(*c))
    {
        if girsa_hebrew::is_geresh(c)
            && out.chars().next_back().is_some_and(girsa_hebrew::is_geresh)
        {
            out.pop();
            out.push('\u{05F4}');
        } else {
            out.push(c);
        }
    }
    out
}

/// Complete a partial address against where the reader is standing.
///
/// Only a plain number is a partial in the sense spec.md §4.3 means — "see
/// se'if 5" while standing in siman 1. A daf is a complete address of its own,
/// and completing `ב.` against a context of `121:3` turns it into the
/// siman-and-se'if `121:2a`, a place that does not exist and resolves anyway.
fn completed_in_context(partial: Address, here: &Address) -> Address {
    if partial
        .levels()
        .iter()
        .all(|level| level.as_number().is_some())
    {
        partial.completed_against(here)
    } else {
        partial
    }
}

/// Read an address, or a range of two.
///
/// `Exodus 1:1-6:1` is one citation covering a parsha, and the corpus is full
/// of them — Sefaria's link CSVs address whole sedras this way. A quote is a
/// range (spec.md §4.2), so a resolver that only reads points cannot express
/// half of what it is handed.
fn parse_span(
    rest: &str,
    reading: Reading,
    known: &[String],
    level_words: &[String],
) -> Option<(Address, Option<Address>)> {
    // A hyphen is a range separator *only if the side after it is addressed
    // entirely by number*. It is also an ordinary character in a section name —
    // `שער חמישי - שער ייחוד המעשה`, `כסלו-טבת` — and splitting those tears a
    // name in half and loses the citation. Try the range reading, and fall back
    // rather than fail.
    //
    // The rule is [`crate::reference`]'s rule, asked rather than restated, so
    // what this hands back is what the parser gives back when it is read out of
    // a document again. The asymmetry is the corpus's: `Abarbanel on Torah,
    // Exodus 27:20:1-14` opens on a *named* level, because a commentary on
    // Chumash is divided by book before anything numbered, and 11,806 distinct
    // citations here are shaped that way. The closing end is either written
    // short and numeric (`…1-14`, `33b:21-22`) or names the same sections the
    // start names and then counts (`Exodus:27:20:1-Exodus:27:20:5`) — the shape
    // `girsa-cite` prints for a span that opens on a named section. Without
    // the second case that printed citation was read as one point with a level
    // called `1-Exodus`, which is a different ref with the same spelling.
    for (at, mark) in rest.match_indices(crate::reference::RANGE_MARKS) {
        let (from, to) = rest.split_at(at);
        // `ב ע"א-ע"ב`: the far end names a side of the daf the near end named.
        if let Some(span) = to_the_other_side(
            parse_address(from, reading, known, level_words),
            &to[mark.len()..],
        ) {
            return Some(span);
        }
        let (Some(from), Some(to)) = (
            parse_address(from, reading, known, level_words),
            parse_address(&to[mark.len()..], reading, known, level_words),
        ) else {
            continue;
        };
        let split =
            crate::reference::numbered(&to) || crate::reference::same_named_head(&from, &to);
        if !split {
            continue;
        }
        return Some(if from == to {
            (from, None)
        } else {
            (from, Some(to))
        });
    }
    Some((parse_address(rest, reading, known, level_words)?, None))
}

/// The span from a daf to the side of it that `to` names, when `to` is an
/// amud written out and nothing else.
fn to_the_other_side(from: Option<Address>, to: &str) -> Option<(Address, Option<Address>)> {
    let to = normalize(to);
    let (_, amud) = AMUD_MARKERS.iter().find(|(marker, _)| *marker == to)?;
    let from = from?;
    let (last, head) = from.levels().split_last()?;
    let daf = last.as_str();
    if crate::daf::parse(daf).as_deref() != Some(daf) {
        return None;
    }
    let mut levels = head.to_vec();
    levels.push(Level::canonical(format!(
        "{}{amud}",
        daf.trim_end_matches(['a', 'b'])
    )));
    let to = Address::new(levels);
    Some(if from == to {
        (from, None)
    } else {
        (from, Some(to))
    })
}

/// Words that name a division rather than being part of the address.
///
/// `סימן א' סעיף ב'` carries the same information as `א':ב'`; the labels tell a
/// person which level is which and tell this function nothing, because the
/// order already does.
///
/// # Where the list comes from
///
/// **Measured, not thought of.** Sefaria's 6,595 schemas name their levels in
/// `heSectionNames`, and across all of them there are exactly 42 distinct
/// words. Those are the words `girsa-cite` prints a citation with, so a word
/// the formatter writes and this function cannot read is a citation the system
/// prints and cannot follow. `שורה` — Sefaria's name for the segment inside a
/// daf, 242 nodes — was missing, and `ברכות דף ב. שורה א'` resolved to
/// `2a:שורה:1`: three levels, one of them a word, and it resolved.
///
/// Multi-word names (`סעיף קטן`, `מצות עשה`) are listed by their parts, because
/// the matching is per token.
///
/// # The five that are deliberately absent
///
/// `תורה`, `תלמוד`, `ספר`, `תפילה` and `מדרש` are all level names in some
/// schema and all of them are how seforim are *called*. A title is matched
/// before the address, so they are usually safe — but where the lexicon knows
/// only a prefix of the title, skipping them turns the rest of the name into
/// nothing and the citation lands on the whole sefer instead of saying it did
/// not understand. Kept as named levels, which is the more honest failure.
///
/// `שער הגמול - רמב"ן` is a node's *title* rather than a level word, and is
/// left alone for the same reason.
const SECTION_WORDS: [&str; 45] = [
    // Hebrew, as the schemas print them.
    "סימן",
    "סעיף",
    "קטן",
    "פרק",
    "פסקה",
    "פירוש",
    "פרשנות",
    "הלכה",
    "הלכות",
    "משנה",
    "תוספתא",
    "דף",
    "עמוד",
    "שורה",
    "פסוק",
    "פרשה",
    "חלק",
    "כרך",
    "מצוה",
    "דרוש",
    "מאמר",
    "כלל",
    "תשובה",
    "שורש",
    "שער",
    "אות",
    "מזמור",
    "רמז",
    "נתיב",
    "חדר",
    "קובץ",
    "פיוט",
    "הדרן",
    "סיפור",
    // English, from the same schemas' `sectionNames`.
    "siman",
    "seif",
    "chapter",
    "halakhah",
    "halacha",
    "daf",
    "mishnah",
    "verse",
    "paragraph",
    "comment",
    "line",
];

/// The same words in the form a token is compared in.
///
/// Normalized once rather than written normalized: `סעיף` normalizes to
/// `סעיפ`, and a hand-normalized list is a list that drifts the first time
/// somebody adds a word with a final letter in it. When it drifted, the word
/// fell through to the numeral reader and `סעיף` became 220, so
/// `שוע אוח סימן א סעיף א` resolved to `160:1:220:1` — four levels, all wrong,
/// and it resolved.
static SECTION_WORD_SET: std::sync::LazyLock<std::collections::BTreeSet<String>> =
    std::sync::LazyLock::new(|| SECTION_WORDS.iter().map(|w| normalize(w)).collect());

/// Does this word **label** the number after it, rather than name something?
///
/// `חלק`, `סימן`, `פרק` do; `ברכות` and `הרשב"א` do not. The five that a reader
/// would expect here and will not find — `תורה`, `תלמוד`, `ספר`, `תפילה`,
/// `מדרש` — are absent on purpose, and [`SECTION_WORDS`] says why.
///
/// **Public so that nobody writes the list down twice.** A caller outside this
/// crate reading citations out of a file has to make the same distinction, and
/// the comment on [`SECTION_WORD_SET`] is the record of what a second, drifting
/// copy of this list costs: `סעיף` fell through to the numeral reader, became
/// 220, and `שוע אוח סימן א סעיף א` resolved to four levels that were all
/// wrong. A copy in another repository is that bug with a longer fuse.
///
/// The comparison is the normalized one, so a final letter, a geresh or nikud
/// do not make it a different word.
#[must_use]
pub fn is_section_word(word: &str) -> bool {
    SECTION_WORD_SET.contains(&normalize(word))
}

/// Abbreviated labels, recognised **only when the token carries a geresh**.
///
/// `סי'` is siman and `פ'` is perek. Bare, they are the numbers 60 and 80, and
/// a se'if 60 is an ordinary thing to cite — so the geresh is what makes the
/// difference and it is required.
///
/// `ה` is deliberately absent: `ה'` is halacha *and* the number 5, and se'if 5
/// is far commoner than a bare halacha marker.
const SECTION_ABBREVIATIONS: [&str; 6] = ["סי", "סע", "הל", "מס", "עמ", "פ"];

/// How a Gemara marks which side of the daf, as its own word.
///
/// `ברכות ב ע"א` is three tokens, and the third belongs to the second. Read
/// separately, `ע"א` sums to 71 and the citation resolves to Berakhot 2:71.
const AMUD_MARKERS: [(&str, char); 2] = [("ע\"א", 'a'), ("ע\"ב", 'b')];

/// Single letters that label the level they are attached to.
///
/// `פ"ד` is perek 4 and `ה"א` is halacha 1 — the label and the number share one
/// token. Read as a plain numeral, `פ"ד` is 84, and the citation lands on a
/// perek that does not exist.
///
/// Only single letters, and only these: `קכ"א` is 121 and must stay 121, so a
/// two-letter head is never a label.
const LABEL_LETTERS: [char; 5] = ['פ', 'ה', 'ס', 'ד', 'מ'];

/// Whether a token reads as a **numbered** level on its own.
///
/// The three branches of the loop below that produce a number, asked as a
/// question instead of taken as an answer — so a label word can look at what
/// follows it before deciding it is labelling anything. See [`parse_address`],
/// where that decision is made and why it has to be.
fn is_numbered(token: &str) -> bool {
    crate::daf::parse(token).is_some()
        || split_label_and_number(token).is_some()
        || numerals::parse(token).is_some()
}

/// Whether one token is a level word, in the form a token is compared in.
fn is_label_word(token: &str) -> bool {
    // A token that reads as a daf is a daf, not a level word. `רמז.` is daf
    // 247a printed the way a sefer prints it, and the letters also spell the
    // section word `רמז`; treating it as a label dropped the daf entirely.
    if crate::daf::parse(token).is_some() {
        return false;
    }
    let normalized = normalize(token);
    let had_geresh = normalized.ends_with('\'') || normalized.ends_with('"');
    let bare = normalized.trim_end_matches(['\'', '"']);
    SECTION_WORD_SET.contains(bare)
        || (had_geresh
            && SECTION_ABBREVIATIONS.contains(&bare)
            // `פ'` is also the canonical spelling of 80. A numeral is not a
            // label: the formatter prints siman 80 as `פ'`.
            && numerals::parse(token).is_none())
}

/// Join a run of tokens that spells one of the work's section titles into one
/// token, so it reaches the address reader as the single named level it is.
///
/// `Part 2` is a real section title, and the ordinary grammar reads it as two
/// levels: the name `Part` and the number 2. So does `Exodus 27`, which is two
/// levels — no rule about the tokens alone can tell them apart. Only the
/// schema knows its own section titles, so a caller that has them passes them
/// in (see [`resolve_with_section_names`]). Longest title first, so a title
/// is not cut short by a shorter one it begins with.
fn join_known_names(tokens: Vec<String>, known: &[String]) -> Vec<String> {
    if known.is_empty() || tokens.len() < 2 {
        return tokens;
    }
    let names: Vec<Vec<String>> = known
        .iter()
        .map(|name| {
            name.split_whitespace()
                .map(normalize)
                .filter(|word| !word.is_empty())
                .collect::<Vec<_>>()
        })
        .filter(|name| name.len() >= 2)
        .collect();
    if names.is_empty() {
        return tokens;
    }
    let normalized: Vec<String> = tokens.iter().map(|token| normalize(token)).collect();
    let mut out = Vec::with_capacity(tokens.len());
    let mut at = 0;
    while at < tokens.len() {
        let longest = names
            .iter()
            .filter(|name| {
                at + name.len() <= tokens.len() && normalized[at..at + name.len()] == name[..]
            })
            .map(|name| name.len())
            .max();
        match longest {
            Some(len) => {
                out.push(tokens[at..at + len].join(" "));
                at += len;
            }
            None => {
                out.push(tokens[at].clone());
                at += 1;
            }
        }
    }
    out
}

/// Read whatever address is left after the title has been taken off.
fn parse_address(
    rest: &str,
    reading: Reading,
    known: &[String],
    level_words: &[String],
) -> Option<Address> {
    // Otzaria writes a daf's amud after a comma with a space: `ב, א`. That is
    // one address with a space inside it, so tokenising first tore it into two
    // numbers (`2:1`) before the daf reader was ever asked. Ask it about the
    // whole address first.
    // A daf at the head of an address followed by another level: `ב, א:1` is
    // daf 2a, segment 1, and `ב.:א` is daf 2a, se'if 1. The comma form was
    // known to the daf reader only as the whole address, so anything after it
    // made the daf reader refuse the whole and the token splitter tear the
    // amud off into a level of its own.
    //
    // A chain of these used to be one recursive call per daf. A citation a
    // person writes has one or two; a string from a file or a script can be
    // thousands of levels long, and an overflow aborts the process. The loop
    // consumes the chain without stack.
    //
    // #138: it must also be linear in the chain's length. Both the whole-rest
    // daf check and `daf_prefix` used to run over the entire remaining string
    // once per level, which is quadratic. The whole-rest check is only worth
    // asking when what is left could still be one daf at all, and `daf_prefix`
    // now stops as soon as the head is longer than any daf can be.
    let mut levels: Vec<Level> = Vec::new();
    let mut rest = rest;
    let (mut hebrew_left, mut alnum_left) = daf_signals(rest);
    loop {
        let can_be_one_daf =
            hebrew_left <= MOST_DAF_HEBREW_LETTERS && alnum_left <= MOST_DAF_ASCII_ALNUM;
        let whole = if can_be_one_daf {
            crate::daf::parse(rest.trim())
        } else {
            None
        };
        if let Some(daf) = whole {
            levels.push(Level::canonical(daf));
            return Some(Address::new(levels));
        }
        let Some((daf, after)) = daf_prefix(rest) else {
            break;
        };
        let consumed = &rest[..rest.len() - after.len()];
        let (used_hebrew, used_alnum) = daf_signals(consumed);
        hebrew_left = hebrew_left.saturating_sub(used_hebrew);
        alnum_left = alnum_left.saturating_sub(used_alnum);
        levels.push(Level::canonical(daf));
        rest = after.trim_start_matches([':', ' ', '\t']);
        if rest.is_empty() {
            return Some(Address::new(levels));
        }
    }
    // A section name is usually several words — `שער ייחוד המעשה` is one
    // level, not three. Words accumulate here and become a single level when a
    // numbered one arrives after them.
    let mut pending_name: Vec<String> = Vec::new();

    macro_rules! flush_name {
        () => {
            if !pending_name.is_empty() {
                levels.push(Level::canonical(pending_name.join(" ")));
                pending_name.clear();
            }
        };
    }

    let tokens = split_tokens(rest);
    let tokens = join_known_names(tokens, known);
    let mut skipped = 0usize;
    if level_words.first().is_some_and(|name| is_daf_level(name)) {
        if let Some((daf, took)) = leading_daf(&tokens) {
            levels.push(Level::canonical(daf));
            skipped = took;
        }
    }
    for (nth, token) in tokens.iter().enumerate() {
        if nth < skipped {
            continue;
        }
        let token = token.trim();
        if token.is_empty() {
            continue;
        }

        let normalized = normalize(token);
        let had_geresh = normalized.ends_with('\'') || normalized.ends_with('"');
        let bare = normalized.trim_end_matches(['\'', '"']);

        // **A label word labels the number after it, and where there is no
        // number after it, it is part of a name.**
        //
        // This used to skip the word unconditionally, and the cost was 2,125
        // chalakim of Girsa's shelf. Half the level words on the list are also
        // the first word of the *name* of a level: `הלכות ברכות` is what the
        // Avudraham's schema calls that section, and `שער ייחוד המעשה` is what
        // Chovos HaLevavos calls one of its. Stripping the head handed back
        // `ברכות` and `ייחוד המעשה`, which are names no schema has — and the
        // citation then failed to land, or landed somewhere else, with nothing
        // saying which had happened.
        //
        // Looking ahead one token settles it without knowing anything about the
        // schema, because the two readings differ in exactly that place.
        // `סימן א` is a label and a number; `הלכות ברכות` is two words of one
        // name. Every citation in `the_words_the_corpus_uses_for_a_level_are_read_as_labels`
        // is the first shape, which is what makes this safe: a label with a
        // number after it is still a label.
        // `ס"ק` is se'if katan when a siman stands before it and a number
        // after it.
        if normalized == "ס\"ק"
            && !levels.is_empty()
            && tokens
                .get(nth + 1)
                .is_some_and(|next| is_numbered(next.trim()))
        {
            continue;
        }

        // A token the daf reader accepts is a daf and nothing else: `רמז.`
        // (daf 247a) normalizes to `רמז`, which is also a section word, and
        // the label branch used to eat it before the daf branch ever saw it.
        let is_label = crate::daf::parse(token).is_none()
            && (SECTION_WORD_SET.contains(bare)
                || (had_geresh
                    && SECTION_ABBREVIATIONS.contains(&bare)
                    && numerals::parse(token).is_none()));
        if is_label {
            // Under `Reading::Named` a level word is never a label — that is
            // the whole of the second reading, and it is one line because the
            // branch below already knows how to treat one as the head of a
            // name.
            if matches!(reading, Reading::Labelled) {
                // A level word labels the number after it, and a level name
                // can be more than one word: `סעיף קטן ג'` is se'if katan 3,
                // not a section called `סעיף`. So the lookahead walks the
                // whole run of level words and asks whether a number follows
                // it. Only then is every word in the run a label.
                let mut after = nth + 1;
                while after < tokens.len() && is_label_word(tokens[after].trim()) {
                    after += 1;
                }
                if after == tokens.len() || is_numbered(tokens[after].trim()) {
                    continue;
                }
            } else if tokens.get(nth + 1).is_none() {
                // A trailing level word names nothing under either reading.
                continue;
            }
            // A label with a *word* after it: it is the head of a name and not
            // a label at all. It must go on `pending_name` and not fall
            // through, because what is below it is the numeral reader — and
            // every one of these words is also a number. `סעיף` reads as 220,
            // which is how `שוע אוח סימן א סעיף א` once resolved to
            // `160:1:220:1`: four levels, all wrong, and it resolved.
            pending_name.push(token.to_string());
            continue;
        }

        // `ע"א` is not a level of its own — it says which side of the daf the
        // *previous* level named.
        if let Some(amud) = AMUD_MARKERS
            .iter()
            .find(|(marker, _)| *marker == normalized)
            .map(|(_, amud)| *amud)
        {
            // `ע"א` is both the written-out amud and the numeral 71, and
            // `ע"ב` is both amud beis and 72. It is an amud only when there
            // is a daf before it to attach to: `ברכות ב ע"א` is daf 2a, while
            // `סימן ע"א` (and a bare `ברכות ע"א`) is siman 71. With no
            // level before it there is nothing to pop, and this used to fail
            // the whole citation; with an ordinary number before it, the
            // number was turned into a daf nobody asked for.
            if let Some(daf) = levels
                .last()
                .and_then(Level::as_number)
                .filter(|daf| *daf >= 2)
            {
                levels.pop();
                levels.push(Level::canonical(format!("{daf}{amud}")));
                continue;
            }
        }

        // A daf keeps its amud, and `ב.` must be seen before the full stop is
        // trimmed off as punctuation.
        if let Some(daf) = crate::daf::parse(token) {
            flush_name!();
            levels.push(Level::canonical(daf));
            continue;
        }

        if let Some(n) = label_or_number(
            token,
            tokens.get(nth + 1).map(String::as_str),
            levels.len(),
            level_words,
        ) {
            flush_name!();
            levels.push(Level::number(n));
            continue;
        }

        // A named section. Not every level is a number: a commentary on Chumash
        // is divided by book, so Sefaria writes `Avi Ezer, Numbers 10:2:1` and
        // Otzaria writes `אבי עזר, במדבר, י, ב, א` — the `במדבר` is a section of
        // the work, not part of its title. A dictionary is divided by headword,
        // so `A Dictionary of the Talmud, אֱגוֹד 1` has one for a level too.
        //
        // Accepted **only when a numbered level follows it**, which is what
        // tells a section apart from a loose word: `ברכות שבת` has nothing
        // after the `שבת`, and reading it as a section would invent a place the
        // reader never asked for. Whether the section exists is settled at
        // lookup, where a missing one fails visibly rather than resolving to
        // somewhere else.
        pending_name.push(token.to_string());
    }

    // A name with nothing numbered after it is not a section — it is a word the
    // title match did not eat. `ברכות שבת` ends here, and reading the `שבת` as
    // a section would invent a place the reader never asked for.
    //
    // **Under `Reading::Named` it is kept**, and that is not a softening of the
    // rule: the rule is *this crate cannot tell a section from a stray word*,
    // and the second reading exists for a caller who can, because it holds the
    // schema. `שיג ושיח; מהדורה עברית אודות המחבר` names a section and no
    // number, and there are 56 chalakim on Girsa's shelf addressed that way
    // with nothing numbered anywhere in them. A caller that checks the name
    // against the schema and drops it when it does not match is asking a
    // question this reading can answer; nobody else may use it.
    if !pending_name.is_empty() {
        if matches!(reading, Reading::Labelled) {
            return None;
        }
        flush_name!();
    }

    (!levels.is_empty()).then(|| Address::new(levels))
}

/// Split an address into tokens, keeping a word-final colon attached.
///
/// A colon does two jobs and they have to be told apart:
///
/// ```text
/// 2a:1     Sefaria's separator, between two levels of one address
/// ב:       the amud, the second side of daf ב
/// ```
///
/// Splitting on every colon turns `ברכות ב:` into `ב` and nothing, and the
/// citation resolves to daf 2 with no side — off by one page, silently. So a
/// colon at the end of a whitespace-delimited word stays with the word, and
/// only an interior one separates.
fn split_tokens(rest: &str) -> Vec<String> {
    let mut out = Vec::new();
    for raw in rest.split_whitespace() {
        let word = trim_token_punctuation(raw);
        if word.is_empty() {
            continue;
        }
        if word.ends_with(':') || word.ends_with('.') {
            out.push(word.to_string());
            continue;
        }
        out.extend(
            word.split([':', ','])
                .filter(|p| !p.is_empty())
                .map(str::to_string),
        );
    }
    out
}

/// Strip the punctuation a citation wears when it sits inside prose.
///
/// A citation pasted from a sentence arrives as `(Berakhot 2a).` or
/// `Shulchan Arukh, Orach Chayim 1:1.` The bracket and the sentence's full
/// stop are not part of the address: left on, `2a)` and `1:1.` fell through to
/// the named-level branch and the citation did not resolve at all. A full stop
/// or colon is kept only where it is notation — `ב.` is daf 2a and `ב:` is daf
/// 2b — because those marks are the daf's own spelling.
fn trim_token_punctuation(word: &str) -> &str {
    let mut s = word.trim_start_matches(['(', '[', '{', '"', '“', '”', '‘', '’', '\'', '`']);
    while let Some(last) = s.chars().next_back() {
        let head = &s[..s.len() - last.len_utf8()];
        match last {
            ')' | ']' | '}' | '"' | '“' | '”' | '`' | ',' | ';' | '!' | '?' => s = head,
            '‘' | '’' | '\'' => {
                // A geresh at the end of a Hebrew word is a numeral mark
                // (`א'`, `סי'`), not a closing quotation mark.
                if head
                    .chars()
                    .next_back()
                    .is_some_and(girsa_hebrew::is_hebrew_letter)
                {
                    break;
                }
                s = head;
            }
            '.' | ':' => {
                // Look at the last token, not the whole citation: an
                // abbreviated title carries its own geresh, and `ב"ק ב:` is
                // still a daf with a side even though the word before it holds
                // a gershayim.
                let last_word = s.split_whitespace().next_back().unwrap_or(s);
                if crate::daf::parse(last_word).is_some() {
                    break;
                }
                // `2a.` and `1:1.` are a daf or an address followed by a full
                // stop; `Introduction.` is a section name and keeps its dot.
                if crate::daf::parse(stem_of(last_word)).is_some()
                    || stem_of(last_word)
                        .chars()
                        .any(|c| c.is_ascii_digit() || c == ':' || c == '"' || c == '\'')
                {
                    s = head;
                } else {
                    break;
                }
            }
            _ => break,
        }
    }
    s
}

/// Strip the `.` or `:` off a word to see the level before the mark.
fn stem_of(word: &str) -> &str {
    word.strip_suffix(['.', ':']).unwrap_or(word)
}

/// The greatest number of Hebrew letters a daf can be written with.
///
/// A canonical numeral below a thousand is at most five letters (999 is
/// `תתקצט`, five), a thousands notation joins two such halves, and the
/// written-out amud marker (`ע"א`) adds two letters: twelve in all. A longer
/// head cannot parse as a daf, so the prefix scan does not need to ask about
/// it (#138).
const MOST_DAF_HEBREW_LETTERS: usize = 12;

/// The greatest number of ASCII alphanumerics a daf can carry. Sefaria's
/// notation is a `u32` plus an amud letter, at most eleven characters, with
/// room to spare for leading zeroes.
const MOST_DAF_ASCII_ALNUM: usize = 32;

fn add_daf_signal(c: char, hebrew: &mut usize, ascii_alnum: &mut usize) {
    if girsa_hebrew::is_hebrew_letter(c) {
        *hebrew += 1;
    } else if c.is_ascii_alphanumeric() {
        *ascii_alnum += 1;
    }
}

/// How many Hebrew letters and ASCII alphanumerics a string holds, the two
/// things a daf must have few of to be a daf at all.
fn daf_signals(s: &str) -> (usize, usize) {
    let mut hebrew = 0usize;
    let mut ascii_alnum = 0usize;
    for c in s.chars() {
        add_daf_signal(c, &mut hebrew, &mut ascii_alnum);
    }
    (hebrew, ascii_alnum)
}

/// The longest head of an address that the daf reader accepts, with what
/// follows it. The comma form is the reason it exists: `ב, א:1` is one daf and
/// a segment, but the whole string is not a daf and the comma was taken away
/// before the daf reader was asked.
///
/// Scans forward and keeps the last qualifying split, which is the same
/// longest head the old reverse scan returned. It stops once the prefix holds
/// more Hebrew letters or alphanumerics than a daf can, so each level of a
/// repeated chain costs a bounded scan instead of reading the whole remainder
/// again (#138).
fn daf_prefix(rest: &str) -> Option<(String, &str)> {
    let mut best: Option<(String, &str)> = None;
    let mut hebrew = 0usize;
    let mut ascii_alnum = 0usize;
    let mut chars = rest.char_indices();
    if let Some((_, first)) = chars.next() {
        add_daf_signal(first, &mut hebrew, &mut ascii_alnum);
    }
    for (at, ch) in chars {
        if hebrew > MOST_DAF_HEBREW_LETTERS || ascii_alnum > MOST_DAF_ASCII_ALNUM {
            break;
        }
        let after = &rest[at..];
        let separated =
            after.is_empty() || after.starts_with(':') || after.starts_with(char::is_whitespace);
        let prefix = rest[..at].trim_end();
        // `3:1` is level 3, level 1; the colon is a separator, not the amud
        // mark of daf 3b. A daf prefix in the printed notation has Hebrew
        // letters (or Sefaria's `a`/`b` suffix), never a bare ASCII number.
        let not_bare_number = !stem_of(prefix).chars().all(|ch| ch.is_ascii_digit());
        if separated && not_bare_number {
            best = crate::daf::parse(prefix).map(|daf| (daf, after));
        }
        add_daf_signal(ch, &mut hebrew, &mut ascii_alnum);
    }
    best
}

/// A number written as a Hebrew numeral, with or without its marks, or as
/// ASCII digits.
fn number_token(token: &str) -> Option<u32> {
    numerals::parse(token).or_else(|| token.trim().parse::<u32>().ok())
}

fn is_daf_level(name: &str) -> bool {
    let normal = normalize(name);
    let bare = normal.trim_matches(['\'', '"']);
    bare == normalize("דף") || bare.eq_ignore_ascii_case("daf")
}

fn is_amud_word(token: &str) -> bool {
    let normal = normalize(token);
    let bare = normal.trim_matches(['\'', '"']);
    bare == normalize("עמוד") || bare.eq_ignore_ascii_case("amud")
}

/// A daf and its amud written as two numerals after a title whose first level
/// is a daf: `ברכות ב ב`, `ברכות ב, ב`, `ברכות דף ב עמוד ב`.
fn leading_daf(tokens: &[String]) -> Option<(String, usize)> {
    let mut at = 0;
    if tokens.get(at).is_some_and(|token| is_daf_level(token)) {
        at += 1;
    }
    let first = tokens.get(at)?;
    if crate::daf::parse(first).is_some() {
        return None;
    }
    let daf = number_token(first)?;
    if daf < 2 {
        return None;
    }
    at += 1;
    let next = tokens.get(at)?;
    if let Some(amud) = AMUD_MARKERS
        .iter()
        .find(|(marker, _)| *marker == normalize(next))
        .map(|(_, amud)| *amud)
    {
        return Some((format!("{daf}{amud}"), at + 1));
    }
    let after_label = if is_amud_word(next) {
        at += 1;
        tokens.get(at)?
    } else {
        next
    };
    let amud = match number_token(after_label)? {
        1 => 'a',
        2 => 'b',
        _ => return None,
    };
    Some((format!("{daf}{amud}"), at + 1))
}

/// Whether a one-letter label such as `פ` names the level the schema calls
/// `name`.
fn label_fits_level(letter: char, name: &str) -> bool {
    let normal = normalize(name);
    let bare = normal.trim_matches(['\'', '"']);
    let names: &[&str] = match letter {
        'פ' => &["פרק", "perek", "chapter"],
        'ה' => &["הלכה", "הלכות", "halacha", "halakhah"],
        'ס' => &["סימן", "siman", "סעיף", "seif"],
        'ד' => &["דף", "daf", "דיבור", "דבור"],
        'מ' => &["משנה", "mishnah", "מאמר"],
        _ => &[],
    };
    names
        .iter()
        .any(|candidate| normalize(candidate).trim_matches(['\'', '"']) == bare)
}

/// Read a token that is either a label-and-number (`פ"ד`, perek 4) or a
/// canonical numeral that happens to start with one of the label letters
/// (`מ"ב`, 42).
///
/// `מ"ב`, `ס"ד` and `פ"ה` are ordinary simanim — 42, 64 and 85 — and reading
/// them as labels turned every one of them into siman 2, 4 and 5: `שו"ע
/// או"ח מ"ב סעיף א'` resolved to `2:1`. A label token is kept only when the
/// next token is itself a label-and-number that cannot be a numeral (`ה"א`,
/// halacha 1), which is the perek-halacha chain `פ"ד ה"א`.
///
/// When the caller supplies the work's own level vocabulary, it settles the
/// reading: `פ"ט ה"א` in the Shulchan Arukh is siman 89, se'if 1, because the
/// work's levels are `סימן` and `סעיף` and neither `פ` nor `ה` names them;
/// in the Mishneh Torah the same letters are perek 4 (or 84), halacha 1. The
/// two labels are kept only if both name the levels the work uses.
fn label_or_number(
    token: &str,
    next: Option<&str>,
    level: usize,
    level_words: &[String],
) -> Option<u32> {
    match (split_label_and_number(token), numerals::parse(token)) {
        (Some(label), Some(number)) => {
            if next.is_some_and(is_label_only) {
                if let (Some(word), Some(next_word)) =
                    (level_words.get(level), level_words.get(level + 1))
                {
                    let label_letter = split_label_letter(token);
                    let next_letter = next.and_then(split_label_letter);
                    let both_fit = label_letter
                        .is_some_and(|letter| label_fits_level(letter, word))
                        && next_letter.is_some_and(|letter| label_fits_level(letter, next_word));
                    if both_fit {
                        Some(label)
                    } else {
                        Some(number)
                    }
                } else {
                    Some(label)
                }
            } else {
                Some(number)
            }
        }
        (Some(label), None) => Some(label),
        (None, Some(number)) => Some(number),
        (None, None) => None,
    }
}

/// A token that can only be read as a label-and-number, like `ה"א` = halacha 1.
fn is_label_only(token: &str) -> bool {
    crate::daf::parse(token).is_none()
        && split_label_and_number(token).is_some()
        && numerals::parse(token).is_none()
}

/// `פ"ד` → 4. `קכ"א` → None, because its head is two letters and it is 121.
fn split_label_and_number(token: &str) -> Option<u32> {
    let (_, number) = split_label_letter_and_number(token)?;
    Some(number)
}

fn split_label_letter(token: &str) -> Option<char> {
    split_label_letter_and_number(token).map(|(letter, _)| letter)
}

fn split_label_letter_and_number(token: &str) -> Option<(char, u32)> {
    let normalized = normalize(token);
    let (head, tail) = normalized.split_once('"')?;
    let mut head_chars = head.chars();
    let label = head_chars.next()?;
    if head_chars.next().is_some() || !LABEL_LETTERS.contains(&label) {
        return None;
    }
    Some((label, numerals::parse_hebrew(tail)?))
}

#[cfg(test)]
mod tests {
    // A panic in a test is a failure report. The workspace bans these in
    // library code, where a panic would take the reader's window with it.
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::lexicon::Work;

    fn lexicon() -> Lexicon {
        let mut lex = Lexicon::default();
        lex.add(
            Work {
                slug: "shulchan-arukh/orach-chayim".into(),
                he_title: "שולחן ערוך, אורח חיים".into(),
                en_title: "Shulchan Arukh, Orach Chayim".into(),
            },
            &[
                "שולחן ערוך אורח חיים",
                "שו\"ע או\"ח",
                "שוע אוח",
                "או\"ח",
                "Shulchan Arukh, Orach Chayim",
                "S.A. O.C.",
            ],
        );
        lex.add(
            Work {
                slug: "tur/orach-chayim".into(),
                he_title: "טור, אורח חיים".into(),
                en_title: "Tur, Orach Chayim".into(),
            },
            &["טור או\"ח", "או\"ח"],
        );
        lex.add(
            Work {
                slug: "shulchan-arukh".into(),
                he_title: "שולחן ערוך".into(),
                en_title: "Shulchan Arukh".into(),
            },
            &["שולחן ערוך", "שו\"ע"],
        );
        lex.add(
            Work {
                slug: "shulchan-arukh/yoreh-deah".into(),
                he_title: "שולחן ערוך, יורה דעה".into(),
                en_title: "Shulchan Arukh, Yoreh De'ah".into(),
            },
            &["שולחן ערוך יורה דעה", "שו\"ע יו\"ד"],
        );
        lex.add(
            Work {
                slug: "bavli/berakhot".into(),
                he_title: "ברכות".into(),
                en_title: "Berakhot".into(),
            },
            &["ברכות", "Berakhot"],
        );
        lex.add(
            Work {
                slug: "mishneh-torah/tefilah".into(),
                he_title: "משנה תורה, הלכות תפילה".into(),
                en_title: "Mishneh Torah, Tefilah".into(),
            },
            &["רמב\"ם הל' תפילה", "משנה תורה הלכות תפילה"],
        );
        lex
    }

    fn resolved(citation: &str) -> String {
        match resolve(&lexicon(), citation) {
            Resolution::Exact(r) => r.to_string(),
            Resolution::Ambiguous(rs) => {
                format!("AMBIGUOUS({})", rs.len())
            }
            Resolution::Unresolved => "UNRESOLVED".into(),
        }
    }

    #[test]
    fn gershayim_or_not_reaches_the_same_place() {
        assert_eq!(
            resolved("שו\"ע או\"ח א' א'"),
            "girsa:shulchan-arukh/orach-chayim/1:1"
        );
        assert_eq!(
            resolved("שוע אוח סימן א סעיף א"),
            "girsa:shulchan-arukh/orach-chayim/1:1"
        );
    }

    #[test]
    fn the_longest_title_wins() {
        // `שו"ע או"ח` must beat `שו"ע`, or every citation into Orach Chayim
        // resolves to the whole Shulchan Arukh and lands on siman 1.
        assert_eq!(
            resolved("שו\"ע או\"ח קכ\"א ג'"),
            "girsa:shulchan-arukh/orach-chayim/121:3"
        );
        assert_eq!(resolved("שו\"ע קכ\"א"), "girsa:shulchan-arukh/121");
    }

    #[test]
    fn rabbinic_shorthand_reads_the_label_and_the_number_out_of_one_token() {
        assert_eq!(
            resolved("רמב\"ם הל' תפילה פ\"ד ה\"א"),
            "girsa:mishneh-torah/tefilah/4:1"
        );
    }

    #[test]
    fn the_second_reading_keeps_the_level_word_and_the_ordinary_one_does_not() {
        // `שער` is a level word, so `שער א'` is gate one and the word is
        // dropped — right almost everywhere, and wrong in a sefer whose schema
        // calls a section `שער`. This crate cannot tell those apart, because
        // telling them apart needs the schema. So the caller that has one can
        // ask for the other reading.
        //
        // Measured on Girsa's shelf before this existed: **166 of 7,627
        // chalakim** landed on a real place that was the wrong place, and the
        // word that would have said so was gone before anything with a schema
        // saw the address.
        let named = |citation: &str| match resolve_labels_as_names(
            &lexicon(),
            citation,
            &Context::default(),
        ) {
            Resolution::Exact(r) => r.to_string(),
            Resolution::Ambiguous(rs) => format!("AMBIGUOUS({})", rs.len()),
            Resolution::Unresolved => "UNRESOLVED".into(),
        };

        assert_eq!(resolved("ברכות שער א'"), "girsa:bavli/berakhot/1");
        assert_eq!(named("ברכות שער א'"), "girsa:bavli/berakhot/שער:1");

        // **The ordinary reading is untouched**, which is the whole safety of
        // this: a second function, and not a change to the one every caller
        // already has.
        assert_eq!(
            resolved("שו\"ע או\"ח סימן קכ\"א סעיף ג'"),
            "girsa:shulchan-arukh/orach-chayim/121:3"
        );
        // And the second reading of that same citation is nonsense, on purpose
        // and visibly: no schema has a section called `סימן`, so a caller that
        // checks its answer against one keeps the reading above.
        assert_eq!(
            named("שו\"ע או\"ח סימן קכ\"א סעיף ג'"),
            "girsa:shulchan-arukh/orach-chayim/סימן:121:סעיף:3"
        );

        // A trailing level word addresses nothing under either reading — there
        // is no number for it to label and no name for it to be the head of.
        assert_eq!(named("ברכות ב. שורה"), resolved("ברכות ב. שורה"));
    }

    #[test]
    fn the_words_the_corpus_uses_for_a_level_are_read_as_labels() {
        // Not a list somebody thought of: these are the distinct
        // `heSectionNames` across Sefaria's 6,595 schemas, which is what
        // `girsa-cite` prints a citation with. A word the formatter writes and
        // the resolver cannot read is a citation this system prints and cannot
        // follow — see `girsa-cite`'s round-trip test, which is what found
        // `שורה` missing here.
        assert_eq!(resolved("ברכות דף ב. שורה א'"), "girsa:bavli/berakhot/2a:1");
        assert_eq!(
            resolved("שו\"ע או\"ח סימן קכ\"א סעיף ג'"),
            "girsa:shulchan-arukh/orach-chayim/121:3"
        );
        // `פסקה` is the commonest of the 42 by a distance — 18,793 nodes.
        assert_eq!(resolved("ברכות פסקה ג'"), "girsa:bavli/berakhot/3");
        // `אות` is how a nosei keilim is cited, and it was missing too.
        assert_eq!(resolved("ברכות אות ה'"), "girsa:bavli/berakhot/5");
        assert_eq!(
            resolved("ברכות חלק ב' פירוש ד'"),
            "girsa:bavli/berakhot/2:4"
        );
    }

    #[test]
    fn a_multi_word_level_word_before_a_number_is_one_label() {
        // Mishnah Berurah's schema calls its two levels `סימן` and `סעיף קטן`,
        // and `girsa-cite` prints both words. `קטן` is also on the level-word
        // list, so the one-token lookahead took it for a label on its own and
        // left `סעיף` as a named level — `121:סעיף:3` instead of `121:3`.
        assert_eq!(
            resolved("ברכות סימן קכ\"א סעיף קטן ג'"),
            "girsa:bavli/berakhot/121:3"
        );
        assert_eq!(resolved("ברכות סעיף קטן ג'"), "girsa:bavli/berakhot/3");
    }

    #[test]
    fn a_level_word_at_the_head_of_a_name_is_part_of_the_name() {
        // **The 2,125.** Girsa measured how many of its shelf's chalakim a
        // typed mareh makom lands on, and this was the largest single reason
        // the rest did not: half the words on `SECTION_WORDS` are also the
        // first word of the *name* of a section, and the head was being taken
        // off before the name was looked up.
        //
        // `הלכות ברכות` is what the Avudraham's schema calls that section, and
        // `ברכות` is a name it does not have. Nothing said so — the citation
        // failed to land, or landed elsewhere, and both looked the same from
        // outside.
        //
        // The rule is one token of lookahead: a label labels the number after
        // it, and a word after it means it was never a label.
        assert_eq!(
            resolved("ברכות הלכות ברכות ג'"),
            "girsa:bavli/berakhot/הלכות ברכות:3"
        );
        // The same shape with the level word Chovos HaLevavos uses.
        assert_eq!(
            resolved("ברכות שער הבחינה ב'"),
            "girsa:bavli/berakhot/שער הבחינה:2"
        );

        // **The one this could not reach, and now does.**
        //
        // `שער ייחוד המעשה` is another of that sefer's sections, and it used to
        // resolve to `38:המעשה:2`. The lookahead asks *is the next token a
        // number*, and `ייחוד` is י-י-ח-ו-ד: 10, 10, 8, 6, 4, which never goes
        // back up — so it was a legal numeral by the only rule `parse_hebrew`
        // had. This was asserted here as a limit of the layer, on the reasoning
        // that telling a name from a numeral needs a lexicon.
        //
        // **That reasoning was wrong, and the counter-example was in the sum.**
        // Thirty-eight is written `ל"ח`. A numeral is not merely a descending
        // run of letters, it is the *canonical* spelling of its own value, and
        // no canonical spelling reaches for a smaller letter when a bigger one
        // covers the amount. `parse_hebrew` checks that now, so `ייחוד` is a
        // word again and so is `יו"ד`, which used to arrive as twenty.
        assert_eq!(
            resolved("ברכות שער ייחוד המעשה ב'"),
            "girsa:bavli/berakhot/שער ייחוד המעשה:2"
        );
        // What is genuinely out of reach is narrower than it looked, and it is
        // pinned in `numerals`: `נח` is 50, 8, which is exactly how 58 is
        // written. A word spelled the way its own number is spelled cannot be
        // told from the number by any rule about spelling. *That* one needs a
        // lexicon; a name whose letters merely descend never did.

        // And the half of the rule that keeps every citation above working: a
        // label with a number after it is still a label, in all three of the
        // notations a number arrives in.
        assert_eq!(resolved("ברכות סימן ג'"), "girsa:bavli/berakhot/3");
        assert_eq!(resolved("ברכות דף ב."), "girsa:bavli/berakhot/2a");
        assert_eq!(
            resolved("רמב\"ם הל' תפילה פ\"ד ה\"א"),
            "girsa:mishneh-torah/tefilah/4:1"
        );

        // A label word must never reach the numeral reader, whichever branch
        // it leaves by. Every one of these words is also a number — `סעיף` is
        // 220 — and a citation that resolved through one of them would be four
        // levels of nonsense that looked like an address.
        // Refused, both ways round, which is the right answer: a citation
        // naming a level and no number has not named a place.
        assert_eq!(resolved("ברכות סעיף"), "UNRESOLVED");
        assert_eq!(resolved("ברכות הלכות סעיף"), "UNRESOLVED");
    }

    #[test]
    fn a_word_that_names_a_sefer_is_not_thrown_away_as_a_label() {
        // The other half of the same decision. `תורה`, `תלמוד`, `ספר`,
        // `מדרש` and `תפילה` all appear in the schemas as level names, and all
        // of them are how seforim are called. Skipping them would turn
        // `משנה תורה הלכות תפילה` into a citation of nothing in particular —
        // so they are deliberately not on the list, and a citation that uses
        // one as a section keeps it as a named level instead.
        assert_eq!(
            resolved("משנה תורה הלכות תפילה פ\"ד ה\"א"),
            "girsa:mishneh-torah/tefilah/4:1"
        );
        assert_eq!(resolved("ברכות תורה ג'"), "girsa:bavli/berakhot/תורה:3");
    }

    #[test]
    fn a_citation_wrapped_in_sentence_punctuation_is_still_read() {
        // Citations are written inside sentences. The closing bracket and the
        // sentence's full stop were left on the last token, which then fell
        // through to the named-level branch and resolved to nothing at all.
        for written in [
            "Berakhot 2a.",
            "Berakhot 2a;",
            "Berakhot 2a!",
            "Berakhot 2a?",
            "Berakhot 2a:",
            "(Berakhot 2a)",
            "[Berakhot 2a]",
            "\"Berakhot 2a\"",
        ] {
            assert_eq!(resolved(written), "girsa:bavli/berakhot/2a", "{written}");
        }
        assert_eq!(resolved("Berakhot 2a:1."), "girsa:bavli/berakhot/2a:1");
        assert_eq!(
            resolved("Berakhot 2a:1-2b:4."),
            "girsa:bavli/berakhot/2a:1-2b:4"
        );
        assert_eq!(
            resolved("Shulchan Arukh, Orach Chayim 1:1."),
            "girsa:shulchan-arukh/orach-chayim/1:1"
        );
        assert_eq!(
            resolved("Shulchan Arukh, Orach Chayim 1:1-3:1."),
            "girsa:shulchan-arukh/orach-chayim/1:1-3:1"
        );

        // A parenthesized daf must keep its amud: `(ב.)` was read as siman 2,
        // a real place and the wrong one.
        assert_eq!(resolved("ברכות (ב.)"), "girsa:bavli/berakhot/2a");
        assert_eq!(resolved("ברכות ב.;"), "girsa:bavli/berakhot/2a");
        assert_eq!(resolved("ברכות ב:"), "girsa:bavli/berakhot/2b");

        // A named level ending in a full stop keeps it.
        assert_eq!(
            resolved("ברכות ב. Introduction. ג'"),
            "girsa:bavli/berakhot/2a:Introduction.:3"
        );
    }

    #[test]
    fn a_daf_reads_in_every_notation() {
        for written in ["ברכות ב.", "ברכות ב ע\"א", "Berakhot 2a"] {
            assert_eq!(resolved(written), "girsa:bavli/berakhot/2a", "{written}");
        }
        assert_eq!(resolved("ברכות ב:"), "girsa:bavli/berakhot/2b");
    }

    #[test]
    fn a_long_chain_of_daf_prefixes_reads_without_recursing() {
        // Each `ב.:` is a daf and a level. A citation a person writes has one
        // or two of them; a string from anywhere else can be thousands long,
        // and one recursive call per daf overflowed the stack and aborted the
        // process instead of yielding a (nonsensical) ref.
        let levels = 96;
        let citation = format!("ברכות {}", "ב.:".repeat(levels));
        let r = resolve(&lexicon(), &citation);
        let exact = r.exact().expect("a chain of dafs is one address");
        assert_eq!(exact.from().depth(), levels);
    }

    #[test]
    fn a_long_chain_of_daf_prefixes_costs_linear_work() {
        // #138: the recursion was gone but the loop still re-read the whole
        // remaining chain at every level. Four times the chain must cost about
        // four times the work; quadratic re-reading costs sixteen.
        use std::time::{Duration, Instant};

        let lex = lexicon();
        let small = format!("ברכות {}", "ב.:".repeat(200));
        let large = format!("ברכות {}", "ב.:".repeat(800));

        let once = |citation: &str| -> (Duration, usize) {
            let began = Instant::now();
            let result = resolve(&lex, citation);
            let depth = result
                .exact()
                .expect("a chain of dafs is one address")
                .from()
                .depth();
            let elapsed = began.elapsed();
            let _ = std::hint::black_box(depth);
            (elapsed, depth)
        };

        let mut best_small: Option<Duration> = None;
        let mut best_large: Option<Duration> = None;
        for _ in 0..7 {
            let (small_time, small_depth) = once(&small);
            let (large_time, large_depth) = once(&large);
            assert_eq!(small_depth, 200);
            assert_eq!(large_depth, 800);
            if best_small.is_none_or(|had| small_time < had) {
                best_small = Some(small_time);
            }
            if best_large.is_none_or(|had| large_time < had) {
                best_large = Some(large_time);
            }
        }
        let small_time = best_small.expect("seven runs happened");
        let large_time = best_large.expect("seven runs happened");
        let ratio = large_time.as_secs_f64() / small_time.as_secs_f64().max(f64::MIN_POSITIVE);
        assert!(
            ratio < 12.0,
            "four times the chain cost {ratio:.1}x ({small_time:?} -> {large_time:?}); \
             linear is about 4x and quadratic is 16x"
        );
    }

    #[test]
    fn a_daf_in_otzarias_comma_notation_is_a_daf_and_not_two_levels() {
        // Otzaria writes the amud after a comma: `ברכות ב, א`. The daf reader
        // has always known this form, but the resolver split the address on
        // whitespace before it ever reached the daf reader — so `ב, א` came
        // out as siman 2, se'if 1: a real place, and the wrong one.
        for (written, want) in [
            ("ברכות ב, א", "girsa:bavli/berakhot/2a"),
            ("ברכות ב, ב", "girsa:bavli/berakhot/2b"),
            ("ברכות טו, א", "girsa:bavli/berakhot/15a"),
            ("ברכות (ב, א)", "girsa:bavli/berakhot/2a"),
        ] {
            assert_eq!(resolved(written), want, "{written}");
        }
    }

    #[test]
    fn a_daf_followed_by_another_level_keeps_its_amud() {
        // #72: the comma daf was read as a daf only when it was the whole
        // address; `ב, א:1` was split into three numbers and landed on 2:1:1.
        assert_eq!(resolved("ברכות ב, א:1"), "girsa:bavli/berakhot/2a:1");
        assert_eq!(resolved("ברכות ב, ב:3"), "girsa:bavli/berakhot/2b:3");
        assert_eq!(resolved("ברכות ב, א:1-3"), "girsa:bavli/berakhot/2a:1-3");
        // Other notations followed by a level keep the amud too.
        assert_eq!(resolved("ברכות ב.:א"), "girsa:bavli/berakhot/2a:1");
        assert_eq!(resolved("ברכות 2a:1"), "girsa:bavli/berakhot/2a:1");
    }

    #[test]
    fn the_works_level_vocabulary_settles_a_label_that_is_also_a_numeral() {
        // #71: `פ"ט ה"א` is siman 89, se'if 1 in the Shulchan Arukh, whose
        // levels are סימן and סעיף — not perek 9. The same letters in the
        // Mishneh Torah, whose levels are פרק and הלכה, are perek 4, halacha 1.
        let sefer = |written: &str| -> String {
            match resolve_with_level_words(
                &lexicon(),
                written,
                &Context::default(),
                &["סימן".to_string(), "סעיף".to_string()],
            ) {
                Resolution::Exact(r) => r.to_string(),
                Resolution::Ambiguous(rs) => format!("AMBIGUOUS({})", rs.len()),
                Resolution::Unresolved => "UNRESOLVED".into(),
            }
        };
        for (written, want) in [
            (
                "שו\"ע או\"ח פ\"ט ה\"א",
                "girsa:shulchan-arukh/orach-chayim/89:1",
            ),
            (
                "שו\"ע או\"ח מ\"ב ה\"א",
                "girsa:shulchan-arukh/orach-chayim/42:1",
            ),
            (
                "שו\"ע או\"ח ס\"א ה\"א",
                "girsa:shulchan-arukh/orach-chayim/61:1",
            ),
            (
                "שו\"ע או\"ח פ\"ד ה\"א",
                "girsa:shulchan-arukh/orach-chayim/84:1",
            ),
        ] {
            assert_eq!(sefer(written), want, "{written}");
        }
        assert_eq!(
            resolved("רמב\"ם הל' תפילה פ\"ד ה\"א"),
            "girsa:mishneh-torah/tefilah/4:1"
        );
        assert_eq!(
            resolve_with_level_words(
                &lexicon(),
                "רמב\"ם הל' תפילה פ\"ד ה\"א",
                &Context::default(),
                &["פרק".to_string(), "הלכה".to_string()],
            )
            .exact()
            .map(ToString::to_string)
            .as_deref(),
            Some("girsa:mishneh-torah/tefilah/4:1")
        );
    }

    #[test]
    fn a_daf_and_its_amud_written_as_two_numerals_need_the_works_vocabulary() {
        // F17: the same two numerals after a masechet are a daf and its amud;
        // after a work addressed by perek and mishnah they are still 2:2.
        let daf = ["דף".to_string(), "עמוד".to_string()];
        let read = |written: &str| -> String {
            match resolve_with_level_words(&lexicon(), written, &Context::default(), &daf) {
                Resolution::Exact(r) => r.to_string(),
                Resolution::Ambiguous(rs) => format!("AMBIGUOUS({})", rs.len()),
                Resolution::Unresolved => "UNRESOLVED".into(),
            }
        };
        for written in ["ברכות ב ב", "ברכות ב, ב", "ברכות דף ב עמוד ב"] {
            assert_eq!(read(written), "girsa:bavli/berakhot/2b", "{written}");
        }
        assert_eq!(read("ברכות ב ב א"), "girsa:bavli/berakhot/2b:1");
        assert_eq!(read("ברכות דף ב עמוד א"), "girsa:bavli/berakhot/2a");
        // Without the vocabulary the two numerals are still two levels.
        assert_eq!(resolved("ברכות ב ב"), "girsa:bavli/berakhot/2:2");
    }

    #[test]
    fn a_sefaria_style_ref_pasted_from_anywhere_resolves() {
        assert_eq!(
            resolved("Shulchan Arukh, Orach Chayim 1:1"),
            "girsa:shulchan-arukh/orach-chayim/1:1"
        );
        assert_eq!(resolved("Berakhot 2a"), "girsa:bavli/berakhot/2a");
    }

    #[test]
    fn a_canonical_ref_resolves_to_itself() {
        // The paste path: a ref copied out of a Ksav document comes back
        // unchanged rather than being re-derived and possibly re-decided.
        assert_eq!(
            resolved("girsa:bavli/berakhot/2a:1-2b:4"),
            "girsa:bavli/berakhot/2a:1-2b:4"
        );
    }

    #[test]
    fn a_citation_with_two_plausible_targets_is_never_silently_picked() {
        // The rule the whole crate exists to keep. או"ח is Orach Chayim in the
        // Shulchan Arukh and in the Tur, and no amount of cleverness makes one
        // of them the answer.
        let r = resolve(&lexicon(), "או\"ח סימן א");
        match &r {
            Resolution::Ambiguous(candidates) => {
                assert_eq!(candidates.len(), 2);
                let slugs: Vec<String> = candidates.iter().map(Ref::work_slug).collect();
                assert!(slugs.contains(&"shulchan-arukh/orach-chayim".to_string()));
                assert!(slugs.contains(&"tur/orach-chayim".to_string()));
            }
            other => panic!("expected a choice, got {other:?}"),
        }
        assert!(
            r.exact().is_none(),
            "an ambiguous resolution has no exact ref"
        );
    }

    #[test]
    fn duplicate_candidates_are_dropped_even_when_they_are_not_next_to_each_other() {
        let one: Ref = "girsa:bavli/berakhot/1:1".parse().expect("a ref");
        let two: Ref = "girsa:bavli/shabbat/1:1".parse().expect("a ref");
        match Resolution::from_candidates(vec![one.clone(), two.clone(), one.clone()]) {
            Resolution::Ambiguous(candidates) => {
                assert_eq!(candidates.len(), 2, "a repeat is one place: {candidates:?}");
                assert!(candidates.contains(&one));
                assert!(candidates.contains(&two));
            }
            other => panic!("expected a choice, got {other:?}"),
        }
    }

    #[test]
    fn a_partial_citation_completes_against_where_the_reader_is_standing() {
        let context = Context {
            work: Some(vec!["shulchan-arukh".into(), "orach-chayim".into()]),
            address: Address::parse("121:3"),
        };
        let r = resolve_in_context(&lexicon(), "סעיף ה", &context);
        assert_eq!(
            r.exact().map(ToString::to_string),
            Some("girsa:shulchan-arukh/orach-chayim/121:5".into())
        );
    }

    #[test]
    fn a_partial_span_completed_against_the_reader_keeps_its_end() {
        let context = Context {
            work: Some(vec!["shulchan-arukh".into(), "orach-chayim".into()]),
            address: Address::parse("121:3"),
        };
        let r = resolve_in_context(&lexicon(), "סעיף ה-ז", &context);
        assert_eq!(
            r.exact().map(ToString::to_string),
            Some("girsa:shulchan-arukh/orach-chayim/121:5-7".into()),
            "a bare range while standing in a sefer must not collapse to a point"
        );
    }

    #[test]
    fn a_citation_that_names_another_sefer_is_not_completed_against_the_readers_place() {
        // While standing in Orach Chayim 121:3, `Berakhot 2a` is Berakhot 2a.
        // Completed blindly against a two-level context address it became
        // `girsa:bavli/berakhot/121:2a` — a place-shaped thing that is not a
        // place, and that resolves.
        let context = Context {
            work: Some(vec!["shulchan-arukh".into(), "orach-chayim".into()]),
            address: Address::parse("121:3"),
        };
        for written in ["ברכות ב.", "ברכות 2a", "Berakhot 2a", "ברכות ב:"] {
            let r = resolve_in_context(&lexicon(), written, &context);
            let text = r.exact().map(ToString::to_string);
            assert!(
                text.as_deref()
                    .is_some_and(|t| t.starts_with("girsa:bavli/berakhot/")),
                "{written} landed on {text:?}"
            );
            assert!(
                !text.as_deref().unwrap_or_default().ends_with(":2a"),
                "{written} was completed against Orach Chayim: {text:?}"
            );
        }
        assert_eq!(
            resolve_in_context(&lexicon(), "Berakhot 2a", &context)
                .exact()
                .map(ToString::to_string),
            Some("girsa:bavli/berakhot/2a".into())
        );

        // A daf is a complete address of its own even in the same sefer, so
        // standing on 2a:1 and citing `ברכות ב.` is 2a and not `2a:2a`.
        let in_berakhot = Context {
            work: Some(vec!["bavli".into(), "berakhot".into()]),
            address: Address::parse("2a:1"),
        };
        assert_eq!(
            resolve_in_context(&lexicon(), "ברכות ב.", &in_berakhot)
                .exact()
                .map(ToString::to_string),
            Some("girsa:bavli/berakhot/2a".into())
        );

        // A plain number in the same sefer is still a partial.
        assert_eq!(
            resolve_in_context(&lexicon(), "שו\"ע או\"ח סעיף ה", &context)
                .exact()
                .map(ToString::to_string),
            Some("girsa:shulchan-arukh/orach-chayim/121:5".into())
        );
    }

    #[test]
    fn an_unknown_sefer_is_unresolved_rather_than_the_nearest_match() {
        assert_eq!(resolved("קרן אורה על נדרים ב."), "UNRESOLVED");
        assert_eq!(resolved(""), "UNRESOLVED");
    }

    #[test]
    fn a_word_in_the_address_position_is_refused_rather_than_read_as_a_number() {
        // Every Hebrew word is a number if you insist. `ברכות שבת` would be
        // Berakhot siman 702 to a resolver that summed whatever it was given.
        assert_eq!(resolved("ברכות שבת"), "UNRESOLVED");
    }

    #[test]
    fn the_resolver_never_hands_back_a_ref_it_cannot_write_down() {
        // A resolved ref is stored as text — in a Ksav document, in a link row.
        // If the text reads back as a *different* ref, the citation changes
        // meaning the next time it is opened, and nothing errors.
        //
        // `Part 2` is a real Sefaria node name, so a citation can genuinely put
        // a named level on both sides of a hyphen. Read as a range, the ref
        // printed `girsa:bavli/berakhot/Part:2-Part:3`, and *that* string is one
        // address with a level called `2-Part`. Two readings of one hyphen, in
        // two functions of one crate.
        let r = resolve(&lexicon(), "ברכות Part 2-Part 3");
        for candidate in r.candidates() {
            assert!(
                candidate.is_well_formed(),
                "{candidate} reads back as {:?}",
                candidate.to_string().parse::<Ref>()
            );
        }
        assert!(!r.candidates().is_empty(), "the citation still resolves");
    }

    #[test]
    fn a_section_title_holding_a_numeral_reads_back_when_the_schema_names_it() {
        // #110: `Part 2` is one named level, and the whitespace grammar split
        // it into the name `Part` and the number 2. No rule about the tokens
        // alone can tell that from `Exodus 27`, which is two levels, so the
        // title comes from the schema the caller has read.
        let reference: Ref = "girsa:bavli/berakhot/Part 2:12:1".parse().expect("a ref");
        assert!(reference.is_well_formed(), "{reference} does not read back");
        let names = vec!["Part 2".to_string()];
        for printed in [
            "Berakhot Part 2:12:1",
            "ברכות Part 2 י\"ב א'",
            "ברכות Part 2, י\"ב, א'",
        ] {
            let read = resolve_with_section_names(&lexicon(), printed, &Context::default(), &names);
            assert_eq!(
                read.exact().map(ToString::to_string),
                Some(reference.to_string()),
                "{printed}"
            );
        }
        // Without the schema's titles the plain resolver still reads the same
        // tokens as a name and a number — and still reads `Exodus 27` as two
        // levels, which is the case no schema-free rule can separate.
        assert_eq!(
            resolved("ברכות Exodus 27:20:1"),
            "girsa:bavli/berakhot/Exodus:27:20:1"
        );
    }

    #[test]
    fn a_span_whose_end_names_the_same_sections_as_its_start_is_a_span() {
        // `girsa-cite` prints a span that opens on a named section with the
        // section named at both ends. The ref reader already read that back
        // as a span; the resolver did not, and handed back a *point* with a
        // level called `1-Exodus` — a different ref that prints identically.
        let r = resolve(&lexicon(), "ברכות Exodus 27:20:1-Exodus 27:20:5");
        let exact = r.exact().expect("one place");
        let expected: Ref = "girsa:bavli/berakhot/Exodus:27:20:1-Exodus:27:20:5"
            .parse()
            .expect("a ref");
        assert!(exact.is_span(), "read as one point: {exact}");
        assert_eq!(exact, &expected);

        // The short numeric end keeps working.
        let short = resolve(&lexicon(), "ברכות Exodus 27:20:1-14");
        let exact = short.exact().expect("one place");
        assert!(exact.is_span());
        assert_eq!(exact.to_string(), "girsa:bavli/berakhot/Exodus:27:20:1-14");
    }

    #[test]
    fn a_range_written_with_an_en_dash_or_a_maqaf_is_a_range() {
        for written in [
            "Berakhot 2a\u{2013}4a",
            "Berakhot 2a\u{2014}4a",
            "Berakhot 2a\u{05BE}4a",
        ] {
            assert_eq!(resolved(written), "girsa:bavli/berakhot/2a-4a", "{written}");
        }
        assert_eq!(resolved("ברכות ב.\u{2013}ד."), "girsa:bavli/berakhot/2a-4a");
        // `כסלו-טבת` stays one named level whichever mark writes its hyphen.
        assert_eq!(
            resolved("ברכות כסלו\u{2013}טבת 5"),
            "girsa:bavli/berakhot/כסלו\u{2013}טבת:5"
        );

        // And the ref reader writes the same range back.
        let r: Ref = "girsa:bavli/berakhot/2a\u{2013}4a".parse().expect("a ref");
        assert!(r.is_span());
        assert_eq!(r.from().to_string(), "2a");
        assert_eq!(r.to().map(ToString::to_string).as_deref(), Some("4a"));
    }

    #[test]
    fn a_hyphenated_section_name_is_not_torn_in_half() {
        // `כסלו-טבת` is one section of one sefer. Split on the hyphen it is two
        // words, neither of which is an address, and the citation is lost.
        assert_eq!(
            resolved("ברכות כסלו-טבת 5"),
            "girsa:bavli/berakhot/כסלו-טבת:5"
        );
    }

    #[test]
    fn a_gershayim_numeral_that_starts_with_a_label_letter_is_a_number() {
        // מ"ב is 42, not perek 2; ס"ד is 64, not perek 4; פ"ה is 85, not
        // perek 5. Reading these as label-and-number tokens turned every such
        // siman into a different, real, wrong place.
        assert_eq!(
            resolved("שו\"ע או\"ח מ\"ב"),
            "girsa:shulchan-arukh/orach-chayim/42"
        );
        assert_eq!(
            resolved("שו\"ע או\"ח מ\"ב סעיף א'"),
            "girsa:shulchan-arukh/orach-chayim/42:1"
        );
        assert_eq!(
            resolved("שו\"ע או\"ח סימן ס\"ד"),
            "girsa:shulchan-arukh/orach-chayim/64"
        );
        assert_eq!(
            resolved("שו\"ע או\"ח ס\"ד סעיף א"),
            "girsa:shulchan-arukh/orach-chayim/64:1"
        );
        assert_eq!(
            resolved("שו\"ע או\"ח פ\"ה"),
            "girsa:shulchan-arukh/orach-chayim/85"
        );
        assert_eq!(
            resolved("שו\"ע או\"ח מ\"ט"),
            "girsa:shulchan-arukh/orach-chayim/49"
        );
        // The label chain `פ"ד ה"א` is still perek 4 halacha 1.
        assert_eq!(
            resolved("רמב\"ם הל' תפילה פ\"ד ה\"א"),
            "girsa:mishneh-torah/tefilah/4:1"
        );
    }

    #[test]
    fn a_single_letter_numeral_is_a_number_and_not_an_abbreviated_label() {
        // 80 is פ' — the only single-letter numeral that is also on the
        // abbreviation list (`פ'` for perek). `girsa-cite` prints siman 80 as
        // `פ'`, and the label branch dropped it, leaving `א'` as se'if 1.
        assert_eq!(
            resolved("שו\"ע או\"ח פ'"),
            "girsa:shulchan-arukh/orach-chayim/80"
        );
        assert_eq!(
            resolved("שו\"ע או\"ח פ', א'"),
            "girsa:shulchan-arukh/orach-chayim/80:1"
        );
        assert_eq!(
            resolved("שו\"ע או\"ח סימן פ' סעיף א'"),
            "girsa:shulchan-arukh/orach-chayim/80:1"
        );
        // An abbreviation that is not a numeral still labels.
        assert_eq!(
            resolved("שו\"ע או\"ח סי' פ'"),
            "girsa:shulchan-arukh/orach-chayim/80"
        );
    }

    #[test]
    fn a_daf_whose_letters_spell_a_section_word_is_a_daf() {
        // 247 is רמ"ז, and a daf prints it bare with its amud mark: `רמז.`.
        // The letters also happen to be the section word `רמז` (remez), and
        // the label branch dropped it as a label, leaving only the se'if.
        assert_eq!(resolved("ברכות רמז."), "girsa:bavli/berakhot/247a");
        assert_eq!(resolved("ברכות רמז. א'"), "girsa:bavli/berakhot/247a:1");
        assert_eq!(
            resolved("ברכות דף רמז. שורה א'"),
            "girsa:bavli/berakhot/247a:1"
        );
        assert_eq!(resolved("ברכות רמז:"), "girsa:bavli/berakhot/247b");
    }

    #[test]
    fn a_numeral_spelled_like_an_amud_word_is_still_a_number() {
        // 71 is ע"א and 72 is ע"ב — the same letters as the written-out amud.
        // With no daf before it the token is the number, not a side of a daf.
        assert_eq!(
            resolved("שו\"ע או\"ח ע\"א"),
            "girsa:shulchan-arukh/orach-chayim/71"
        );
        assert_eq!(
            resolved("שו\"ע או\"ח ע\"ב"),
            "girsa:shulchan-arukh/orach-chayim/72"
        );
        // And a longer siman whose spelling ends in those letters is a siman,
        // not daf 100a: 171 is קע"א.
        assert_eq!(
            resolved("שו\"ע או\"ח סימן קע\"א סעיף א'"),
            "girsa:shulchan-arukh/orach-chayim/171:1"
        );
        assert_eq!(
            resolved("שו\"ע או\"ח סימן רע\"ב"),
            "girsa:shulchan-arukh/orach-chayim/272"
        );
        // While the amud after a daf is still the amud.
        assert_eq!(resolved("ברכות ב ע\"א"), "girsa:bavli/berakhot/2a");
        assert_eq!(resolved("ברכות ב ע\"ב"), "girsa:bavli/berakhot/2b");
    }

    #[test]
    fn a_siman_in_the_eighties_is_a_siman_and_not_a_perek_label() {
        // #67: `פ"ט` is how siman 89 is written. Reading the head as a label
        // turned it into perek 9 — a place that exists and looks right.
        assert_eq!(
            resolved("שו\"ע יו\"ד פ\"ט:א"),
            "girsa:shulchan-arukh/yoreh-deah/89:1"
        );
        assert_eq!(
            resolved("שו\"ע יו\"ד פ\"ח:ב"),
            "girsa:shulchan-arukh/yoreh-deah/88:2"
        );
        let letters = ["א", "ב", "ג", "ד", "ה", "ו", "ז", "ח", "ט"];
        for (offset, tail) in letters.iter().enumerate() {
            let n = 81 + offset as u32;
            let citation = format!("שו\"ע יו\"ד פ\"{tail}:א");
            assert_eq!(
                resolved(&citation),
                format!("girsa:shulchan-arukh/yoreh-deah/{n}:1"),
                "{citation}"
            );
            assert!(
                !resolved(&citation).ends_with("/9:1"),
                "{citation} was read as perek 9"
            );
        }
        // The label reading itself is not removed: on a perakim work `פ"ד ה"א`
        // is still perek 4, halacha 1.
        assert_eq!(
            resolved("רמב\"ם הל' תפילה פ\"ד ה\"א"),
            "girsa:mishneh-torah/tefilah/4:1"
        );
    }

    #[test]
    fn a_two_letter_numeral_is_not_mistaken_for_a_label() {
        assert_eq!(split_label_and_number("קכ\"א"), None);
        assert_eq!(split_label_and_number("י\"א"), None);
        assert_eq!(split_label_and_number("פ\"ד"), Some(4));
        assert_eq!(split_label_and_number("ה\"א"), Some(1));
    }
}
