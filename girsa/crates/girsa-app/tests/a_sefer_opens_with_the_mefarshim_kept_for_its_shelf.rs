//! Issue #44's acceptance, on a shelf the importer built.
//!
//! > Open "Berakhot 2a" with {Rashi, Tosafot, Ran} in Shas; open "Beresheet
//! > 1:1" and a *different*, remembered set shows for Tanakh; an open class with
//! > no comment on a given daf renders greyed in place; both sets come back on
//! > the next session.
//!
//! What is asserted here is the half a crate can hold: **which columns a sefer
//! opens with**, that a class with nothing on a sefer is still a class of its
//! gedolah, and that all of it is read back from the two files it is written to.
//! How a lane is drawn when it has nothing on a line is the window's, and
//! `app/tools/eyes.mjs` looks at that.
//!
//! The fixture has one masechta with mefarshim and one chumash with them, so
//! *a different sefer of the same shelf* is the Shulchan Arukh's: the Shach is
//! on Yoreh De'ah and not on Orach Chayim, and the Taz is on both.

// A panic in a test is a failure report. The workspace denies these in library
// code, where a panic would take the reader's window with it.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::path::PathBuf;

use girsa_app::gedolah::{self, Kept, Profiles};
use girsa_app::view::{GedolahChoices, GedolahView};
use girsa_app::{Axis, PaneId, Session, Shelf, Standing, Workspace};

const GEMARA: &str = "bavli/berakhot";
const RASHI: &str = "bavli/rashi-on-berakhot";
const TOSAFOT: &str = "bavli/tosafot-on-berakhot";
const PNEI_YEHOSHUA: &str = "pnei-yehoshua-on-berakhot";
const CHUMASH: &str = "genesis";
const ORACH_CHAYIM: &str = "shulchan-arukh/orach-chayim";
const YOREH_DEAH: &str = "shulchan-arukh/yoreh-deah";
const CHOSHEN_MISHPAT: &str = "shulchan-arukh/choshen-mishpat";
const SHACH: &str = "siftei-kohen-on-shulchan-arukh/yoreh-deah";
const TAZ_YD: &str = "turei-zahav-on-shulchan-arukh/yoreh-deah";
const TAZ_OC: &str = "turei-zahav-on-shulchan-arukh/orach-chayim";

/// A personal layer of this test's own, emptied first: these tests write
/// `mefarshim.json` and a session, and two of them sharing a directory would
/// be reading each other's shelves.
fn personal(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("girsa-gedolah-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a personal layer");
    dir
}

fn shelf(personal: &std::path::Path) -> Shelf {
    Shelf::open(girsa_fixture::linked().root(), personal).expect("the shelf opens")
}

/// Open a sefer the way a click on the shelf does.
fn open(workspace: &mut Workspace, shelf: &Shelf, profiles: &Profiles, slug: &str) -> PaneId {
    gedolah::open(workspace, Some(shelf), profiles, slug, None, false)
}

/// Put a sefer in the column after the last one, following the base — what
/// the window's `openBeside` does with each row picked at the door.
fn beside(workspace: &mut Workspace, base: PaneId, slug: &str) -> PaneId {
    let last = workspace
        .active_tab()
        .and_then(|tab| tab.layout.panes().last().copied())
        .expect("a tab with a pane in it");
    let new = workspace
        .split(last, Axis::Vertical, slug, true)
        .expect("a column opens");
    workspace.set_follows(new, Some(base));
    new
}

/// The seforim in the active tab, in the order their columns stand.
fn columns(workspace: &Workspace) -> Vec<String> {
    let tab = workspace.active_tab().expect("a tab");
    tab.layout
        .panes()
        .into_iter()
        .filter_map(|id| tab.pane(id))
        .map(|pane| pane.slug.clone())
        .collect()
}

/// Build columns by hand the way a reader does — from the door, one after
/// another — and keep them for the shelf `depth` levels above the sefer's own.
fn keep_by_hand(
    workspace: &mut Workspace,
    shelf: &Shelf,
    profiles: &mut Profiles,
    base: &str,
    columns: &[&str],
    depth: usize,
) -> String {
    let pane = workspace.open(base, None);
    for slug in columns {
        beside(workspace, pane, slug);
    }
    let above = gedolah::shelves_above(shelf, base);
    let key = above.get(depth).expect("a shelf that far up").clone();
    gedolah::keep(workspace, shelf, profiles, &key).expect("there is something to keep");
    key
}

#[test]
fn the_shelves_above_a_sefer_are_its_own_and_then_each_one_that_hangs_under() {
    let personal = personal("above");
    let shelf = shelf(&personal);
    let above = gedolah::shelves_above(&shelf, GEMARA);
    assert!(
        above.len() >= 2,
        "{above:?}: a masechta stands under a seder under Bavli"
    );
    for pair in above.windows(2) {
        assert_eq!(
            shelf.arrangement().parent_of(&pair[0]).as_deref(),
            Some(pair[1].as_str()),
            "{above:?}: each shelf is the one the shelf before it hangs under"
        );
    }
    assert_eq!(
        shelf.arrangement().parent_of(above.last().unwrap()),
        None,
        "{above:?}: and the last of them is at the top"
    );
    assert!(
        gedolah::shelves_above(&shelf, "no-such-sefer").is_empty(),
        "a sefer the shelf does not hold stands on no shelf"
    );
}

