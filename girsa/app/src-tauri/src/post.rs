//! The library's side of the loopback (spec.md §10.6, BUILDER.md W16).
//!
//! Nine errands, and each of them is Ksav asking the library a question only
//! the library can answer:
//!
//! | | |
//! |---|---|
//! | `POST /open` | *show me this place* — the window opens the sefer and scrolls to it |
//! | `POST /cite` | *print this ref in that style* — the citation, re-printed |
//! | `POST /quote` | *give me this source again* — the words, from the corpus as it stands now |
//! | `POST /refresh` | *give me this whole document again* — every citation in it, re-read (§10.2) |
//! | `POST /where-from` | *where is this phrase from?* — cite-on-selection (W18) |
//! | `POST /search` | *nothing fitted* — put the phrase in the search and open it |
//! | `POST /linkify` | *which of these are citations?* — the certain ones (W19) |
//! | `POST /document-saved` | *I have saved a document here* — so *where did I use this* is true (§10.4) |
//! | `POST /resolve` | *what text does this reference name?* — smart navigation (#66) |
//!
//! (It said *three* while there were six of them, then seven. The count is in
//! the same sentence as the list now, which is the only arrangement that
//! notices.)
//!
//! # Why `/cite` and `/quote` exist at all
//!
//! Because a Ksav document stores the **ref**, not the printed string, spec.md
//! §10.2 promises two things that would otherwise be impossible: switching a
//! whole sefer from abbreviated to full-form citations, and regenerating every
//! quote against a corrected edition (§7). Both need the library — the title,
//! the words the schema uses for a level, and the text itself all live here.
//!
//! Ksav could have carried a copy of them. That is exactly the drift the shared
//! crates exist to prevent: two catalogues, and the one in the pen is the one
//! nobody updates. So the formatter is shared code (`girsa-cite`) and the
//! *facts* stay in the library, one loopback call away.
//!
//! # Which of these a clipboard could have carried
//!
//! Handing a **source** to Ksav is a push: one direction, no reply, and the
//! operating system already owns a channel that does it — which is the honest
//! reading of `send_to_ksav`, and the reason a loopback port has to earn
//! itself against Ctrl+V.
//!
//! It earns itself on the errands above, which are all **pulls**: a question
//! whose answer has to land back inside the asking application, and which a
//! clipboard cannot express at all. `/refresh` is the clearest of them —
//! spec.md §10.2's promise is stated about a *document*, forty citations at a
//! time, three of which may fail differently. There is no version of that with
//! one direction and no reply channel.

use girsa_app::trouble::{refuse, Code};
use girsa_cite::CiteStyle;
use girsa_post::desk::{Desk, Reply};
use girsa_post::routes;
use girsa_post::{App, Errand, Mode};
use girsa_ref::Ref;
use serde::Deserialize;
use tauri::{Emitter, Manager};

use crate::Shared;

/// The event the window listens for when something asks Girsa to show a place.
pub const OPEN_EVENT: &str = "girsa://open";

/// And the one for *put this in the search and open it*.
pub const SEARCH_EVENT: &str = "girsa://search";

/// Where a ref lands: the sefer, and the segment its address names.
///
/// **One resolution with two doors.** A `girsa://` link clicked in another
/// application comes in through [`show`]; a citation clicked in your own
/// writing comes in through the `cite_open` command (W19). Which segments an
/// address names is a question about the corpus, settled by the same index the
/// link graph was built with, and a second answer computed anywhere else would
/// disagree with it eventually.
#[derive(serde::Serialize, Clone)]
pub(crate) struct Landing {
    #[serde(rename = "ref")]
    pub(crate) reference: String,
    pub(crate) slug: String,
    pub(crate) id: String,
    /// Where a link's `m=` words are on the drawn page, when it named words
    /// the landed segment says. Absent when there was no mark to find.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) mark: Option<Mark>,
    /// Which door the link's `mode=` asked for. Absent is the first tab.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) mode: Option<Mode>,
}

/// The characters a deep link asked to be marked, in the pane's own offsets.
///
/// Characters of the drawn line, the same coordinate a find's `Found` carries
/// and `PaneView::goToWords` takes — not byte offsets into the segment on disk.
#[derive(serde::Serialize, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Mark {
    pub(crate) from: usize,
    pub(crate) to: usize,
}

