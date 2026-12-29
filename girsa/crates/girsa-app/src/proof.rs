//! A reader's proof status for the pages of a scan (I1).
//!
//! A correction layer says what was changed; it does not say which pages a
//! reader has checked or read against the image. This is that separate record,
//! kept in the personal layer because it is the reader's own work:
//! `personal/proof-levels.json`, moved aside and reported when damaged.
//!
//! Levels are the review's three states: absent/none, 1 checked the suspicious
//! words, 2 read the page against the photograph. Level 2 implies level 1.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use girsa_fix::suspect::{Decision, Queue};

use crate::shelf::{Open, Shelf, ShelfError};
use crate::trouble::{refuse, Code};
use crate::view::{PageSuspect, ProofBook, ProofPage};

/// Sefer slug → page number → level (1 checked, 2 read against the image).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProofLevels {
    #[serde(flatten)]
    pub of: BTreeMap<String, BTreeMap<String, u8>>,
}

/// Where proof levels live under a personal layer.
#[must_use]
pub fn path_in(personal: &Path) -> PathBuf {
    personal.join("proof-levels.json")
}

impl ProofLevels {
    /// Read yours. A damaged file is moved aside and reported, never written
    /// over, like the arrangement and the fonts.
    #[must_use]
    pub fn load(personal: &Path) -> (Self, Option<String>) {
        let path = path_in(personal);
        let body = match std::fs::read(&path) {
            Ok(body) => body,
            // No file yet is a first run, and saying so would be noise.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return (Self::default(), None);
            }
            // A file that exists and will not be read is the same class as
            // one that will not parse: reporting nothing would let the next
            // save overwrite it with the defaults.
            Err(e) => {
                let where_it_went = girsa_personal::beside::keep_aside(&path);
                return (
                    Self::default(),
                    Some(refuse(
                        Code::Unreadable,
                        format!(
                            "the proof you recorded for scans would not read ({e}) — \
                             {where_it_went}, and every page starts unchecked"
                        ),
                    )),
                );
            }
        };
        match serde_json::from_slice::<Self>(&body) {
            Ok(levels) => (levels, None),
            Err(e) => {
                let where_it_went = girsa_personal::beside::keep_aside(&path);
                (
                    Self::default(),
                    Some(refuse(
                        Code::Unreadable,
                        format!(
                            "the proof you recorded for scans would not read ({e}) — \
                             {where_it_went}, and every page starts unchecked"
                        ),
                    )),
                )
            }
        }
    }

    /// # Errors
    ///
    /// If the personal layer cannot be written.
    pub fn save(&self, personal: &Path) -> std::io::Result<()> {
        let body = serde_json::to_vec_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        girsa_personal::beside::write(&path_in(personal), body)
    }

    /// One page's level, zero when it has not been marked.
    #[must_use]
    pub fn level(&self, slug: &str, page: u32) -> u8 {
        self.of
            .get(slug)
            .and_then(|pages| pages.get(&page.to_string()))
            .copied()
            .unwrap_or(0)
    }

    /// The book's pages, counted from the stored levels that are still pages of
    /// the book in front of us.
    #[must_use]
    pub fn at(&self, slug: &str) -> Option<&BTreeMap<String, u8>> {
        self.of.get(slug)
    }

    /// The aggregate a row carries for one work (I1): nothing when no page of
    /// it has been marked, and the book's counts when any has.
    ///
    /// A scan nobody has proofed is not *0% proofed*, it is unproofed — and a
    /// row with no badge says that without spending a dash on it.
    #[must_use]
    pub fn badge(&self, slug: &str, pages: usize) -> Option<ProofBook> {
        let marked = self.at(slug)?;
        if pages == 0 {
            return None;
        }
        Some(book(Some(marked), pages))
    }
}

/// The proof badge a shelf row, a tab or a search row carries (I1).
///
/// Only a scan has pages to proof, and only a scan the reader has marked has
/// anything to say; the page count is read from the sefer (`scanning::pages_of`)
/// only for those works, so listing a shelf does not open every scan it holds.
/// A slug the shelf does not know, a text work, or a damaged sefer is `None`
/// rather than a guessed badge.
#[must_use]
pub fn badge(shelf: &Shelf, levels: &ProofLevels, slug: &str) -> Option<ProofBook> {
    levels.at(slug)?;
    let work = shelf.work(slug)?;
    if !crate::scanning::is_scan(work) {
        return None;
    }
    let sefer = shelf.read(slug).ok()?;
    let pages = crate::scanning::pages_of(&sefer);
    levels.badge(slug, pages)
}