#[test]
fn the_mefarshim_on_a_sefer_are_the_ones_the_corpus_places_on_it() {
    let personal = personal("on");
    let shelf = shelf(&personal);
    let on: Vec<&str> = gedolah::standing_on(&shelf, YOREH_DEAH)
        .iter()
        .map(|work| work.slug.as_str())
        .collect();
    assert!(on.contains(&SHACH) && on.contains(&TAZ_YD), "{on:?}");
    assert!(
        !on.contains(&TAZ_OC),
        "{on:?}: the Taz on Orach Chayim is not a mefaresh on Yoreh De'ah"
    );
    // The other direction is not a mefaresh: Rashi's base is the Gemara, and
    // the Gemara is not a commentary on Rashi.
    let on_rashi: Vec<&str> = gedolah::standing_on(&shelf, RASHI)
        .iter()
        .map(|work| work.slug.as_str())
        .collect();
    assert!(!on_rashi.contains(&GEMARA), "{on_rashi:?}");
}

#[test]
fn a_masechta_and_a_chumash_each_open_with_the_set_kept_for_their_own_shelf() {
    let personal = personal("two-shelves");
    let shelf = shelf(&personal);
    let mut profiles = Profiles::default();

    // Built once, by hand, on each.
    let mut building = Workspace::default();
    let top = gedolah::shelves_above(&shelf, GEMARA).len() - 1;
    let shas = keep_by_hand(
        &mut building,
        &shelf,
        &mut profiles,
        GEMARA,
        &[RASHI, TOSAFOT],
        top,
    );
    let top = gedolah::shelves_above(&shelf, CHUMASH).len() - 1;
    let tanakh = keep_by_hand(
        &mut building,
        &shelf,
        &mut profiles,
        CHUMASH,
        &[
            "ramban-on-genesis",
            "ibn-ezra-on-genesis",
            "rashi-on-genesis",
        ],
        top,
    );
    assert_ne!(
        shas, tanakh,
        "the two seforim stand under different shelves"
    );

    // Another evening: nothing open, and the two files read back.
    let (read_back, trouble) = Profiles::load(&personal);
    assert_eq!(read_back, profiles, "keeping wrote the file");
    let profiles = read_back;
    assert_eq!(trouble, None);

    let mut workspace = Workspace::default();
    open(&mut workspace, &shelf, &profiles, GEMARA);
    assert_eq!(columns(&workspace), [GEMARA, RASHI, TOSAFOT]);
    assert_eq!(
        workspace
            .active_tab()
            .unwrap()
            .gedolah
            .as_ref()
            .unwrap()
            .shelf,
        shas
    );

    open(&mut workspace, &shelf, &profiles, CHUMASH);
    assert_eq!(
        columns(&workspace),
        [
            CHUMASH,
            "ramban-on-genesis",
            "ibn-ezra-on-genesis",
            "rashi-on-genesis"
        ],
        "a different set, in the order its columns were kept in"
    );
    assert_eq!(
        workspace
            .active_tab()
            .unwrap()
            .gedolah
            .as_ref()
            .unwrap()
            .shelf,
        tanakh
    );
}

#[test]
fn rashi_is_one_class_on_a_masechta_and_on_a_chumash_however_his_name_is_written() {
    let personal = personal("one-man");
    let shelf = shelf(&personal);
    let mut profiles = Profiles::default();
    let mut building = Workspace::default();
    // Kept on the masechta, where the catalogue writes him with an ASCII quote,
    // for the very top of the bookcase...
    let pane = building.open(GEMARA, None);
    beside(&mut building, pane, RASHI);
    let tab = building.active_tab().unwrap().clone();
    let kept = gedolah::keeping(&tab, &shelf).kept;
    assert_eq!(kept.len(), 1);
    assert_eq!(
        kept[0].name, "רש\"י",
        "named as the sefer he was kept from names him"
    );
    assert_eq!(kept[0].en_name.as_deref(), Some("Rashi"));

    // ...and applied on the chumash, where it writes him with a gershayim.
    let tanakh = gedolah::shelves_above(&shelf, CHUMASH)
        .last()
        .unwrap()
        .clone();
    profiles.keep(&tanakh, kept);
    let (_, classes) = gedolah::seating(&shelf, &profiles, CHUMASH).expect("a gedolah");
    assert_eq!(classes[0].works, ["rashi-on-genesis"]);
}