/// What a `girsa://open` link asked for beyond the ref itself.
///
/// The three parameters `girsa_post::deep_link` reads off the URL. `Default`
/// is every one of them absent, which is exactly what `cite_open` asks for.
#[derive(Default, Clone, Copy)]
pub(crate) struct Opening<'a> {
    pub(crate) index: Option<usize>,
    pub(crate) mark: Option<&'a str>,
    pub(crate) mode: Option<Mode>,
}

/// Turn a ref into a place, or say why it is not one.
pub(crate) fn landing(state: &mut crate::State, reference: &Ref) -> Result<Landing, String> {
    land(state, reference, Opening::default())
}

/// Turn a ref — and the optional parameters of a `girsa://open` link — into a
/// place, or say why it is not one.
///
/// # What each parameter decides
///
/// `index` picks which of the segments the address names to land on, zero-based
/// in reading order. An index past the end is refused rather than rounded to the
/// last segment: the link asked for a place that is not there.
///
/// `m` is the words to mark. With an `index`, they are looked for only in that
/// segment; without one they pick the first segment the address names that says
/// them, so a link to a whole daf and a phrase inside it lands on the line the
/// phrase is on. A phrase no segment says leaves the landing unmarked — it
/// never moves the place and never refuses a ref that is right.
///
/// `mode` changes nothing about the place; it is carried to the window, which
/// decides which tab or pane the landing takes.
pub(crate) fn land(
    state: &mut crate::State,
    reference: &Ref,
    opening: Opening<'_>,
) -> Result<Landing, String> {
    let slug = reference.work_slug();
    // Read before the sefer is held: `sefer` borrows the state for the whole
    // rest of this function, and the page's pointing and shemos are the same
    // state's.
    let pointing = state.session.pointing;
    let shemos = state.session.shemos;
    let style = state.session.cite;
    // `held` rather than `sefer`: the handle is an `Arc`, so reading the sefer
    // and its `at` does not keep the state borrowed.
    let sefer = state.held(&slug)?;
    let named = sefer.at(reference.from());
    if named.is_empty() {
        return Err(refuse(
            Code::NoSuch,
            format!("{slug} is on the shelf and has no {}", reference.from()),
        ));
    }
    let mut chosen = match opening.index {
        Some(i) if i < named.len() => i,
        Some(i) => {
            return Err(refuse(
                Code::NoSuch,
                format!(
                    "{slug} {} names {} segment{}, and index {i} is not one of them",
                    reference.from(),
                    named.len(),
                    if named.len() == 1 { "" } else { "s" },
                ),
            ));
        }
        None => 0,
    };
    let mut mark = None;
    if let Some(phrase) = opening.mark {
        let found = if opening.index.is_none() {
            named.iter().enumerate().find_map(|(i, id)| {
                girsa_app::inside::marked_in(&sefer, id, phrase, pointing, shemos, style)
                    .map(|place| (i, place))
            })
        } else {
            girsa_app::inside::marked_in(&sefer, &named[chosen], phrase, pointing, shemos, style)
                .map(|place| (chosen, place))
        };
        if let Some((i, place)) = found {
            chosen = i;
            mark = Some(Mark {
                from: place.from,
                to: place.to,
            });
        }
    }
    Ok(Landing {
        reference: reference.to_string(),
        slug,
        id: named[chosen].to_string(),
        mark,
        mode: opening.mode,
    })
}

/// What every errand carries.
#[derive(Deserialize)]
struct Asked {
    #[serde(rename = "ref")]
    reference: String,
    /// `hebrew-full`, `hebrew-short`, `english`. Absent means the reader's own
    /// setting, which is the sensible default for a window that is open.
    #[serde(default)]
    style: Option<String>,
    /// Which characters of the place the asking quote actually was — the
    /// `range` off the packet Ksav stored. Absent is *nobody recorded one*,
    /// and regenerates the whole place, which is all anyone can honestly do
    /// with a quote written before the field existed.
    #[serde(default)]
    range: Option<girsa_app::Range>,
    /// The words those characters named. Absent on a packet from before the
    /// field existed; present, they let a quote whose offsets rotted under a
    /// correction be found again rather than silently quoting the wrong words.
    #[serde(default)]
    was: Option<String>,
}