/// The aggregate for one work, ignoring levels left beyond its current pages.
#[must_use]
pub fn book(levels: Option<&BTreeMap<String, u8>>, pages: usize) -> ProofBook {
    let mut checked = 0usize;
    let mut read = 0usize;
    if let Some(levels) = levels {
        for (page, &level) in levels {
            let Ok(page) = page.parse::<usize>() else {
                continue;
            };
            if page == 0 || page > pages {
                continue;
            }
            if level >= 1 {
                checked += 1;
            }
            if level >= 2 {
                read += 1;
            }
        }
    }
    let percent = checked
        .saturating_mul(100)
        .saturating_add(pages / 2)
        .checked_div(pages)
        .map_or(0, |rounded| u8::try_from(rounded).unwrap_or(100));
    ProofBook {
        pages,
        checked,
        read,
        proofed: checked,
        percent,
    }
}

/// One page's state and the book's aggregate, refusing a page the work does
/// not have and a level that is not one of the three states.
///
/// # Errors
///
/// If the page is outside the work or the level is not 0, 1 or 2.
pub fn page(
    levels: &ProofLevels,
    slug: &str,
    page: u32,
    pages: usize,
) -> Result<ProofPage, ShelfError> {
    if page == 0 || page as usize > pages {
        return Err(ShelfError::Refused(refuse(
            Code::NoPage,
            format!("page {page} is not one of the {pages} pages of {slug}"),
        )));
    }
    Ok(ProofPage {
        page,
        level: levels.level(slug, page),
        book: book(levels.at(slug), pages),
    })
}

/// Set or clear one page's proof level, writing the file before memory moves.
///
/// # Errors
///
/// If the page is outside the work, the level is not 0, 1 or 2, or the personal
/// layer will not take the write.
pub fn set_level(
    levels: &mut ProofLevels,
    personal: &Path,
    slug: &str,
    page: u32,
    level: u8,
    pages: usize,
) -> Result<ProofPage, ShelfError> {
    if page == 0 || page as usize > pages {
        return Err(ShelfError::Refused(refuse(
            Code::NoPage,
            format!("page {page} is not one of the {pages} pages of {slug}"),
        )));
    }
    if level > 2 {
        return Err(ShelfError::Refused(refuse(
            Code::NoSuch,
            format!("there is no proof level {level}"),
        )));
    }
    // Apply this one page's level to the file as it is now, under the lock:
    // a second window marking another page is not overwritten by this
    // window's stale copy of the whole map.
    let (next, ()) = girsa_personal::whole::update::<ProofLevels, ()>(
        &path_in(personal),
        |next| {
            if level == 0 {
                if let Some(book) = next.of.get_mut(slug) {
                    book.remove(&page.to_string());
                    if book.is_empty() {
                        next.of.remove(slug);
                    }
                }
            } else {
                next.of
                    .entry(slug.to_string())
                    .or_default()
                    .insert(page.to_string(), level);
            }
        },
    )
    .map_err(|e| {
        ShelfError::Refused(refuse(
            Code::ReadOnly,
            format!("the proof status for this scan could not be written: {e}"),
        ))
    })?;
    *levels = next;
    self::page(levels, slug, page, pages)
}