#[test]
fn a_class_with_nothing_on_this_sefer_is_still_a_class_of_its_gedolah() {
    let personal = personal("absent");
    let shelf = shelf(&personal);
    let mut profiles = Profiles::default();
    let mut building = Workspace::default();
    // The Shach and the Taz, kept standing on Yoreh De'ah for the shelf the
    // four chalakim share.
    let key = keep_by_hand(
        &mut building,
        &shelf,
        &mut profiles,
        YOREH_DEAH,
        &[SHACH, TAZ_YD],
        0,
    );
    assert!(
        gedolah::shelves_above(&shelf, ORACH_CHAYIM).contains(&key),
        "{key}: Orach Chayim stands under the shelf Yoreh De'ah does"
    );

    // Orach Chayim has a Taz and no Shach.
    let mut workspace = Workspace::default();
    open(&mut workspace, &shelf, &profiles, ORACH_CHAYIM);
    assert_eq!(columns(&workspace), [ORACH_CHAYIM, TAZ_OC]);
    let tab = workspace.active_tab().unwrap();
    let gedolah = tab
        .gedolah
        .as_ref()
        .expect("Orach Chayim opens as a gedolah");
    let standing: Vec<(&str, Standing)> = gedolah
        .classes
        .iter()
        .map(|class| (class.name.as_str(), tab.standing(class)))
        .collect();
    assert_eq!(
        standing,
        [
            ("שבתי כהן", Standing::Absent),
            ("דוד הלוי סגל", Standing::Open)
        ],
        "the Shach is named and absent, not missing"
    );

    // Choshen Mishpat has neither on this shelf. A gedolah of two empty lanes is
    // not what was kept, so it opens as a sefer.
    open(&mut workspace, &shelf, &profiles, CHOSHEN_MISHPAT);
    assert_eq!(columns(&workspace), [CHOSHEN_MISHPAT]);
    assert_eq!(workspace.active_tab().unwrap().gedolah, None);
}

#[test]
fn keeping_again_from_a_gedolah_does_not_drop_the_class_that_has_nothing_here() {
    let personal = personal("again");
    let shelf = shelf(&personal);
    let mut profiles = Profiles::default();
    let mut building = Workspace::default();
    let key = keep_by_hand(
        &mut building,
        &shelf,
        &mut profiles,
        YOREH_DEAH,
        &[SHACH, TAZ_YD],
        0,
    );

    let mut workspace = Workspace::default();
    let base = open(&mut workspace, &shelf, &profiles, ORACH_CHAYIM);
    // The reader adds the Mishnah Berurah here and presses keep. The Shach has
    // no column on this sefer — and is still kept for the shelf.
    beside(&mut workspace, base, "mishnah-berurah");
    let keeping = gedolah::keeping(workspace.active_tab().unwrap(), &shelf);
    let names: Vec<&str> = keeping.kept.iter().map(|kept| kept.name.as_str()).collect();
    assert_eq!(names, ["שבתי כהן", "דוד הלוי סגל", "ישראל מאיר הכהן"]);

    // Shut the Taz and keep: that one goes, because shutting it was a choice.
    let taz = workspace
        .active_tab()
        .unwrap()
        .panes
        .iter()
        .find(|pane| pane.slug == TAZ_OC)
        .unwrap()
        .id;
    workspace.close(taz);
    let keeping = gedolah::keeping(workspace.active_tab().unwrap(), &shelf);
    let names: Vec<&str> = keeping.kept.iter().map(|kept| kept.name.as_str()).collect();
    assert_eq!(names, ["שבתי כהן", "ישראל מאיר הכהן"]);
    profiles.keep(&key, keeping.kept);
    assert_eq!(profiles.of[&key].len(), 2);
}

#[test]
fn a_mefaresh_the_catalogue_names_no_author_for_is_said_and_not_kept() {
    let personal = personal("unnamed");
    let shelf = shelf(&personal);
    let mut workspace = Workspace::default();
    let base = workspace.open(GEMARA, None);
    beside(&mut workspace, base, RASHI);
    beside(&mut workspace, base, PNEI_YEHOSHUA);
    let keeping = gedolah::keeping(workspace.active_tab().unwrap(), &shelf);
    assert_eq!(
        keeping.kept,
        [Kept {
            class: girsa_hebrew::normalize("רש\"י"),
            name: "רש\"י".to_string(),
            en_name: Some("Rashi".to_string()),
        }]
    );
    assert_eq!(
        keeping.unnamed,
        [PNEI_YEHOSHUA],
        "it has no author to be found by on the next masechta, and that is said"
    );
}

#[test]
fn a_sefer_beside_the_base_that_is_not_a_mefaresh_on_it_is_not_a_class() {
    let personal = personal("not-a-mefaresh");
    let shelf = shelf(&personal);
    let mut workspace = Workspace::default();
    let base = workspace.open(ORACH_CHAYIM, None);
    // The Tur keeps the Shulchan Arukh's order and has an author. It follows
    // the base and it is not a commentary on it.
    beside(&mut workspace, base, "tur/orach-chayim");
    beside(&mut workspace, base, TAZ_OC);
    let keeping = gedolah::keeping(workspace.active_tab().unwrap(), &shelf);
    let names: Vec<&str> = keeping.kept.iter().map(|kept| kept.name.as_str()).collect();
    assert_eq!(names, ["דוד הלוי סגל"]);
    assert!(keeping.unnamed.is_empty(), "{:?}", keeping.unnamed);
}