/// Open the desk and start answering.
///
/// Returns the desk, which has to be kept alive: dropping it withdraws the
/// endpoint file, which is how presence stops being reported the moment the
/// application stops.
///
/// A failure here is **not** a reason to refuse to start. Girsa is a library
/// first; if the pairing cannot be opened the window still reads seforim, and
/// the presence chip says why.
pub fn open(handle: &tauri::AppHandle) -> Result<Desk, std::io::Error> {
    // `mut`, because the desk keeps its serving thread's handle now: dropping it
    // has to close the listener and not merely withdraw the endpoint file
    // (sefer-crates 0.5.0).
    let mut desk = Desk::open(App::Girsa, env!("CARGO_PKG_VERSION"))?;
    let handle = handle.clone();
    desk.serve(move |path, body| answer(&handle, path, body));
    Ok(desk)
}

fn answer(handle: &tauri::AppHandle, path: &str, body: &str) -> Reply {
    // The errands that carry a phrase or a typed reference rather than a ref,
    // first.
    match path {
        "/where-from" => return where_from(handle, body),
        "/refresh" => return refresh(handle, body),
        "/search" => return search(handle, body),
        "/linkify" => return linkify(handle, body),
        p if p == routes::girsa::RESOLVE => return resolve(handle, body),
        // `/document-saved`, and the name it had while it also meant *take this
        // document* in the other direction. Accepting the old name is what
        // makes the rename safe without both applications releasing on the same
        // day — see the note on `send_to_ksav_or_legacy` in `lib.rs`, and
        // `girsa_post::routes` for the pair and the order they come out in.
        p if p == routes::girsa::DOCUMENT_SAVED || p == routes::girsa::LEGACY_DOCUMENT => {
            return document(handle, body)
        }
        _ => {}
    }

    let asked: Asked = match serde_json::from_str(body) {
        Ok(asked) => asked,
        Err(e) => return Reply::refused(400, format!("that is not an errand: {e}")),
    };
    let Ok(reference) = asked.reference.parse::<Ref>() else {
        return Reply::refused(400, format!("`{}` is not a girsa ref", asked.reference));
    };

    match path {
        "/open" => show(handle, &reference, Opening::default()),
        "/cite" => quote(handle, &reference, &asked, false),
        "/quote" => quote(handle, &reference, &asked, true),
        other => Reply::refused(404, format!("no such errand: {other}")),
    }
}

/// *Show me this place.* The window does the opening; this only tells it.
///
/// The ref is turned into a **segment id** here rather than in the window,
/// because that is a question about the corpus: which segments an address
/// names is decided by the same index the link graph was built with, and a
/// second answer computed in TypeScript would disagree with it eventually.
fn show(handle: &tauri::AppHandle, reference: &Ref, opening: Opening<'_>) -> Reply {
    let shared = handle.state::<Shared>();
    let Ok(mut state) = shared.lock() else {
        return Reply::refused(500, "the library is busy");
    };
    let place = match land(&mut state, reference, opening) {
        Ok(place) => place,
        Err(e) => return Reply::refused(404, e),
    };
    let landing = match serde_json::to_string(&place) {
        Ok(json) => json,
        Err(e) => return Reply::refused(500, format!("that place will not serialize: {e}")),
    };
    // Raised rather than acted on here: which pane a sefer opens in, and what
    // happens to the one beside it, is the window's business and is already
    // wired.
    drop(state);
    if let Err(e) = handle.emit(OPEN_EVENT, &place) {
        return Reply::refused(500, format!("the window did not take it: {e}"));
    }
    // And bring it to the front — an app that quietly changed pages behind
    // three other windows has not shown anybody anything.
    if let Some(window) = handle.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
    Reply::ok(landing.to_string())
}

