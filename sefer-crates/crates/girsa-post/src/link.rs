//! `girsa://` and `ksav://` — a citation you can click, anywhere.
//!
//! spec.md §10.6: *click a citation anywhere, including inside a compiled PDF,
//! and land on the exact line.* The operating system registers the scheme and
//! hands the application the whole URL; this turns that string into an errand.
//!
//! # Two shapes of open, and the short one is the important one
//!
//! ```text
//! girsa://open?ref=girsa:bavli/berakhot/2a:1   the long form the spec names
//! girsa:bavli/berakhot/2a:1                    a ref, which is already a URI
//! ```
//!
//! The second is not a convenience. **A ref is already a `girsa:` URI**, so the
//! string a Ksav document has been storing all along is a link that works —
//! nothing has to be generated, escaped or kept in step with the ref beside it.
//! That is why the citation in Girsa's own HTML clipboard flavour is
//! `<a href="girsa:…">`: paste a quote into Word, print it to PDF, and the
//! mekor in the PDF opens the page it names.
//!
//! # Parameters an `open` link may add
//!
//! ```text
//! girsa://open?ref=girsa:bavli/berakhot/2a&index=3
//! girsa://open?ref=girsa:bavli/berakhot/2a&m=%D7%A2%D7%93%20%D7%97%D7%A6%D7%95%D7%AA
//! girsa://open?ref=girsa:bavli/berakhot/2a&mode=beside
//! ```
//!
//! | parameter | what it asks for |
//! |---|---|
//! | `index=N` | the N-th segment the ref's address names, zero-based, in reading order. Whether N is in range is decided when the link lands, not here — only the corpus knows how many segments the address names. |
//! | `m=<text>` | words to mark on landing, percent-decoded and folded the way the find bar folds. Without an `index`, the first segment the address names that says them is the one landed on. Words no segment says leave the place unmarked. |
//! | `mode=` | `tab` (the default), `beside` (a pane next to the focused one) or `fresh` (a tab of its own). |
//!
//! Each of these is refused rather than ignored when it is present and not
//! readable: an `index` that is not a number, a `mode` that is not one of the
//! three. A link that asked for something this does not understand has not
//! asked for the first segment or the default tab, and landing there anyway
//! would be the same silent difference a wrong ref makes. `m` is the
//! exception: it is a mark on a place that is already right, so bytes that
//! will not decode drop the mark rather than the place.
//!
//! # What is deliberately not accepted
//!
//! Anything that is not one of these errands. A URL handler is an entry point
//! the whole machine can reach — a web page can navigate to `girsa://…` — so
//! this returns `None` rather than doing something approximate, and the two
//! errands it does accept are *show me a place* and *insert a source*, neither
//! of which touches a file.

use crate::App;

/// Which door a `girsa://open` link asks the window to use — its `mode=`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// The tab the reader is in. An open link with no `mode=` means this.
    Tab,
    /// A pane beside the focused one, in the same tab.
    Beside,
    /// A tab of its own.
    Fresh,
}

impl Mode {
    /// Read the value of `mode=`, or `None` for a spelling this does not know.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "tab" => Some(Self::Tab),
            "beside" => Some(Self::Beside),
            "fresh" => Some(Self::Fresh),
            _ => None,
        }
    }
}

/// What a link asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Errand {
    /// Show this place. The payload is a ref, unparsed — the resolver lives in
    /// Girsa's half of the world and this crate does not need it.
    Open {
        reference: String,
        /// Which segment of what the address names to land on, zero-based.
        /// Absent is the first. Out of range is refused when the link lands.
        index: Option<usize>,
        /// The words to mark on landing (`m=`), percent-decoded. Absent is no
        /// mark.
        mark: Option<String>,
        /// Which door to land through (`mode=`). Absent is the reader's own.
        mode: Option<Mode>,
    },
    /// Insert this source into the open document.
    Insert { packet: String },
    /// Look this up in the library's search.
    ///
    /// Where a citation could not be settled — no candidate fitted the phrase
    /// somebody highlighted — the honest end of the road is the search, with
    /// the phrase already in it (spec.md §10.4). Not a guess dressed up as an
    /// answer.
    Search { phrase: String },
}