#[test]
fn the_nearer_shelf_decides_and_forgetting_it_gives_the_sefer_back_to_the_one_above() {
    let personal = personal("nearer");
    let shelf = shelf(&personal);
    let mut profiles = Profiles::default();
    let mut building = Workspace::default();
    let above = gedolah::shelves_above(&shelf, GEMARA);
    let top = above.len() - 1;
    keep_by_hand(
        &mut building,
        &shelf,
        &mut profiles,
        GEMARA,
        &[RASHI, TOSAFOT],
        top,
    );
    let mut building = Workspace::default();
    keep_by_hand(&mut building, &shelf, &mut profiles, GEMARA, &[TOSAFOT], 0);

    let mut workspace = Workspace::default();
    open(&mut workspace, &shelf, &profiles, GEMARA);
    assert_eq!(
        columns(&workspace),
        [GEMARA, TOSAFOT],
        "the masechta's own shelf decides"
    );

    assert!(profiles.forget(&above[0]));
    let mut workspace = Workspace::default();
    open(&mut workspace, &shelf, &profiles, GEMARA);
    assert_eq!(columns(&workspace), [GEMARA, RASHI, TOSAFOT]);
}

#[test]
fn a_sefer_that_is_already_open_is_gone_to_and_not_seated_a_second_time() {
    let personal = personal("already-open");
    let shelf = shelf(&personal);
    let mut profiles = Profiles::default();
    let mut building = Workspace::default();
    let top = gedolah::shelves_above(&shelf, GEMARA).len() - 1;
    keep_by_hand(&mut building, &shelf, &mut profiles, GEMARA, &[RASHI], top);

    let mut workspace = Workspace::default();
    let first = open(&mut workspace, &shelf, &profiles, GEMARA);
    // The reader shuts Rashi, reads something else, and asks for Berakhos
    // again. That is *go to it*, and the column they shut stays shut.
    let rashi = workspace.active_tab().unwrap().panes[1].id;
    workspace.close(rashi);
    workspace.open_tab(CHOSHEN_MISHPAT, None);
    let again = open(&mut workspace, &shelf, &profiles, GEMARA);
    assert_eq!(again, first);
    assert_eq!(columns(&workspace), [GEMARA]);
}

#[test]
fn the_gedolah_comes_back_with_the_session_it_was_open_in() {
    let personal = personal("session");
    let shelf = shelf(&personal);
    let mut profiles = Profiles::default();
    let mut building = Workspace::default();
    keep_by_hand(
        &mut building,
        &shelf,
        &mut profiles,
        YOREH_DEAH,
        &[SHACH, TAZ_YD],
        0,
    );

    let mut session = Session::default();
    open(&mut session.workspace, &shelf, &profiles, ORACH_CHAYIM);
    let path = personal.join("session.json");
    session.save(&path).expect("the session is written");

    let (back, trouble) = Session::load(&path);
    assert_eq!(trouble, None);
    assert_eq!(back.workspace, session.workspace);
    let tab = back.workspace.active_tab().unwrap();
    let gedolah = tab.gedolah.as_ref().expect("the tab is still a gedolah");
    assert_eq!(gedolah.classes.len(), 2);
    assert_eq!(tab.standing(&gedolah.classes[0]), Standing::Absent);
}