/// The citation, and — for `/quote` — the words it names, as the corpus stands
/// now.
fn quote(handle: &tauri::AppHandle, reference: &Ref, asked: &Asked, text: bool) -> Reply {
    let shared = handle.state::<Shared>();
    let Ok(mut state) = shared.lock() else {
        return Reply::refused(500, "the library is busy");
    };
    let style = asked
        .style
        .as_deref()
        .and_then(CiteStyle::named)
        .unwrap_or(state.session.cite);

    let slug = reference.work_slug();
    let found = state.shelf().ok().and_then(|shelf| {
        let work = shelf.work(&slug)?.clone();
        Some((work, shelf.sections(&slug)))
    });
    let Some((work, sections)) = found else {
        return Reply::refused(404, format!("{slug} is not on this shelf"));
    };
    // Through the one formatter with the work's own schema: `/cite` and
    // `/quote` used to print a sefer whose schema branches by its Latin chelek
    // slug (`טור orach_chayim א' א'`), the defect the margin and the landing
    // had already been fixed for.
    let display =
        girsa_app::sending::cite_of_ref_in(&work, Some(sections.as_ref()), reference, style);

    if !text {
        return Reply::ok(
            serde_json::json!({
                "ref": reference.to_string(),
                "display": display,
                "he_title": work.he_title,
                "en_title": work.en_title,
            })
            .to_string(),
        );
    }

    // The words, re-read from the corpus rather than from whatever the document
    // remembers: that is the whole point of storing a ref (spec.md §7). Which
    // segments the address names is `girsa_app`'s to answer, and is tested
    // there.
    let pointing = state.session.pointing;
    let shemos = state.session.shemos;
    let sefer = match state.sefer(&slug) {
        Ok(sefer) => sefer,
        Err(e) => return Reply::refused(404, e),
    };
    match girsa_app::quote(
        sefer,
        reference,
        asked.range,
        asked.was.as_deref(),
        style,
        pointing,
        shemos,
    ) {
        Ok(mut sent) => {
            crate::state::carry_quoted_sources(&mut state, &mut sent.packet, pointing, shemos);
            match sent.packet.to_json() {
                Ok(json) => Reply::ok(json),
                Err(e) => Reply::refused(500, e.to_string()),
            }
        }
        Err(e) => Reply::refused(404, e.to_string()),
    }
}

/// *Give me this whole document again, as the corpus stands now* (spec.md
/// §10.2).
///
/// The errand `/quote` could not be. §10.2 promises regeneration over a
/// **document**, and a pen that made forty `/quote` calls would be deciding,
/// forty times over, what a missing sefer means to the other thirty-nine.
/// `girsa_desk::refreshing` decides it once: a citation that cannot be
/// refreshed is a row with a reason in it.
///
/// The sefer is opened per citation through the same cache the window reads
/// through, so a document quoting one sefer forty times opens it once.
fn refresh(handle: &tauri::AppHandle, body: &str) -> Reply {
    #[derive(Deserialize)]
    struct Document {
        /// The document itself. Parsed here with the scanner both applications
        /// compile, so *what does this document cite* has one answer.
        markup: String,
        #[serde(default)]
        style: Option<String>,
        /// Whether the words come back pointed. Absent is the reader's own
        /// setting — the window is open and it is their library.
        ///
        /// Still a bool on the wire, and deliberately: this is Ksav asking, over
        /// a loopback both applications compile against, and *pointed or not* is
        /// the question a document has. The reader's own three-way setting
        /// (`Pointing`) is what *absent* falls back to.
        #[serde(default)]
        nikud: Option<bool>,
    }
    let Ok(document) = serde_json::from_str::<Document>(body) else {
        return Reply::refused(400, "that is not a document");
    };
    let shared = handle.state::<Shared>();
    // **Every sefer this document cites, read in before the guard is taken.**
    //
    // Regenerating a document's citations opens seforim as it goes, and on a
    // cache miss that is a whole work off disk — 11 ms apiece in the published
    // table, once per work the document names. All of it used to happen with
    // the global state lock held, on the desk's single serving thread, which is
    // the same defect `find` was fixed for and the version of it the reader did
    // not ask for: this is Ksav's errand, and the pause lands in Girsa's window.
    //
    // `hold` is the call written for exactly this (see `open_sefer`). Distinct
    // works only: a document citing forty se'ifim of one siman is one read.
    let mut seen: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for cited in girsa_ksav::cited_in(&document.markup) {
        if let Ok(reference) = cited.reference.parse::<Ref>() {
            let slug = reference.work_slug();
            if seen.insert(slug.clone()) {
                // A sefer that will not open is not a reason to refuse the
                // errand: the walk below turns it into one row with a reason in
                // it, which is the whole shape of this errand.
                let _ = crate::hold(&shared, &slug);
            }
        }
    }
    let Ok(mut state) = shared.lock() else {
        return Reply::refused(500, "the library is busy");
    };
    let style = document
        .style
        .as_deref()
        .and_then(CiteStyle::named)
        .unwrap_or(state.session.cite);
    let shemos = state.session.shemos;
    let pointing = document.nikud.map_or(state.session.pointing, |on| {
        if on {
            girsa_app::session::Pointing::Full
        } else {
            girsa_app::session::Pointing::Plain
        }
    });

    let (rows, moved) =
        girsa_desk::refreshed_reporting(&document.markup, |reference, range, was| {
            let sefer = state.sefer(&reference.work_slug())?;
            girsa_app::quote(sefer, reference, range, was, style, pointing, shemos)
                .map_err(|e| e.to_string())
        });
    let trouble = rows.iter().filter(|row| row.is_trouble()).count();
    // Where the citations that moved point now. The words for them were already
    // right — `Open::at` walks the redirect rows — and nothing said that the
    // document is holding a name which only resolves because those rows are on
    // this machine. See `girsa_desk::refreshed_reporting`.
    match serde_json::to_string(&serde_json::json!({
        "quotes": rows,
        "total": rows.len(),
        "trouble": trouble,
        "moved": moved.rows(),
    })) {
        Ok(json) => Reply::ok(json),
        Err(e) => Reply::refused(500, e.to_string()),
    }
}