/// Read a URL the operating system handed us.
///
/// `None` for anything this does not recognise, including a scheme belonging
/// to the other application: `ksav://insert?...` arriving at Girsa is a
/// misconfigured machine, not an instruction.
///
/// # The scheme is compared without regard to case
///
/// RFC 3986 makes a scheme case-insensitive, and PDF viewers and mail clients
/// normalise it — usually upward. `GIRSA:bavli/berakhot/2a:1` out of one of them
/// was refused as a misconfigured machine, which is a refusal aimed at the wrong
/// thing entirely. Only the scheme is folded; everything after the colon is a ref
/// or a packet, and Hebrew has no case to fold.
#[must_use]
pub fn deep_link(app: App, url: &str) -> Option<Errand> {
    let url = url.trim();
    let scheme = app.as_str();
    // Fold the scheme, keep the rest byte for byte.
    //
    // `get(..)` rather than slicing by bytes: a URL handler is handed whatever
    // the operating system passes it, and a URL whose first characters are
    // Hebrew has no char boundary at `scheme.len()` — indexing would panic
    // instead of refusing. A prefix that is not a whole number of characters
    // cannot be the ASCII scheme and is refused.
    let head = url.get(..scheme.len())?;
    if url.len() <= scheme.len() || !head.eq_ignore_ascii_case(scheme) {
        return None;
    }
    let rest = url.get(scheme.len()..)?.strip_prefix(':')?;

    // `girsa:bavli/berakhot/2a:1` — a bare ref, which is the form a citation
    // in a document carries.
    let Some(rest) = rest.strip_prefix("//") else {
        // The scheme is folded, so the bare ref has to carry the folded one:
        // `Ref::from_str` requires lower-case `girsa:`, and a PDF viewer that
        // shouted the scheme would otherwise hand the resolver a string it
        // refuses after this function had already accepted the link.
        return (app == App::Girsa && !rest.is_empty()).then(|| Errand::Open {
            reference: format!("{scheme}:{rest}"),
            index: None,
            mark: None,
            mode: None,
        });
    };

    let (errand, query) = rest.split_once('?').unwrap_or((rest, ""));
    match (app, errand.trim_end_matches('/')) {
        (App::Girsa, "open") => Some(Errand::Open {
            reference: field(query, "ref")?,
            index: match param(query, "index") {
                Param::Absent => None,
                Param::Value(raw) => Some(raw.parse::<usize>().ok()?),
                Param::Malformed => return None,
            },
            mark: match param(query, "m") {
                Param::Value(raw) if !raw.is_empty() => Some(raw),
                // Absent, empty and not UTF-8 are all *no mark*: the place is
                // still right, and a highlight is not the place.
                Param::Value(_) | Param::Absent | Param::Malformed => None,
            },
            mode: match param(query, "mode") {
                Param::Absent => None,
                Param::Value(raw) => Some(Mode::named(&raw)?),
                Param::Malformed => return None,
            },
        }),
        (App::Girsa, "search") => Some(Errand::Search {
            phrase: field(query, "q")?,
        }),
        (App::Ksav, "insert") => Some(Errand::Insert {
            packet: field(query, "packet")?,
        }),
        _ => None,
    }
}

/// One field as the query wrote it, with the three answers kept apart.
///
/// *Absent* is a parameter the link did not carry. *Malformed* is one it did
/// carry and whose bytes are not UTF-8. Whether the second refuses the link or
/// drops just this parameter is the caller's to decide — `index` and `mode`
/// refuse, `m` drops — and collapsing them into one `None` here would have
/// decided it silently for all three.
enum Param {
    Absent,
    Value(String),
    Malformed,
}