#[test]
fn the_window_is_told_how_every_class_stands_and_where_the_columns_could_be_kept() {
    let personal = personal("view");
    let shelf = shelf(&personal);
    let mut profiles = Profiles::default();
    let mut building = Workspace::default();
    let key = keep_by_hand(
        &mut building,
        &shelf,
        &mut profiles,
        YOREH_DEAH,
        &[SHACH, TAZ_YD],
        0,
    );

    // A sefer on its own has nothing to say.
    let mut workspace = Workspace::default();
    workspace.open(CHOSHEN_MISHPAT, None);
    assert!(GedolahView::of(workspace.active_tab().unwrap(), &shelf, &profiles).is_none());

    // A gedolah says all of it: the shelf it was opened from, each class and how
    // it stands, and a column opened since as one that is not kept.
    let base = open(&mut workspace, &shelf, &profiles, ORACH_CHAYIM);
    beside(&mut workspace, base, "mishnah-berurah");
    beside(&mut workspace, base, "magen-avraham");
    let view =
        GedolahView::of(workspace.active_tab().unwrap(), &shelf, &profiles).expect("a gedolah");
    assert_eq!(view.base, base);
    let kept = view.kept.as_ref().expect("it was opened from a shelf");
    assert_eq!(kept.key, key);
    assert!(kept.kept);
    let said: Vec<(&str, &str, bool)> = view
        .classes
        .iter()
        .map(|class| (class.name.as_str(), class.standing.as_str(), class.kept))
        .collect();
    assert_eq!(
        said,
        [
            ("שבתי כהן", "absent", true),
            ("דוד הלוי סגל", "open", true),
            ("ישראל מאיר הכהן", "open", false),
        ]
    );
    assert_eq!(view.unnamed, ["magen-avraham"]);
    assert_eq!(view.keeps, 3, "the Shach, the Taz and the Mishnah Berurah");
    let shelves: Vec<&str> = view.shelves.iter().map(|row| row.key.as_str()).collect();
    assert_eq!(shelves, gedolah::shelves_above(&shelf, ORACH_CHAYIM));
    assert!(view.shelves.iter().all(|row| !row.title.is_empty()));
    assert_eq!(
        view.shelves.iter().filter(|row| row.kept).count(),
        1,
        "one of the shelves above this sefer has classes kept for it"
    );

    // Columns nobody has kept are offered for keeping, and say they are not.
    let mut workspace = Workspace::default();
    let base = workspace.open(GEMARA, None);
    beside(&mut workspace, base, RASHI);
    let view =
        GedolahView::of(workspace.active_tab().unwrap(), &shelf, &profiles).expect("columns");
    assert!(view.kept.is_none());
    assert_eq!(view.classes.len(), 1);
    assert!(!view.classes[0].kept);
    assert_eq!(view.classes[0].en_name.as_deref(), Some("Rashi"));
    assert_eq!(view.keeps, 1);

    // Only a mefaresh with no author beside it: there is a strip, because the
    // reader should be told why this one cannot be kept, and nothing to keep.
    let mut workspace = Workspace::default();
    let base = workspace.open(GEMARA, None);
    beside(&mut workspace, base, PNEI_YEHOSHUA);
    let view =
        GedolahView::of(workspace.active_tab().unwrap(), &shelf, &profiles).expect("a strip");
    assert_eq!((view.keeps, view.unnamed.len()), (0, 1));
}

#[test]
fn keeping_makes_the_tab_a_gedolah_of_what_is_on_the_screen_and_opens_nothing() {
    let personal = personal("keep");
    let shelf = shelf(&personal);
    let mut profiles = Profiles::default();
    let mut workspace = Workspace::default();
    let base = workspace.open(YOREH_DEAH, None);
    beside(&mut workspace, base, SHACH);
    let key = gedolah::shelves_above(&shelf, YOREH_DEAH)[0].clone();
    let before = workspace.active_tab().unwrap().layout.clone();

    let keeping = gedolah::keep(&mut workspace, &shelf, &mut profiles, &key).expect("kept");
    assert_eq!(keeping.kept.len(), 1);
    assert_eq!(profiles.of[&key], keeping.kept);
    let tab = workspace.active_tab().unwrap();
    assert_eq!(tab.layout, before, "keeping is not opening");
    let gedolah = tab.gedolah.as_ref().expect("the tab is a gedolah now");
    assert_eq!((gedolah.base, gedolah.shelf.as_str()), (base, key.as_str()));
    assert_eq!(gedolah.classes[0].works, [SHACH]);
}

#[test]
fn there_is_nothing_to_keep_where_no_named_mefaresh_stands_beside_a_sefer() {
    let personal = personal("nothing");
    let shelf = shelf(&personal);
    let mut profiles = Profiles::default();
    let key = gedolah::shelves_above(&shelf, GEMARA)[0].clone();
    let refused = |workspace: &mut Workspace, profiles: &mut Profiles| {
        gedolah::keep(workspace, &shelf, profiles, &key).expect_err("nothing to keep")
    };

    // Nothing open at all, then one sefer on its own.
    let mut workspace = Workspace::default();
    assert!(refused(&mut workspace, &mut profiles).starts_with("nothing-to-keep:"));
    let base = workspace.open(GEMARA, None);
    assert!(refused(&mut workspace, &mut profiles).starts_with("nothing-to-keep:"));

    // A mefaresh with no author is beside it, and that is still nothing that
    // can be found again on the next masechta.
    beside(&mut workspace, base, PNEI_YEHOSHUA);
    assert!(refused(&mut workspace, &mut profiles).starts_with("nothing-to-keep:"));
    assert_eq!(profiles, Profiles::default(), "and nothing was written");
    assert_eq!(workspace.active_tab().unwrap().gedolah, None);
}

#[test]
fn columns_are_not_kept_for_a_shelf_their_sefer_does_not_stand_on() {
    let personal = personal("wrong-shelf");
    let shelf = shelf(&personal);
    let mut profiles = Profiles::default();
    let mut workspace = Workspace::default();
    let base = workspace.open(GEMARA, None);
    beside(&mut workspace, base, RASHI);
    let tanakh = gedolah::shelves_above(&shelf, CHUMASH)
        .last()
        .unwrap()
        .clone();
    let said = gedolah::keep(&mut workspace, &shelf, &mut profiles, &tanakh)
        .expect_err("Berakhos is not under Tanach");
    assert!(said.starts_with("no-such:"), "{said}");
    assert_eq!(profiles, Profiles::default());
}