/// What a phrase errand carries.
#[derive(Deserialize)]
struct AskedPhrase {
    phrase: String,
    /// The sefer to leave out — the one the phrase came from. With it, the
    /// question is *who quotes this*; without it, *where is this from*.
    #[serde(default)]
    except: Option<String>,
    #[serde(default)]
    limit: Option<usize>,
    /// Look in this sefer and nowhere else — Ksav's *search scope* (#51). A
    /// slug it does not have is refused below rather than searched for, because
    /// a scope that matches nothing answers *nowhere* about a question nobody
    /// asked.
    #[serde(default, alias = "in")]
    in_: Option<String>,
    /// The words as typed: do not offer near forms. Ksav's *whole word* box,
    /// and the same flag the window's matching chip sets to `the word`.
    ///
    /// Off by default, which is what every caller said before the field
    /// existed: a writer's quotation is rarely letter for letter, and the
    /// answer says when it was widened.
    #[serde(default)]
    whole_word: bool,
}

/// *Where is this phrase from?* (spec.md §10.4, W18).
///
/// The candidates come back with the citation already printed, because
/// printing one needs the title and the schema's words for a level — both of
/// which live here. Ksav shows them and cycles them; it does not have to know
/// what a siman is.
fn where_from(handle: &tauri::AppHandle, body: &str) -> Reply {
    let asked: AskedPhrase = match serde_json::from_str(body) {
        Ok(asked) => asked,
        Err(e) => return Reply::refused(400, format!("that is not a phrase: {e}")),
    };
    let shared = handle.state::<Shared>();
    // The bar is an `Arc` and holds nothing of ours, so the search runs with
    // the guard let go — `find` makes this argument at length, and this is the
    // same search on the desk's single serving thread, where a pause also
    // stops `/health` being answered and makes the presence chip say *stale*
    // about a Girsa that is merely busy.
    let bar = {
        let Ok(state) = shared.lock() else {
            return Reply::refused(500, "the library is busy");
        };
        let Some(bar) = state.bar.as_ref() else {
            return Reply::refused(503, state.no_search());
        };
        bar.clone()
    };
    // A scope names one sefer of this shelf or it is refused: `only` over a
    // slug that is not here narrows the answer to nothing, and *nowhere* is a
    // confident wrong answer to *where is this from*.
    let scope = match asked.in_.as_deref() {
        None => None,
        Some(slug) => {
            let known = bar.catalogue().facts(slug).is_some();
            if !known {
                return Reply::refused(400, format!("{slug} is not on this shelf"));
            }
            Some(girsa_search::scope::Scope::everything().only([slug.to_string()], slug))
        }
    };
    let found = match girsa_search::mekoros::where_from(
        &bar,
        &asked.phrase,
        girsa_search::mekoros::Asking {
            except: asked.except.as_deref(),
            scope,
            whole_word: asked.whole_word,
            // The default is `mekoros::SUGGESTED`, beside the question — not a
            // private 8 here.
            limit: asked.limit.unwrap_or(girsa_search::mekoros::SUGGESTED),
        },
    ) {
        Ok(found) => found,
        Err(why) => return Reply::refused(400, why),
    };

    let Ok(state) = shared.lock() else {
        return Reply::refused(500, "the library is busy");
    };
    let style = state.session.cite;
    let shelf = state.shelf().ok();
    let places: Vec<serde_json::Value> = found
        .candidates
        .iter()
        .map(|candidate| {
            let reference = candidate.id.to_ref();
            let display = shelf
                .as_ref()
                .and_then(|s| s.work(&candidate.work))
                .map_or_else(String::new, |work| {
                    let sections = shelf.as_ref().map(|s| s.sections(&candidate.work));
                    girsa_app::sending::cite_of_ref_in(work, sections.as_deref(), &reference, style)
                });
            serde_json::json!({
                "id": candidate.id.to_string(),
                "ref": reference.to_string(),
                "display": display,
                "he_title": candidate.he_title,
                // The words around the match, not the whole segment: the largest in
                // the corpus is 1,275,307 characters, and Ksav wants to show the
                // reader enough to recognise the place (B16).
                "shown": candidate.shown,
                "characters": candidate.characters,
            })
        })
        .collect();

    Reply::ok(
        serde_json::json!({
            "phrase": found.phrase,
            "total": found.total,
            "how": found.how,
            "is_a_quotation": found.is_a_quotation(),
            "said": found.describe(),
            "not_widened": found.not_widened,
            "places": places,
        })
        .to_string(),
    )
}