/// The suspicious words the OCR queue placed on one page of a scan (I2's
/// data).
///
/// The proof pane is per page: it needs the candidates whose word is on the
/// page in front of the reader, where on the page each word sits, and what the
/// reader has already said about it — never the whole 28,000-row queue. A
/// candidate with no place on this page is not here; one whose word the page no
/// longer has keeps its row with `word: None`, because *the page changed under
/// this candidate* is a fact the pane should be able to show.
#[must_use]
pub fn suspects_on_page(
    queue: &Queue,
    sefer: &Open,
    read: Option<&girsa_scan::Read>,
    slug: &str,
    page: u32,
) -> Vec<PageSuspect> {
    let mut found: Vec<(u64, PageSuspect)> = Vec::new();
    for suspect in queue.entries() {
        let at = suspect.places.iter().find(|place| {
            place.work() == slug && crate::scanning::page_of_id(sefer, place) == Some(page as usize)
        });
        let Some(at) = at else { continue };
        let (word, suggestion) = match read {
            Some(read) => {
                let word = crate::scanning::where_word_on_page(read, &suspect.rare);
                let printed = word
                    .and_then(|at| read.words.get(at))
                    .map_or_else(String::new, |on_page| on_page.text.clone());
                (word, word.and_then(|_| suspect.suggestion(&printed)))
            }
            None => (None, None),
        };
        let decided = match suspect.decided {
            Some(Decision::Dismissed) => Some("dismissed"),
            Some(Decision::Fixed) => Some("fixed"),
            None => None,
        };
        found.push((
            suspect.page_score(),
            PageSuspect {
                id: suspect.id.clone(),
                rare: suspect.rare.clone(),
                common: suspect.common.clone(),
                rare_count: suspect.rare_count,
                common_count: suspect.common_count,
                confusion: suspect.confusion.clone(),
                how: suspect.how.as_str(),
                at: at.to_string(),
                word,
                suggestion,
                decided,
                context: suspect.context,
            },
        ));
    }
    // Waiting first, then the page's own ranking: a cleared row is history, and
    // the next word to look at should not be under it.
    found.sort_by(|(a_score, a), (b_score, b)| {
        a.decided
            .is_some()
            .cmp(&b.decided.is_some())
            .then_with(|| b_score.cmp(a_score))
            .then_with(|| a.rare.cmp(&b.rare))
    });
    found.into_iter().map(|(_, row)| row).collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn proof_levels_round_trip_and_summarise_for_a_book() {
        let personal = std::env::temp_dir().join(format!(
            "girsa-proof-{}-{}",
            std::process::id(),
            "round-trip"
        ));
        let _ = std::fs::remove_dir_all(&personal);
        let mut levels = ProofLevels::default();
        let slug = "mine/scan";
        let answer = set_level(&mut levels, &personal, slug, 1, 1, 4).expect("checked");
        assert_eq!(answer.level, 1);
        assert_eq!(answer.book.pages, 4);
        assert_eq!(answer.book.checked, 1);
        assert_eq!(answer.book.read, 0);
        assert_eq!(answer.book.proofed, 1);
        assert_eq!(answer.book.percent, 25);
        set_level(&mut levels, &personal, slug, 2, 2, 4).expect("read");
        let (loaded, trouble) = ProofLevels::load(&personal);
        assert!(trouble.is_none());
        assert_eq!(loaded.level(slug, 1), 1);
        assert_eq!(loaded.level(slug, 2), 2);
        assert_eq!(book(loaded.at(slug), 4).checked, 2);
        assert_eq!(book(loaded.at(slug), 4).read, 1);
        assert_eq!(book(loaded.at(slug), 4).percent, 50);

        let cleared = set_level(&mut levels, &personal, slug, 1, 0, 4).expect("cleared");
        assert_eq!(cleared.level, 0);
        assert_eq!(cleared.book.checked, 1);
        let (loaded, _) = ProofLevels::load(&personal);
        assert_eq!(loaded.level(slug, 1), 0);
        assert_eq!(loaded.level(slug, 2), 2);
        // A level beyond the current page count is not counted.
        assert_eq!(book(loaded.at(slug), 1).checked, 0);
    }

    #[test]
    fn a_page_outside_the_work_or_a_level_outside_the_states_is_refused() {
        let personal =
            std::env::temp_dir().join(format!("girsa-proof-{}-{}", std::process::id(), "refusal"));
        let _ = std::fs::remove_dir_all(&personal);
        let mut levels = ProofLevels::default();
        let said = set_level(&mut levels, &personal, "mine/scan", 0, 1, 3)
            .expect_err("page zero is refused")
            .to_string();
        assert_eq!(crate::trouble::named(&said), Some(Code::NoPage));
        let said = set_level(&mut levels, &personal, "mine/scan", 4, 1, 3)
            .expect_err("a page past the end is refused")
            .to_string();
        assert_eq!(crate::trouble::named(&said), Some(Code::NoPage));
        let said = set_level(&mut levels, &personal, "mine/scan", 1, 3, 3)
            .expect_err("a fourth proof state is refused")
            .to_string();
        assert_eq!(crate::trouble::named(&said), Some(Code::NoSuch));
        assert!(levels.of.is_empty());
    }

    #[test]
    fn a_badge_is_only_for_a_work_the_reader_has_marked() {
        let levels = ProofLevels::default();
        assert!(levels.badge("mine/scan", 4).is_none());

        let mut levels = ProofLevels::default();
        levels.of.insert(
            "mine/scan".to_string(),
            BTreeMap::from([("1".to_string(), 1)]),
        );
        let badge = levels.badge("mine/scan", 4).expect("one page marked");
        assert_eq!(badge.pages, 4);
        assert_eq!(badge.checked, 1);
        assert_eq!(badge.read, 0);
        assert_eq!(badge.proofed, 1);
        assert_eq!(badge.percent, 25);
        assert!(
            levels.badge("mine/scan", 0).is_none(),
            "an empty sefer has no percentage to draw"
        );
        assert!(
            levels.badge("mine/other", 4).is_none(),
            "another sefer's badge is not this sefer's"
        );
    }

    #[test]
    fn a_shelf_badge_is_for_a_marked_scan_and_not_for_text() {
        let personal =
            std::env::temp_dir().join(format!("girsa-proof-{}-{}", std::process::id(), "badge"));
        let _ = std::fs::remove_dir_all(&personal);
        let mut shelf =
            Shelf::open(girsa_fixture::shelf().root(), &personal).expect("the fixture shelf opens");

        // A level on a text work is a stale record from some other shape of
        // the shelf; it does not make the text work a scan with pages.
        let mut levels = ProofLevels::default();
        levels.of.insert(
            "bavli/berakhot".to_string(),
            BTreeMap::from([("1".to_string(), 1)]),
        );
        assert!(badge(&shelf, &levels, "bavli/berakhot").is_none());
        assert!(badge(&shelf, &levels, "no/such/sefer").is_none());

        // A real two-page scan, put on the shelf through the real import path.
        let pdf = personal.join("scan.pdf");
        std::fs::create_dir_all(&personal).expect("a personal root");
        std::fs::write(&pdf, two_blank_pages()).expect("a pdf");
        let slug = shelf.add_mine(&pdf, Some("סרוק")).expect("a scan is added");
        assert!(
            badge(&shelf, &levels, &slug).is_none(),
            "an unmarked scan has nothing to badge"
        );
        let pages = crate::scanning::pages_of(&shelf.read(&slug).expect("the scan opens"));
        set_level(&mut levels, &personal, &slug, 1, 1, pages).expect("page one is checked");
        let shown = badge(&shelf, &levels, &slug).expect("a marked scan has a badge");
        assert_eq!(shown.pages, 2);
        assert_eq!(shown.checked, 1);
        assert_eq!(shown.percent, 50);
        let _ = std::fs::remove_dir_all(&personal);
    }

    /// Two blank pages, hand-written: the smallest PDF the importer will take.
    fn two_blank_pages() -> Vec<u8> {
        use lopdf::dictionary;
        let mut doc = lopdf::Document::with_version("1.5");
        let pages_id = doc.new_object_id();
        let page = |doc: &mut lopdf::Document| {
            doc.add_object(dictionary! {
                "Type" => "Page",
                "Parent" => pages_id,
                "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
            })
        };
        let first = page(&mut doc);
        let second = page(&mut doc);
        doc.objects.insert(
            pages_id,
            lopdf::Object::Dictionary(dictionary! {
                "Type" => "Pages",
                "Count" => 2,
                "Kids" => vec![first.into(), second.into()],
            }),
        );
        let catalog = doc.add_object(dictionary! {
            "Type" => "Catalog",
            "Pages" => pages_id,
        });
        doc.trailer.set("Root", catalog);
        let mut out = Vec::new();
        doc.save_to(&mut out).expect("the pdf writes");
        out
    }

    #[test]
    fn the_suspects_of_one_page_are_the_queue_rows_placed_there() {
        use girsa_fix::suspect::{Edit, Queue, Suspect};

        let personal = std::env::temp_dir().join(format!(
            "girsa-proof-{}-{}",
            std::process::id(),
            "page-suspects"
        ));
        let _ = std::fs::remove_dir_all(&personal);
        std::fs::create_dir_all(&personal).expect("a personal root");
        let mut shelf =
            Shelf::open(girsa_fixture::shelf().root(), &personal).expect("the fixture shelf opens");
        let pdf = personal.join("scan.pdf");
        std::fs::write(&pdf, two_blank_pages()).expect("a pdf");
        let slug = shelf.add_mine(&pdf, Some("סרוק")).expect("a scan is added");
        let sefer = shelf.read(&slug).expect("the scan opens");
        let first = crate::scanning::page_id(&sefer, 1).expect("a first page");
        let second = crate::scanning::page_id(&sefer, 2).expect("a second page");

        let mut waiting = Suspect::new("טטע", "טעות", 2, 1_000, Edit::Letter);
        waiting.places = vec![first.clone()];
        let mut settled = Suspect::new("בבב", "בבה", 1, 900, Edit::Letter);
        settled.places = vec![first.clone()];
        let mut other_page = Suspect::new("כככ", "ככה", 1, 800, Edit::Letter);
        other_page.places = vec![second];
        let mut other_work = Suspect::new("אאא", "אבא", 1, 700, Edit::Letter);
        other_work.places = vec!["girsa:bavli/berakhot#1".parse().expect("an id")];
        let (mut queue, _) = Queue::open(&personal);
        queue
            .refresh(vec![settled, waiting, other_page, other_work])
            .expect("the queue takes them");
        let settled_id = queue
            .entries()
            .find(|suspect| suspect.rare == "בבב")
            .map(|suspect| suspect.id.clone())
            .expect("the row is in the queue");
        queue
            .decide(&settled_id, Decision::Dismissed)
            .expect("it is dismissed");

        let read = girsa_scan::Read::new(
            1,
            girsa_scan::Reader::Embedded,
            vec![girsa_scan::Word {
                text: "טטע".to_string(),
                at: girsa_scan::Area::new(0.0, 0.0, 10.0, 10.0),
                confidence: 1.0,
            }],
        );
        let rows = suspects_on_page(&queue, &sefer, Some(&read), &slug, 1);
        assert_eq!(rows.len(), 2, "only the page's own candidates");
        let pending = rows
            .iter()
            .find(|row| row.rare == "טטע")
            .expect("the waiting row is first");
        assert_eq!(pending.decided, None);
        assert_eq!(pending.word, Some(0));
        assert_eq!(pending.suggestion.as_deref(), Some("טעות"));
        assert_eq!(pending.at, first.to_string());
        assert_eq!(
            rows[1].decided,
            Some("dismissed"),
            "a cleared row is kept, after the waiting ones"
        );

        // The other page has its own row, and the sefer's other work none.
        let on_second = suspects_on_page(&queue, &sefer, None, &slug, 2);
        assert_eq!(on_second.len(), 1);
        assert_eq!(on_second[0].rare, "כככ");
        assert!(on_second[0].word.is_none(), "no reading, no word position");
        assert!(suspects_on_page(&queue, &sefer, Some(&read), &slug, 0).is_empty());
    }

    #[test]
    fn two_windows_marking_different_pages_keep_both_marks() {
        // Both windows read the (empty) file before either saved; the second
        // window's save rewrote the whole map from its stale copy and the
        // first page's mark was gone.
        let personal = std::env::temp_dir().join(format!(
            "girsa-proof-{}-{}",
            std::process::id(),
            "two-windows"
        ));
        let _ = std::fs::remove_dir_all(&personal);
        let (mut one, _) = ProofLevels::load(&personal);
        let (mut two, _) = ProofLevels::load(&personal);
        set_level(&mut one, &personal, "user/scan", 1, 2, 10).expect("the first window marks");
        set_level(&mut two, &personal, "user/scan", 2, 1, 10).expect("the second window marks");

        let (disk, trouble) = ProofLevels::load(&personal);
        assert!(trouble.is_none(), "{trouble:?}");
        assert_eq!(disk.level("user/scan", 1), 2);
        assert_eq!(disk.level("user/scan", 2), 1);
    }

    #[test]
    fn an_unreadable_proof_file_is_kept_aside_and_said() {
        let personal = std::env::temp_dir().join(format!(
            "girsa-proof-{}-{}",
            std::process::id(),
            "unreadable"
        ));
        let _ = std::fs::remove_dir_all(&personal);
        std::fs::create_dir_all(&personal).expect("dir");
        std::fs::write(path_in(&personal), "{not json").expect("writes");
        let (loaded, trouble) = ProofLevels::load(&personal);
        assert!(loaded.of.is_empty());
        let trouble = trouble.expect("the unreadable file is reported");
        assert_eq!(crate::trouble::named(&trouble), Some(Code::Unreadable));
        assert!(personal.join("proof-levels.json.unreadable").exists());
    }
}