#[test]
fn forgetting_a_shelf_stops_its_seforim_opening_with_columns_and_shuts_none() {
    let personal = personal("forget");
    let shelf = shelf(&personal);
    let mut profiles = Profiles::default();
    let mut workspace = Workspace::default();
    let key = keep_by_hand(
        &mut workspace,
        &shelf,
        &mut profiles,
        YOREH_DEAH,
        &[SHACH, TAZ_YD],
        0,
    );

    assert_eq!(
        gedolah::forget(&mut workspace, &personal, &mut profiles, &key),
        Ok(true)
    );
    assert_eq!(profiles, Profiles::default());
    assert_eq!(
        columns(&workspace),
        [YOREH_DEAH, SHACH, TAZ_YD],
        "nobody shut them"
    );
    assert_eq!(workspace.active_tab().unwrap().gedolah, None);
    assert_eq!(
        gedolah::forget(&mut workspace, &personal, &mut profiles, &key),
        Ok(false),
        "twice is nothing"
    );

    open(&mut workspace, &shelf, &profiles, ORACH_CHAYIM);
    assert_eq!(columns(&workspace), [ORACH_CHAYIM]);
}

#[test]
fn a_second_view_of_a_sefer_in_a_new_tab_opens_with_its_mefarshim_too() {
    let personal = personal("second-view");
    let shelf = shelf(&personal);
    let mut profiles = Profiles::default();
    let mut building = Workspace::default();
    keep_by_hand(
        &mut building,
        &shelf,
        &mut profiles,
        YOREH_DEAH,
        &[SHACH],
        0,
    );

    let mut workspace = Workspace::default();
    open(&mut workspace, &shelf, &profiles, YOREH_DEAH);
    gedolah::open(
        &mut workspace,
        Some(&shelf),
        &profiles,
        YOREH_DEAH,
        None,
        true,
    );
    assert_eq!(workspace.tabs.len(), 2);
    assert_eq!(columns(&workspace), [YOREH_DEAH, SHACH]);
}

#[test]
fn a_window_with_no_shelf_still_opens_a_sefer_and_what_is_kept_cannot_apply() {
    let mut workspace = Workspace::default();
    let pane = gedolah::open(
        &mut workspace,
        None,
        &Profiles::default(),
        GEMARA,
        None,
        false,
    );
    assert_eq!(columns(&workspace), [GEMARA]);
    assert_eq!(workspace.active_tab().unwrap().focused, pane);
}

#[test]
fn a_layer_that_will_not_take_the_write_keeps_nothing_and_says_so() {
    let personal = personal("read-only");
    let shelf = shelf(&personal);
    let mut profiles = Profiles::default();
    let mut workspace = Workspace::default();
    let base = workspace.open(GEMARA, None);
    beside(&mut workspace, base, RASHI);
    let key = gedolah::shelves_above(&shelf, GEMARA)[0].clone();
    // A directory where the file should be: the write cannot land.
    std::fs::create_dir_all(gedolah::path_in(&personal)).unwrap();

    let said = gedolah::keep(&mut workspace, &shelf, &mut profiles, &key).expect_err("refused");
    assert!(said.starts_with("read-only:"), "{said}");
    assert_eq!(
        profiles,
        Profiles::default(),
        "nothing is kept in memory either"
    );
    assert_eq!(workspace.active_tab().unwrap().gedolah, None);
}

#[test]
fn an_empty_profile_entry_is_not_shown_as_a_kept_shelf_or_a_kept_tab() {
    let personal = personal("empty-view");
    let shelf = shelf(&personal);
    let mut profiles = Profiles::default();
    let mut building = Workspace::default();
    let key = keep_by_hand(
        &mut building,
        &shelf,
        &mut profiles,
        YOREH_DEAH,
        &[SHACH],
        0,
    );

    let mut workspace = Workspace::default();
    open(&mut workspace, &shelf, &profiles, YOREH_DEAH);
    // What a hand edit or an older writer can leave behind under a shelf.
    profiles.of.insert(key.clone(), Vec::new());

    let view = GedolahView::of(workspace.active_tab().unwrap(), &shelf, &profiles)
        .expect("the tab is still a gedolah");
    assert_eq!(
        view.kept.as_ref().map(|kept| kept.kept),
        Some(false),
        "a shelf with an empty entry is not a shelf that keeps classes"
    );
    let row = view
        .shelves
        .iter()
        .find(|row| row.key == key)
        .expect("the shelf the tab was opened from is above it");
    assert!(!row.kept);
    assert!(
        gedolah::kept_profiles(&shelf, &profiles).is_empty(),
        "and there is no kept profile to list"
    );
}