/// *Nothing fitted* — put the phrase in the search and bring the window up.
fn search(handle: &tauri::AppHandle, body: &str) -> Reply {
    let asked: AskedPhrase = match serde_json::from_str(body) {
        Ok(asked) => asked,
        Err(e) => return Reply::refused(400, format!("that is not a phrase: {e}")),
    };
    show_phrase(handle, &asked.phrase);
    Reply::ok(r#"{"opened":true}"#)
}

fn show_phrase(handle: &tauri::AppHandle, phrase: &str) {
    let _ = handle.emit(SEARCH_EVENT, phrase.to_string());
    if let Some(window) = handle.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// *Which of these are citations?* (spec.md §10.5).
///
/// Answered here because the lexicon is here — 24,731 spellings of 6,594
/// works, written by the import. What comes back is only what is certain; the
/// rules are in `girsa_desk::citing` and every one of them refuses more than it
/// accepts, because a wrong link in a printed sefer is invisible.
fn linkify(handle: &tauri::AppHandle, body: &str) -> Reply {
    #[derive(Deserialize)]
    struct Prose {
        text: String,
    }
    let Ok(prose) = serde_json::from_str::<Prose>(body) else {
        return Reply::refused(400, "that is not prose");
    };
    let shared = handle.state::<Shared>();
    let Ok(state) = shared.lock() else {
        return Reply::refused(500, "the library is busy");
    };
    let Some(lexicon) = state.lexicon.as_ref() else {
        return Reply::refused(503, "there is no lexicon here");
    };
    let found = girsa_desk::linkify(lexicon, &prose.text);
    Reply::ok(serde_json::json!({ "found": found }).to_string())
}

/// *What text does this reference name?* — smart navigation (#66).
///
/// The one errand behind Ksav's *type what you mean*: a typed reference —
/// `berachos 2a`, `ברכות ב א`, `ברכות` for the whole masechet, `ברכות ב א-ג` for
/// a range — is resolved against the shelf and the lexicon, and the answer is
/// either the words it names or the places it could be.
///
/// Three states, and the middle one is not a failure:
///
/// * `one` — one place: the ref, how the citation prints, and the segments'
///   text (one line per segment, and joined, so the pen chooses its own block
///   shape);
/// * `ambiguous` — several places, or a bare `2a` with no masechet named:
///   every candidate listed, each a ref the pen can send back in `{ref}` once
///   the writer picks one;
/// * `unresolved` — nothing in the lexicon matched, with the sentence saying
///   why.
///
/// **It never picks.** A bare `2a` is a daf and no sefer, and answering it with
/// the first masechet whose daf 2a exists would be a wrong mareh makom in a
/// printed sefer. The pen asks, and the pen decides how what comes back is put
/// into the document.
fn resolve(handle: &tauri::AppHandle, body: &str) -> Reply {
    #[derive(Deserialize)]
    struct Ask {
        /// The reference as it was typed.
        #[serde(default)]
        typed: Option<String>,
        /// A canonical ref, when the writer chose one of the candidates.
        #[serde(default, rename = "ref")]
        reference: Option<String>,
        #[serde(default)]
        style: Option<String>,
    }
    let Ok(asked) = serde_json::from_str::<Ask>(body) else {
        return Reply::refused(400, "that is not a reference to look up");
    };
    let Some(typed) = asked.typed.or(asked.reference) else {
        return Reply::refused(400, "nothing to look up: send `typed`");
    };
    let shared = handle.state::<Shared>();
    match resolved_text(&shared, &typed, asked.style.as_deref()) {
        Ok(answer) => Reply::ok(answer),
        Err(why) => Reply::refused(400, why),
    }
}

/// The body of `/resolve`, as the JSON the errand answers with.
///
/// A function of its own rather than lines inside the errand, so the whole
/// answer — the text of one daf, the whole masechet, and the candidates for a
/// bare `2a` — is testable without a webview (`adapter_tests.rs`).
///
/// `style` is the citation style the writer asked for, and absent is the
/// reader's own setting.
pub(crate) fn resolved_text(
    shared: &Shared,
    typed: &str,
    style: Option<&str>,
) -> Result<String, String> {
    let typed = typed.trim();
    if typed.is_empty() {
        return Err(refuse(Code::NothingChosen, "nothing to look up"));
    }
    let busy = || "the library is busy".to_string();
    // Read what the walk needs out of the state, and let the guard go: the
    // corpus is read below and the window should not wait behind a masechet.
    let (bar, style, root, personal) = {
        let state = shared.lock().map_err(|_| busy())?;
        let style = style
            .and_then(CiteStyle::named)
            .unwrap_or(state.session.cite);
        let root = state.shelf().ok().map(|shelf| shelf.root().to_path_buf());
        (state.bar.clone(), style, root, state.personal.clone())
    };
    // The resolver the search box already uses, so *which place is this* has
    // one answer. A shelf with no index has no bar and still has a lexicon.
    let owned: Option<girsa_search::citation::Citations>;
    let citations = match bar.as_ref().and_then(|bar| bar.citations()) {
        Some(found) => Some(found),
        None => {
            owned = root.as_ref().and_then(|root| {
                girsa_search::citation::Citations::open(root, Some(&personal)).ok()
            });
            owned.as_ref()
        }
    };
    let Some(citations) = citations else {
        return Err(
            "there is no lexicon here — citations cannot be resolved until girsa-import has run"
                .to_string(),
        );
    };

    let landing = citations.look_up(typed, &girsa_ref::resolve::Context::default());

    // One place: the words. Read before the state guard is taken — a whole
    // masechet is millions of bytes off the disk.
    if let Some(place) = landing.only() {
        let segments = citations
            .passage(place, usize::MAX)
            .map_err(|e| e.to_string())?;
        let text: Vec<&str> = segments.iter().map(|s| s.text.as_str()).collect();
        let state = shared.lock().map_err(|_| busy())?;
        let shelf = state.shelf().ok();
        let mut answer = place_json(
            &place.reference,
            Some(&place.run.first.to_string()),
            shelf.as_deref(),
            style,
        );
        answer["state"] = serde_json::json!("one");
        answer["typed"] = serde_json::json!(typed);
        answer["text"] = serde_json::json!(text.join("\n"));
        answer["segments"] = serde_json::json!(segments
            .iter()
            .map(|segment| serde_json::json!({
                "id": segment.id.to_string(),
                "text": segment.text,
            }))
            .collect::<Vec<_>>());
        return Ok(answer.to_string());
    }

    let state = shared.lock().map_err(|_| busy())?;
    let shelf = state.shelf().ok();
    let shelf = shelf.as_deref();

    // Several places, or a bare daf with no sefer named at all.
    let mut candidates: Vec<serde_json::Value> = landing
        .places
        .iter()
        .map(|place| place_json(&place.reference, None, shelf, style))
        .collect();
    for near in &landing.near {
        if let girsa_search::citation::NearMiss::NotOnTheShelf { reference, .. } = near {
            candidates.push(place_json(reference, None, shelf, style));
        }
    }
    if candidates.is_empty() {
        for reference in citations.bare_daf(typed) {
            candidates.push(place_json(&reference, None, shelf, style));
        }
    }
    if !candidates.is_empty() {
        return Ok(serde_json::json!({
            "state": "ambiguous",
            "typed": typed,
            "said": landing.describe(),
            "candidates": candidates,
        })
        .to_string());
    }

    Ok(serde_json::json!({
        "state": "unresolved",
        "typed": typed,
        "said": landing.describe(),
    })
    .to_string())
}

/// One place, as the loopback answers it: the ref, its segment when it is one
/// segment's, and — where the shelf has the sefer — how the citation prints and
/// what the sefer is called.
///
/// A slug the shelf does not have is answered without a title rather than with
/// a guess, and says `here` so the pen can tell a candidate it has no text for.
fn place_json(
    reference: &Ref,
    id: Option<&str>,
    shelf: Option<&girsa_app::Shelf>,
    style: CiteStyle,
) -> serde_json::Value {
    let slug = reference.work_slug();
    let mut place = serde_json::json!({
        "ref": reference.to_string(),
        "slug": slug,
        "here": false,
    });
    if let Some(id) = id {
        place["id"] = serde_json::json!(id);
    }
    if let Some(work) = shelf.and_then(|shelf| shelf.work(&slug)) {
        let sections = shelf.map(|shelf| shelf.sections(&slug));
        place["display"] = serde_json::json!(girsa_app::sending::cite_of_ref_in(
            work,
            sections.as_deref(),
            reference,
            style,
        ));
        place["he_title"] = serde_json::json!(work.he_title);
        place["en_title"] = serde_json::json!(work.en_title);
        place["here"] = serde_json::json!(true);
    }
    place
}

/// *I have saved a document here.*
///
/// The errand that makes *where did I use this* true. `girsa_desk::who_cites`
/// answered by walking `personal/ksav/` — the toy editor's directory, W17 — so
/// a `.ksav` written in **the real Ksav, the application this whole pairing
/// exists for**, was never found: the reader's actual work answered *nothing
/// cites this*.
///
/// There is nowhere to walk instead. A reader's documents live wherever they
/// keep documents, and Girsa has no business enumerating a disk. So Ksav says
/// so, and the path lands in `personal/documents.jsonl`.
///
/// This is the desk earning itself as a **query** transport: a push with a
/// reply, which a clipboard cannot be.
fn document(handle: &tauri::AppHandle, body: &str) -> Reply {
    #[derive(Deserialize)]
    struct Saved {
        path: String,
        /// What Ksav calls it. The file stem where it says nothing.
        #[serde(default)]
        name: Option<String>,
        /// Whether the document is being taken off the list rather than added
        /// — Ksav saying *I deleted this*. The file is never touched either
        /// way; this is the registry's row.
        #[serde(default)]
        forget: bool,
    }
    let Ok(saved) = serde_json::from_str::<Saved>(body) else {
        return Reply::refused(400, "that is not a document");
    };
    let path = std::path::PathBuf::from(&saved.path);
    let shared = handle.state::<Shared>();
    let Ok(mut state) = shared.lock() else {
        return Reply::refused(500, "the library is busy");
    };
    let Ok(personal) = state.shelf().map(|shelf| shelf.personal().to_path_buf()) else {
        return Reply::refused(503, "there is no shelf here");
    };
    let (mut documents, trouble) = girsa_desk::documents::Documents::open(&personal);
    for line in trouble {
        eprintln!("{line}");
    }
    if saved.forget {
        // **The held copy is cleared here too.** `State::documents` reads the
        // registry once and holds it, and the clear used to be on the add path
        // only — so a document Ksav had told Girsa was gone went on answering
        // *where did I use this* until the window restarted. The registry on
        // disk was right and the copy in memory was not, which is the worst of
        // the three possible arrangements.
        state.documents = None;
        return match documents.forget(&path) {
            Ok(had) => Reply::ok(serde_json::json!({ "forgotten": had }).to_string()),
            Err(e) => Reply::refused(500, e.to_string()),
        };
    }
    if let Err(e) = documents.remember(&path, saved.name.as_deref()) {
        return Reply::refused(500, e.to_string());
    }
    // Read now rather than on the next question. A save is where the words
    // changed, and `who_cites` is asked on a click.
    let read = documents.refreshed().unwrap_or(0);
    let known = documents.count();
    state.documents = None;
    Reply::ok(serde_json::json!({ "documents": known, "read": read }).to_string())
}

/// A `girsa://` URL the operating system handed us.
///
/// The same errand as `/open`, arriving the other way: from a citation clicked
/// in a Word document, a compiled PDF, or a chat message. Anything that is not
/// an errand is dropped without comment — a URL handler is reachable by any web
/// page on the machine.
pub fn opened_url(handle: &tauri::AppHandle, url: &str) {
    match girsa_post::deep_link(App::Girsa, url) {
        Some(Errand::Open {
            reference,
            index,
            mark,
            mode,
        }) => {
            if let Ok(reference) = reference.parse::<Ref>() {
                show(
                    handle,
                    &reference,
                    Opening {
                        index,
                        mark: mark.as_deref(),
                        mode,
                    },
                );
            }
        }
        Some(Errand::Search { phrase }) => show_phrase(handle, &phrase),
        // `Insert` is Ksav's errand, and anything else is not an errand at
        // all. A URL handler is reachable by every page on the machine.
        _ => {}
    }
}