fn param(query: &str, name: &str) -> Param {
    let Some((_, value)) = query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(key, _)| *key == name)
    else {
        return Param::Absent;
    };
    match decode(value) {
        Some(decoded) => Param::Value(decoded),
        None => Param::Malformed,
    }
}

/// One field out of a query string, percent-decoded — or nothing.
///
/// `None` when the bytes are not UTF-8, rather than a lossy decode. This used to
/// be `from_utf8_lossy`, which turns `%FF` into U+FFFD **silently**, so a link
/// corrupted in transit became a *different, valid-looking* ref rather than a
/// refusal — in the one crate whose governing rule is that a wrong ref is worse
/// than no ref. A replacement character inside a segment id is not a segment id.
fn field(query: &str, name: &str) -> Option<String> {
    match param(query, name) {
        Param::Value(value) if !value.is_empty() => Some(value),
        _ => None,
    }
}

/// Percent-decoding, and `+` for a space. `None` if the result is not UTF-8.
///
/// A packet is JSON and a ref carries `:` and `/`, so both arrive encoded.
/// Written here rather than taken from a crate because it is fifteen lines and
/// this is the only place either application decodes a URL.
fn decode(raw: &str) -> Option<String> {
    let bytes = raw.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'%' if at + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[at + 1..at + 3]).unwrap_or("");
                match u8::from_str_radix(hex, 16) {
                    Ok(byte) => {
                        out.push(byte);
                        at += 3;
                    }
                    // Not an escape after all — a literal `%`, which real
                    // text contains.
                    Err(_) => {
                        out.push(b'%');
                        at += 1;
                    }
                }
            }
            b'+' => {
                out.push(b' ');
                at += 1;
            }
            byte => {
                out.push(byte);
                at += 1;
            }
        }
    }
    // `from_utf8`, not `from_utf8_lossy`. See `field`.
    String::from_utf8(out).ok()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    /// An `open` link with no parameter beyond the ref.
    fn opened(reference: &str) -> Errand {
        Errand::Open {
            reference: reference.to_string(),
            index: None,
            mark: None,
            mode: None,
        }
    }

    #[test]
    fn a_ref_is_already_a_link_and_that_is_the_whole_point() {
        // The string the document has been storing all along. Nothing is
        // generated, escaped, or kept in step with anything.
        assert_eq!(
            deep_link(App::Girsa, "girsa:bavli/berakhot/2a:1"),
            Some(opened("girsa:bavli/berakhot/2a:1"))
        );
        // There is no function here for *writing* one, and there should not
        // be: a ref is the link, so anything that formatted one would be a
        // second spelling to keep in step with the first.
    }

    #[test]
    fn the_long_form_the_spec_names_reads_too() {
        assert_eq!(
            deep_link(
                App::Girsa,
                "girsa://open?ref=girsa%3Ashulchan-arukh%2Forach-chayim%2F1%3A1"
            ),
            Some(opened("girsa:shulchan-arukh/orach-chayim/1:1"))
        );
    }

    #[test]
    fn a_packet_arrives_whole_through_a_url() {
        let packet = r#"{"schema":1,"ref":"girsa:x/1:1","display":"ד","text":"א ב"}"#;
        let encoded: String = packet
            .bytes()
            .map(|b| {
                if b.is_ascii_alphanumeric() {
                    (b as char).to_string()
                } else {
                    format!("%{b:02X}")
                }
            })
            .collect();
        assert_eq!(
            deep_link(App::Ksav, &format!("ksav://insert?packet={encoded}")),
            Some(Errand::Insert {
                packet: packet.to_string()
            })
        );
    }

    #[test]
    fn hebrew_survives_the_round_trip_through_a_url() {
        // Percent-encoding is per byte and Hebrew is two of them; decoding a
        // character at a time would produce mojibake that still parses.
        assert_eq!(
            deep_link(
                App::Girsa,
                "girsa://open?ref=%D7%91%D7%A8%D7%9B%D7%95%D7%AA"
            ),
            Some(opened("ברכות"))
        );
    }

    #[test]
    fn a_phrase_nobody_could_place_ends_in_the_search_rather_than_a_guess() {
        assert_eq!(
            deep_link(
                App::Girsa,
                "girsa://search?q=%D7%99%D7%AA%D7%92%D7%91%D7%A8"
            ),
            Some(Errand::Search {
                phrase: "יתגבר".into()
            })
        );
    }

    #[test]
    fn the_other_applications_errand_is_refused_rather_than_approximated() {
        // A URL handler is an entry point the whole machine can reach.
        assert_eq!(deep_link(App::Girsa, "ksav://insert?packet=%7B%7D"), None);
        assert_eq!(deep_link(App::Ksav, "girsa:bavli/berakhot/2a:1"), None);
        assert_eq!(deep_link(App::Girsa, "girsa://delete?everything=yes"), None);
        assert_eq!(deep_link(App::Girsa, "https://example.com/girsa:x"), None);
        assert_eq!(deep_link(App::Girsa, "girsa://open"), None);
        assert_eq!(deep_link(App::Girsa, "girsa://open?ref="), None);
        assert_eq!(deep_link(App::Girsa, "girsa:"), None);
    }

    /// RFC 3986 makes a scheme case-insensitive, and viewers normalise it.
    ///
    /// A PDF viewer that upper-cases the scheme handed over a link that was refused
    /// as *"a misconfigured machine"* — a refusal aimed at the wrong thing entirely.
    /// Only the scheme folds; everything after the colon is compared byte for byte,
    /// because a slug is a slug and Hebrew has no case to fold.
    #[test]
    fn the_scheme_is_read_without_regard_to_case() {
        assert_eq!(
            deep_link(App::Girsa, "girsa:bavli/berakhot/2a:1"),
            Some(opened("girsa:bavli/berakhot/2a:1"))
        );
        for shouted in [
            "GIRSA:bavli/berakhot/2a:1",
            "Girsa:bavli/berakhot/2a:1",
            "gIrSa:bavli/berakhot/2a:1",
        ] {
            match deep_link(App::Girsa, shouted) {
                // Only the scheme is folded; everything after the colon is kept
                // byte for byte, and the folded scheme is what the ref parser
                // requires.
                Some(Errand::Open { reference, .. }) => {
                    assert_eq!(reference, "girsa:bavli/berakhot/2a:1");
                }
                other => panic!("{shouted} was refused: {other:?}"),
            }
        }
        assert_eq!(
            deep_link(App::Ksav, "KSAV://insert?packet=%7B%7D"),
            Some(Errand::Insert {
                packet: "{}".to_string()
            })
        );
        // Still not the sibling's scheme, however it is cased.
        assert_eq!(deep_link(App::Girsa, "KSAV://insert?packet=%7B%7D"), None);
        // And not a scheme that merely starts the same way.
        assert_eq!(deep_link(App::Girsa, "girsaX:bavli/berakhot/2a:1"), None);
        assert_eq!(deep_link(App::Girsa, "girsa"), None);
    }

    /// A bare ref whose scheme was shouted by a PDF viewer still has to name a
    /// ref the resolver can parse. Accepting it while keeping the upper-case
    /// scheme handed the caller a string `Ref::from_str` refuses, so the link
    /// was taken and then silently dropped.
    #[test]
    fn a_shouted_bare_ref_names_a_ref_the_resolver_can_parse() {
        let parsed = match deep_link(App::Girsa, "GIRSA:bavli/berakhot/2a:1") {
            Some(Errand::Open {
                reference,
                index,
                mark,
                mode,
            }) => {
                assert_eq!(index, None);
                assert_eq!(mark, None);
                assert_eq!(mode, None);
                reference
            }
            other => panic!("the link was refused: {other:?}"),
        };
        assert_eq!(parsed, "girsa:bavli/berakhot/2a:1");
        let reference: girsa_ref::Ref = parsed.parse().expect("a canonical girsa: ref");
        assert_eq!(reference.work_slug(), "bavli/berakhot");
    }

    /// A corrupted link is refused, not turned into a different valid-looking ref.
    ///
    /// `from_utf8_lossy` turned `%FF` into U+FFFD **silently**, so a link corrupted
    /// in transit became a different ref that still looked like one. In the crate
    /// whose governing rule is that a wrong ref is worse than no ref, a replacement
    /// character inside a segment id is the exact failure it exists to prevent: a
    /// ref that resolves, opens a page, and opens the wrong page.
    /// A URL handler receives whatever the operating system hands it, including
    /// text in Hebrew. Slicing the first `scheme.len()` bytes used to panic on
    /// a URL whose first character straddles that index; refusing it is the
    /// answer every other unrecognised scheme gets.
    #[test]
    fn a_link_that_is_not_ascii_is_refused_rather_than_panicking() {
        assert_eq!(deep_link(App::Girsa, "אבגדהוז"), None);
        assert_eq!(deep_link(App::Ksav, "שלום"), None);
        // A Hebrew prefix of exactly the right byte length must not match the
        // scheme either.
        assert_eq!(deep_link(App::Girsa, "גירסא"), None);
        assert_eq!(deep_link(App::Girsa, "אבג"), None);
    }

    #[test]
    fn a_link_that_is_not_utf8_is_refused_rather_than_repaired() {
        // A lone 0xFF is not valid UTF-8 in any position.
        assert_eq!(deep_link(App::Girsa, "girsa://search?q=%FF"), None);
        assert_eq!(
            deep_link(App::Girsa, "girsa://open?ref=bavli%2Fberakhot%FF"),
            None
        );
        assert_eq!(deep_link(App::Ksav, "ksav://insert?packet=%FF%FE"), None);
        // A truncated multi-byte sequence, which is what a cut Hebrew link looks
        // like: `%D7` is the lead byte of every letter in the alphabet.
        assert_eq!(deep_link(App::Girsa, "girsa://search?q=%D7"), None);
        // Nothing that comes back carries a replacement character, ever.
        for url in [
            "girsa://search?q=%FF",
            "girsa://open?ref=%D7%91%FF",
            "girsa://search?q=%C0%80",
        ] {
            let read = deep_link(App::Girsa, url);
            assert!(read.is_none(), "{url} was repaired into {read:?}");
        }
        // And valid Hebrew still reads, so this is a refusal and not a regression.
        assert_eq!(
            deep_link(
                App::Girsa,
                "girsa://search?q=%D7%91%D7%A8%D7%9B%D7%95%D7%AA"
            ),
            Some(Errand::Search {
                phrase: "ברכות".to_string()
            })
        );
    }

    #[test]
    fn an_index_names_which_segment_of_the_address_to_land_on() {
        let link = "girsa://open?ref=girsa%3Abavli%2Fberakhot%2F2a&index=3";
        assert_eq!(
            deep_link(App::Girsa, link),
            Some(Errand::Open {
                reference: "girsa:bavli/berakhot/2a".to_string(),
                index: Some(3),
                mark: None,
                mode: None,
            })
        );
        // Zero is a real index, and not the same as absent only in spelling:
        // both land on the first segment.
        assert_eq!(
            deep_link(
                App::Girsa,
                "girsa://open?ref=girsa%3Abavli%2Fberakhot%2F2a&index=0"
            ),
            Some(Errand::Open {
                reference: "girsa:bavli/berakhot/2a".to_string(),
                index: Some(0),
                mark: None,
                mode: None,
            })
        );
    }

    /// An index that was written and cannot be read refuses the link rather
    /// than landing on the first segment, which is a different place.
    #[test]
    fn an_index_that_is_not_a_number_refuses_the_link() {
        for bad in [
            "girsa://open?ref=girsa%3Abavli%2Fberakhot%2F2a&index=",
            "girsa://open?ref=girsa%3Abavli%2Fberakhot%2F2a&index=-1",
            "girsa://open?ref=girsa%3Abavli%2Fberakhot%2F2a&index=two",
            "girsa://open?ref=girsa%3Abavli%2Fberakhot%2F2a&index=1.5",
            "girsa://open?ref=girsa%3Abavli%2Fberakhot%2F2a&index=%FF",
        ] {
            assert_eq!(deep_link(App::Girsa, bad), None, "{bad} was read");
        }
    }

    #[test]
    fn a_mark_arrives_decoded_and_plus_is_a_space() {
        assert_eq!(
            deep_link(
                App::Girsa,
                "girsa://open?ref=girsa%3Abavli%2Fberakhot%2F2a&m=%D7%A2%D7%93+%D7%97%D7%A6%D7%95%D7%AA"
            ),
            Some(Errand::Open {
                reference: "girsa:bavli/berakhot/2a".to_string(),
                index: None,
                mark: Some("עד חצות".to_string()),
                mode: None,
            })
        );
    }

    /// A corrupted mark is no mark — never a reason to refuse a place that is
    /// already right. The malformed bytes drop the highlight and keep the ref.
    #[test]
    fn a_mark_that_is_not_utf8_is_dropped_and_the_place_still_opens() {
        assert_eq!(
            deep_link(
                App::Girsa,
                "girsa://open?ref=girsa%3Abavli%2Fberakhot%2F2a&m=%FF"
            ),
            Some(opened("girsa:bavli/berakhot/2a"))
        );
        // An empty mark is no mark too.
        assert_eq!(
            deep_link(
                App::Girsa,
                "girsa://open?ref=girsa%3Abavli%2Fberakhot%2F2a&m="
            ),
            Some(opened("girsa:bavli/berakhot/2a"))
        );
    }

    #[test]
    fn a_mode_names_one_of_the_three_doors_and_nothing_else() {
        for (raw, want) in [
            ("tab", Mode::Tab),
            ("beside", Mode::Beside),
            ("fresh", Mode::Fresh),
        ] {
            assert_eq!(
                deep_link(
                    App::Girsa,
                    &format!("girsa://open?ref=girsa%3Abavli%2Fberakhot%2F2a&mode={raw}")
                ),
                Some(Errand::Open {
                    reference: "girsa:bavli/berakhot/2a".to_string(),
                    index: None,
                    mark: None,
                    mode: Some(want),
                })
            );
        }
        for bad in [
            "girsa://open?ref=girsa%3Abavli%2Fberakhot%2F2a&mode=",
            "girsa://open?ref=girsa%3Abavli%2Fberakhot%2F2a&mode=split",
            "girsa://open?ref=girsa%3Abavli%2Fberakhot%2F2a&mode=Beside",
            "girsa://open?ref=girsa%3Abavli%2Fberakhot%2F2a&mode=%FF",
        ] {
            assert_eq!(deep_link(App::Girsa, bad), None, "{bad} was read");
        }
    }

    #[test]
    fn the_parameters_may_come_in_any_order_and_together() {
        assert_eq!(
            deep_link(
                App::Girsa,
                "girsa://open?mode=beside&m=%D7%97%D7%A6%D7%95%D7%AA&index=2&ref=girsa%3Abavli%2Fberakhot%2F2a"
            ),
            Some(Errand::Open {
                reference: "girsa:bavli/berakhot/2a".to_string(),
                index: Some(2),
                mark: Some("חצות".to_string()),
                mode: Some(Mode::Beside),
            })
        );
    }

    /// The new parameters belong to `open` alone. A search link with them is
    /// still the search it always was; an unknown errand is still nothing.
    #[test]
    fn the_parameters_do_not_turn_search_into_something_else() {
        assert_eq!(
            deep_link(
                App::Girsa,
                "girsa://search?q=%D7%91%D7%A8%D7%9B%D7%95%D7%AA&mode=fresh"
            ),
            Some(Errand::Search {
                phrase: "ברכות".to_string()
            })
        );
        assert_eq!(deep_link(App::Girsa, "girsa://open?ref=&index=2"), None);
    }
}