#[test]
fn every_shelf_that_keeps_classes_is_listed_with_its_title_and_classes() {
    let personal = personal("kept-list");
    let shelf = shelf(&personal);
    let mut profiles = Profiles::default();
    let mut building = Workspace::default();
    let shas = gedolah::shelves_above(&shelf, GEMARA)
        .last()
        .unwrap()
        .clone();
    let tanakh = gedolah::shelves_above(&shelf, CHUMASH)
        .last()
        .unwrap()
        .clone();
    assert_ne!(shas, tanakh);
    for (base, columns, key) in [
        (GEMARA, &[RASHI, TOSAFOT][..], &shas),
        (CHUMASH, &["rashi-on-genesis"][..], &tanakh),
    ] {
        let pane = building.open(base, None);
        for slug in columns {
            beside(&mut building, pane, slug);
        }
        gedolah::keep(&mut building, &shelf, &mut profiles, key).expect("kept");
    }
    profiles.of.insert("שלך-9".to_string(), Vec::new());

    let listed = gedolah::kept_profiles(&shelf, &profiles);
    let keys: Vec<&str> = listed.iter().map(|row| row.key.as_str()).collect();
    let mut expected = vec![shas.as_str(), tanakh.as_str()];
    expected.sort_unstable();
    assert_eq!(
        keys, expected,
        "in shelf key order, and only shelves that keep"
    );
    for row in &listed {
        assert!(!row.title.is_empty(), "{} is named", row.key);
    }
    let row = |key: &str| {
        listed
            .iter()
            .find(|row| row.key == key)
            .expect("a listed shelf")
    };
    assert_eq!(
        row(&shas).classes.len(),
        2,
        "the Shas profile keeps Rashi and Tosafot"
    );
    assert_eq!(
        row(&tanakh).classes.len(),
        1,
        "the Tanakh profile keeps Rashi"
    );
    assert_eq!(row(&tanakh).classes[0].en_name.as_deref(), Some("Rashi"));
}

#[test]
fn the_classes_a_sefer_offers_are_one_per_commentator_with_all_his_seforim_here() {
    let personal = personal("available");
    let shelf = shelf(&personal);
    let offered = gedolah::available(&shelf, YOREH_DEAH);
    let shach = girsa_hebrew::normalize("שבתי כהן");
    let taz = girsa_hebrew::normalize("דוד הלוי סגל");
    let by = |key: &str| {
        offered
            .iter()
            .find(|class| class.key == key)
            .unwrap_or_else(|| panic!("{key} is offered on Yoreh De'ah"))
    };
    assert_eq!(by(&shach).works, [SHACH]);
    assert_eq!(by(&shach).name, "שבתי כהן");
    assert_eq!(by(&taz).works, [TAZ_YD]);
    assert_eq!(by(&taz).name, "דוד הלוי סגל");

    // One class per commentator, and every named mefaresh on this sefer in
    // exactly one of them.
    let mut keys: Vec<&str> = offered.iter().map(|class| class.key.as_str()).collect();
    let before = keys.len();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), before, "no commentator is two classes");
    assert!(offered.iter().all(|class| !class.works.is_empty()));
    let mut works: Vec<&str> = offered
        .iter()
        .flat_map(|class| class.works.iter().map(String::as_str))
        .collect();
    works.sort_unstable();
    let mut standing: Vec<&str> = gedolah::standing_on(&shelf, YOREH_DEAH)
        .iter()
        .filter(|work| work.author.is_some())
        .map(|work| work.slug.as_str())
        .collect();
    standing.sort_unstable();
    assert_eq!(works, standing);
}

#[test]
fn a_reader_can_choose_classes_from_the_shelfs_list_and_a_missing_one_stays_a_class() {
    let personal = personal("choose-list");
    let shelf = shelf(&personal);
    let mut profiles = Profiles::default();
    let shach = girsa_hebrew::normalize("שבתי כהן");
    let taz = girsa_hebrew::normalize("דוד הלוי סגל");

    // Standing on Orach Chayim, which has the Taz and no Shach.
    let mut workspace = Workspace::default();
    let base = workspace.open(ORACH_CHAYIM, None);
    let key = gedolah::shelves_above(&shelf, ORACH_CHAYIM)[0].clone();
    let chosen = gedolah::choose(
        &mut workspace,
        &shelf,
        &mut profiles,
        &key,
        &[shach.clone(), taz.clone()],
    )
    .expect("classes chosen");
    assert_eq!(chosen.len(), 2);
    assert_eq!(chosen[0].key, shach);
    assert!(
        chosen[0].works.is_empty(),
        "the Shach has nothing on Orach Chayim"
    );
    assert_eq!(chosen[0].name, "שבתי כהן");
    assert_eq!(chosen[1].works, [TAZ_OC]);

    // The profile is written and read back with both classes, the absent one
    // included, and the tab is a gedolah of them.
    let (back, trouble) = Profiles::load(&personal);
    assert_eq!(trouble, None);
    assert_eq!(back, profiles);
    assert_eq!(profiles.of[&key].len(), 2);
    assert_eq!(profiles.of[&key][0].class, shach);
    let tab = workspace.active_tab().unwrap();
    let gedolah = tab.gedolah.as_ref().expect("the tab is a gedolah");
    assert_eq!((gedolah.base, gedolah.shelf.as_str()), (base, key.as_str()));
    assert_eq!(tab.standing(&gedolah.classes[0]), Standing::Absent);
    assert_eq!(tab.standing(&gedolah.classes[1]), Standing::Open);
    assert_eq!(columns(&workspace), [ORACH_CHAYIM, TAZ_OC]);

    // Choosing only the Shach now keeps only the Shach — and does not shut the
    // Taz column a reader may still be reading.
    let again = gedolah::choose(
        &mut workspace,
        &shelf,
        &mut profiles,
        &key,
        std::slice::from_ref(&shach),
    )
    .expect("chosen again");
    assert_eq!(again.len(), 1);
    assert_eq!(profiles.of[&key].len(), 1);
    assert_eq!(profiles.of[&key][0].class, shach);
    assert_eq!(
        columns(&workspace),
        [ORACH_CHAYIM, TAZ_OC],
        "unchoosing a class shuts no column"
    );
}

#[test]
fn choosing_classes_refuses_a_wrong_shelf_an_unknown_class_and_a_layer_that_will_not_take_it() {
    let personal = personal("choose-refuse");
    let shelf = shelf(&personal);
    let mut profiles = Profiles::default();
    let mut workspace = Workspace::default();
    workspace.open(ORACH_CHAYIM, None);
    let key = gedolah::shelves_above(&shelf, ORACH_CHAYIM)[0].clone();
    let taz = girsa_hebrew::normalize("דוד הלוי סגל");

    let said = gedolah::choose(&mut workspace, &shelf, &mut profiles, &key, &[])
        .expect_err("nothing chosen");
    assert!(said.starts_with("nothing-to-keep:"), "{said}");

    let said = gedolah::choose(
        &mut workspace,
        &shelf,
        &mut profiles,
        &key,
        &["no-such-commentator".to_string()],
    )
    .expect_err("unknown class");
    assert!(said.starts_with("no-such:"), "{said}");

    let tanakh = gedolah::shelves_above(&shelf, CHUMASH)
        .last()
        .unwrap()
        .clone();
    let said = gedolah::choose(
        &mut workspace,
        &shelf,
        &mut profiles,
        &tanakh,
        std::slice::from_ref(&taz),
    )
    .expect_err("wrong shelf");
    assert!(said.starts_with("no-such:"), "{said}");
    assert_eq!(profiles, Profiles::default(), "and nothing was written");

    // A directory where the file should be: the write cannot land.
    std::fs::create_dir_all(gedolah::path_in(&personal)).unwrap();
    let said = gedolah::choose(
        &mut workspace,
        &shelf,
        &mut profiles,
        &key,
        std::slice::from_ref(&taz),
    )
    .expect_err("read-only");
    assert!(said.starts_with("read-only:"), "{said}");
    assert_eq!(
        profiles,
        Profiles::default(),
        "nothing kept in memory either"
    );
    assert_eq!(workspace.active_tab().unwrap().gedolah, None);
}

#[test]
fn the_chooser_is_given_the_shelfs_list_the_shelves_and_every_kept_profile() {
    let personal = personal("choices");
    let shelf = shelf(&personal);
    let mut profiles = Profiles::default();
    let taz = girsa_hebrew::normalize("דוד הלוי סגל");

    let mut workspace = Workspace::default();
    assert_eq!(
        GedolahChoices::of(&workspace, &shelf, &profiles),
        None,
        "no sefer is open to choose beside"
    );

    // One pane that nothing follows yet: the same rule `choose` uses, so the
    // list offered here is one the command behind a tick will accept.
    workspace.open(ORACH_CHAYIM, None);
    let choices = GedolahChoices::of(&workspace, &shelf, &profiles).expect("a sefer is open");
    assert_eq!(choices.base, ORACH_CHAYIM);
    assert_eq!(
        choices.shelves[0].key,
        gedolah::shelves_above(&shelf, ORACH_CHAYIM)[0]
    );
    assert!(
        choices
            .classes
            .iter()
            .any(|class| class.class == taz && class.works == [TAZ_OC]),
        "the Taz is offered with his sefer on Orach Chayim"
    );
    assert!(
        gedolah::kept_profiles(&shelf, &profiles).is_empty(),
        "no shelf keeps anything yet"
    );

    // Kept from the list, the same view carries the shelf and what it keeps.
    let key = choices.shelves[0].key.clone();
    gedolah::choose(
        &mut workspace,
        &shelf,
        &mut profiles,
        &key,
        std::slice::from_ref(&taz),
    )
    .expect("the Taz chosen for the shelf");
    let choices = GedolahChoices::of(&workspace, &shelf, &profiles).expect("a sefer is open");
    assert!(choices.shelves[0].kept);
    let listed = gedolah::kept_profiles(&shelf, &profiles);
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].key, key);
    assert_eq!(listed[0].classes[0].class, taz);
    assert!(
        !listed[0].title.is_empty(),
        "a kept shelf is named, not a bare key"
    );
}
