//! The shell's commands, driven the way the window drives them.
//!
//! # Why this is inside the crate
//!
//! `lib.rs` says *"Everything here is adapter: it holds the open seforim,
//! forwards a question to `girsa_app`, and hands back JSON"* — and that is
//! exactly the half no crate test can reach. `girsa-app`'s tests prove the
//! *answer*; nothing proved the **wiring**: that the command reads the argument
//! it was given, that it asks the crate for the right thing, and that a failure
//! comes back as the JSON the window expects rather than as a panic or a
//! sentence in a log.
//!
//! It lives in `src/` rather than `tests/` because a command is `pub(crate)` and
//! because the state it needs — [`State`] — is the crate's own. `tools/commands.mjs`
//! measures that a command forwards to a `girsa_*` function; this file proves
//! that the forwarding arrives somewhere.
//!
//! # The instrument, and why it is not IPC
//!
//! The first version of this file drove the commands through
//! `tauri::test::get_ipc_response`, which is the door a click goes through. It
//! does not work here, and the reason is measured rather than guessed: the mock
//! runtime builds a `Context` with **no runtime authority**, so every command is
//! refused before its body runs —
//!
//! ```text
//! shelf_tree not allowed. Plugin not found
//! ```
//!
//! — and granting one means building a `RuntimeAuthority` and an ACL by hand
//! through `Context::runtime_authority_mut`, which tauri marks `#[doc(hidden)]`
//! and *"This API is unstable"*. A fence written on an unstable private API is a
//! fence that breaks on a tauri patch release and is deleted rather than fixed.
//!
//! So the commands are called **with the real `tauri::State` a real app holds**
//! (`app.state::<Shared>()`), which is the wiring this file is about: the state
//! the command reaches, the crate function it forwards to, and the shape it hands
//! back. What it is not about — that the command is registered, and that the
//! window passes the argument names the shell declares — is `tools/commands.mjs`,
//! measured over all 153 on every run.
//!
//! # What it does not claim
//!
//! The webview itself: nothing here renders anything, and `app/tools/eyes.mjs` is
//! still the only thing in the repository that has seen a pixel. The window's
//! *behaviour* (a pane, a wheel, a keyboard) is `girsa-desk`'s and the window
//! tests' subject.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::path::PathBuf;
use std::sync::Arc;

use tauri::test::{mock_builder, mock_context, noop_assets, MockRuntime};

use crate::commands::search::Opened;
use crate::state::State;
use crate::Shared;

/// A state with no shelf at all, which is a reader who has not imported yet.
///
/// That reader is the one the window is most likely to get wrong: every command
/// has to answer with a sentence rather than an empty list that looks like a
/// sefer with nothing in it, or worse, a panic.
fn no_shelf(trouble: Option<&str>) -> State {
    State::from_opened(
        Opened {
            shelf: None,
            trouble: trouble.map(str::to_string),
            timeline: None,
            bar: None,
            no_search: None,
            lexicon: None,
            lane: None,
        },
        PathBuf::from("/nonexistent/personal"),
        girsa_app::Session::default(),
        PathBuf::from("/nonexistent/session.json"),
        girsa_app::gedolah::Profiles::default(),
        trouble.map(str::to_string),
    )
}

/// An app with the state managed, so a command can be handed the same
/// `tauri::State` the real window's commands are handed.
fn app(state: State) -> tauri::App<MockRuntime> {
    mock_builder()
        .manage(std::sync::Mutex::new(state) as Shared)
        .build(mock_context(noop_assets()))
        .expect("a mock app")
}

#[test]
fn four_read_only_commands_answer_the_window_without_a_shelf() {
    use tauri::Manager;

    // The instrument first: a state that held a shelf would make the assertions
    // below prove nothing about *no shelf*, so the state is built with none.
    let app = app(no_shelf(Some("no seforim yet")));
    let shared = app.state::<Shared>();

    // `shelf_tree` refuses and says why. Not an empty tree: a reader with no
    // seforim needs the sentence, and an empty array looks like a shelf with
    // nothing in it.
    let tree = crate::commands::shelf::shelf_tree(shared.clone(), None)
        .expect_err("a shelf that is not there is not an empty tree");
    // The refusal is **a code and a sentence**, and the window matches on the
    // code — `girsa_app::trouble::named` is the parser it uses. A refusal that
    // lost its name would still read correctly to a person and would stop
    // matching for the window, which is the failure this pins.
    assert_eq!(
        girsa_app::trouble::named(&tree),
        Some(girsa_app::trouble::Code::NoShelf),
        "the refusal does not carry its code: {tree}"
    );
    assert!(
        tree.ends_with("no seforim yet"),
        "the reader's own sentence is not in the refusal: {tree}"
    );

    // `shelf_works` refuses the same way rather than answering with a list.
    // `Card` has no `Debug`, so the answer is matched rather than `expect_err`ed.
    let works = match crate::commands::shelf::shelf_works(shared.clone(), "Talmud".to_string()) {
        Err(said) => said,
        Ok(cards) => panic!(
            "shelf_works answered with {} cards and no shelf",
            cards.len()
        ),
    };
    assert_eq!(
        girsa_app::trouble::named(&works),
        Some(girsa_app::trouble::Code::NoShelf),
        "shelf_works refuses without its code: {works}"
    );

    // `recent` must **not** refuse: a window with no shelf still shows a recent
    // list, and a refusal there would put an error in front of somebody who has
    // simply not imported yet. This is not the shell's own tolerance — `recent`
    // is written to answer empty (`shelf.rs`: `let Ok(shelf) = … else { return
    // Ok(Vec::new()) }`).
    let recent = crate::commands::shelf::recent(shared.clone()).expect("recent does not refuse");
    assert!(recent.is_empty(), "a fresh session has nothing recent");
    assert_eq!(
        serde_json::to_value(&recent).expect("it serialises"),
        serde_json::json!([]),
        "the window receives an array, not an object and not null"
    );

    // `titles` is the opposite, and that asymmetry is pinned here rather than
    // tidied: it takes the shelf and refuses when there is none. Whether the box
    // should show a refusal for a suggestion list is a question about the window,
    // not about this command — so the contract is asserted as it is, with a name,
    // and any change to it has to be a deliberate change to this line.
    let titles = match crate::commands::shelf::titles(shared, vec!["bavli/berakhot".to_string()]) {
        Err(said) => said,
        Ok(found) => panic!("titles answered with {} cards and no shelf", found.len()),
    };
    assert_eq!(
        girsa_app::trouble::named(&titles),
        Some(girsa_app::trouble::Code::NoShelf),
        "titles refuses without its code: {titles}"
    );
}

#[test]
fn the_state_a_command_reaches_is_the_state_the_window_manages() {
    use tauri::Manager;

    // The negative control for the whole file: if `app.state::<Shared>()` handed
    // back some fresh default instead of the managed state, the test above would
    // pass for the wrong reason. Two states with different trouble sentences have
    // to answer with the two different sentences.
    let first = app(no_shelf(Some("this one")));
    let said = crate::commands::shelf::shelf_tree(first.state::<Shared>(), None)
        .err()
        .unwrap_or_default();
    assert!(said.ends_with("this one"), "{said}");

    let other = app(no_shelf(Some("the other one")));
    let said = crate::commands::shelf::shelf_tree(other.state::<Shared>(), None)
        .err()
        .unwrap_or_default();
    assert!(
        said.ends_with("the other one"),
        "the command did not read the state it was handed: {said}"
    );
}

// ---------------------------------------------------------------------------
// A real shelf, and the commands driven against it (#82)
// ---------------------------------------------------------------------------

use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_PERSONAL: AtomicUsize = AtomicUsize::new(0);

/// A personal layer of this test's own. The fixture shelf is shared and
/// read-only; the reader's notes, marks, repairs and session are not.
fn fresh_personal(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "girsa-shell-{}-{name}-{}",
        std::process::id(),
        NEXT_PERSONAL.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a test personal layer");
    dir
}

/// The same state a window has after startup, over the synthetic shelf and its
/// real index. `with_search` is false for the commands that never ask the
/// engine, so their writes cannot touch the shared fixture index.
fn fixture_state(personal: &std::path::Path, with_search: bool) -> State {
    let fixture = girsa_fixture::indexed();
    let opened = crate::commands::search::open_corpus(
        Ok(fixture.root().to_path_buf()),
        personal,
        girsa_fix::Showing::default(),
    );
    assert!(
        opened.shelf.is_some(),
        "the fixture shelf did not open: {:?}",
        opened.trouble
    );
    let mut state = State::from_opened(
        opened,
        personal.to_path_buf(),
        girsa_app::Session::default(),
        personal.join("session.json"),
        girsa_app::gedolah::Profiles::default(),
        None,
    );
    if !with_search {
        state.bar = None;
        state.no_search = Some("no search index in this test".to_string());
    }
    state
}

fn fixture_app(name: &str, with_search: bool) -> (tauri::App<MockRuntime>, PathBuf) {
    let personal = fresh_personal(name);
    let state = fixture_state(&personal, with_search);
    (app(state), personal)
}

fn refusal(said: &str) -> Option<girsa_app::trouble::Code> {
    girsa_app::trouble::named(said)
}

/// What a command answered when it refused. `Result::expect_err` needs `T:
/// Debug`, and view rows deliberately do not derive it — the wire shape is
/// what the window gets, not a debug dump.
trait Refused {
    fn refused(self, why: &str) -> String;
}

impl<T> Refused for Result<T, String> {
    fn refused(self, why: &str) -> String {
        match self {
            Err(said) => said,
            Ok(_) => panic!("{why}"),
        }
    }
}

#[test]
fn settings_commands_write_what_they_were_given_and_refuse_a_spelling_they_do_not_know() {
    use tauri::Manager;

    let (app, _) = fixture_app("settings", false);
    let shared = app.state::<Shared>().clone();

    crate::commands::panes::set_pointing(shared.clone(), "plain".to_string())
        .expect("plain is a pointing");
    crate::commands::luach::set_shemos(shared.clone(), "as-written".to_string())
        .expect("as-written is a shemos setting");
    crate::commands::cite::set_cite_style(shared.clone(), "english".to_string())
        .expect("english is a citation style");
    crate::commands::luach::set_day_turns_at(shared.clone(), 20).expect("20 is an hour");
    crate::commands::settings::set_language(shared.clone(), girsa_app::session::Language::English)
        .expect("english is a language");
    crate::commands::settings::set_interface(shared.clone(), girsa_app::session::Language::English)
        .expect("english is an interface language");
    crate::commands::settings::set_mefarshim_size(shared.clone(), 140)
        .expect("a size is clamped, not refused");

    {
        let state = shared.lock().expect("unpoisoned");
        assert_eq!(state.session.pointing, girsa_app::session::Pointing::Plain);
        assert_eq!(state.session.shemos, girsa_app::shemos::Shemos::AsWritten);
        assert_eq!(state.session.cite, girsa_cite::CiteStyle::English);
        assert_eq!(state.session.day_turns_at, 20);
        assert_eq!(
            state.session.language,
            girsa_app::session::Language::English
        );
        assert_eq!(
            state.session.interface,
            girsa_app::session::Language::English
        );
        assert!(state.session.mefarshim_size > 0);
    }

    for said in [
        crate::commands::panes::set_pointing(shared.clone(), "nonsense".to_string())
            .refused("an unknown pointing is refused"),
        crate::commands::luach::set_shemos(shared.clone(), "nonsense".to_string())
            .refused("an unknown shemos setting is refused"),
        crate::commands::cite::set_cite_style(shared.clone(), "nonsense".to_string())
            .refused("an unknown citation style is refused"),
        crate::commands::luach::set_day_turns_at(shared.clone(), 25)
            .refused("an hour past 23 is refused"),
    ] {
        assert_eq!(
            refusal(&said),
            Some(girsa_app::trouble::Code::NoSuch),
            "a bad setting did not refuse by name: {said}"
        );
    }
}

#[test]
fn key_bindings_can_be_changed_asked_about_and_put_back() {
    use tauri::Manager;

    let (app, _) = fixture_app("keys", false);
    let shared = app.state::<Shared>().clone();

    let press = girsa_app::keys::Press::parse("Ctrl+Alt+F").expect("a press");
    assert!(
        crate::commands::settings::what_key(shared.clone(), press.clone())
            .expect("what_key answers")
            .is_none(),
        "Ctrl+Alt+F was bound before anybody bound it"
    );

    let rows = crate::commands::settings::bind_key(
        shared.clone(),
        "search".to_string(),
        "Ctrl+Alt+F".to_string(),
    )
    .expect("a valid binding is kept");
    assert!(
        rows.iter()
            .any(|row| row.id == "search" && row.bound.as_deref() == Some("Ctrl+Alt+F")),
        "the returned table does not show the new binding"
    );
    assert_eq!(
        crate::commands::settings::what_key(shared.clone(), press.clone())
            .expect("what_key answers")
            .as_deref(),
        Some("search"),
        "what_key does not resolve the binding just made"
    );

    // An empty `to` removes the reader's binding and restores the shipped one.
    crate::commands::settings::bind_key(shared.clone(), "search".to_string(), String::new())
        .expect("empty rebinds back to the default");
    assert!(
        crate::commands::settings::what_key(shared.clone(), press)
            .expect("what_key answers")
            .is_none(),
        "the removed binding still answers"
    );

    let said =
        crate::commands::settings::bind_key(shared, "search".to_string(), "Ctrl+Shift".to_string())
            .refused("a binding with no key in it is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));
}

#[test]
fn buffers_save_open_rename_and_copy_out_with_the_refusals_the_drawer_expects() {
    use tauri::Manager;

    let (app, personal) = fixture_app("buffers", false);
    let shared = app.state::<Shared>().clone();

    let saved = crate::commands::buffer::buffer_save(
        shared.clone(),
        "shiur".to_string(),
        "פתיחה".to_string(),
    )
    .expect("saving a buffer writes it");
    assert!(saved.ends_with(".ksav"), "{saved}");
    let opened = crate::commands::buffer::buffer_open(shared.clone(), "shiur".to_string())
        .expect("opening the buffer just saved");
    assert_eq!(opened.text, "פתיחה");
    assert_eq!(opened.name, "shiur");
    assert!(std::path::Path::new(&opened.path).exists());

    // Renaming onto a name already in use is refused unless the reader said so.
    crate::commands::buffer::buffer_save(shared.clone(), "other".to_string(), "אחר".to_string())
        .expect("a second buffer saves");
    let said = crate::commands::buffer::buffer_rename(
        shared.clone(),
        "shiur".to_string(),
        "other".to_string(),
        "גוף".to_string(),
        false,
    )
    .refused("renaming onto another buffer is refused without `over`");
    assert_eq!(
        refusal(&said),
        Some(girsa_app::trouble::Code::AlreadyThere),
        "{said}"
    );
    let kept = crate::commands::buffer::buffer_open(shared.clone(), "other".to_string())
        .expect("the occupied buffer is still there");
    assert_eq!(kept.text, "אחר", "the refused rename overwrote the target");

    let renamed = crate::commands::buffer::buffer_rename(
        shared.clone(),
        "shiur".to_string(),
        "other".to_string(),
        "גוף".to_string(),
        true,
    )
    .expect("with `over` the rename lands");
    assert!(renamed.ends_with("other.ksav"), "{renamed}");
    let old = crate::commands::buffer::buffer_open(shared.clone(), "shiur".to_string())
        .expect("the old buffer was left where it was");
    assert_eq!(old.text, "פתיחה");

    let into = personal.join("chosen");
    let written = crate::commands::buffer::buffer_write_to(
        shared.clone(),
        "other".to_string(),
        "גוף".to_string(),
        into.display().to_string(),
    )
    .expect("writing a copy into a chosen folder");
    assert_eq!(
        std::fs::read_to_string(&written).expect("the copy is readable"),
        "גוף"
    );
    assert!(std::path::Path::new(&written).exists());

    let markup = crate::commands::buffer::source_markup(
        shared.clone(),
        "girsa:bavli/berakhot/2a:1#1".to_string(),
        None,
        0,
        Some(3),
    )
    .expect("the selection becomes Ksav markup");
    assert!(!markup.trim().is_empty(), "empty markup for a selection");
    assert!(
        markup.contains("#ציטוט[") && markup.contains("girsa:bavli/berakhot/2a:1"),
        "the selection is not a Ksav quote with its reference: {markup}"
    );
}

#[test]
fn a_copy_out_will_not_leave_the_folder_the_reader_chose_for_a_name_with_a_drive_in_it() {
    use tauri::Manager;

    let (app, personal) = fixture_app("buffers-write-outside", false);
    let shared = app.state::<Shared>().clone();
    let into = personal.join("תיקיית יעד עם רווחים");
    let escaped_name = format!("C:girsa-buffer-escape-{}", std::process::id());
    // `C:name.ksav` is a drive-relative path on Windows, so `join` drops the
    // folder it was joined to and the copy lands in whatever directory the
    // process happens to be standing in. That is outside the one the reader
    // picked, which is the whole promise of `into`.
    let escaped = std::env::current_dir()
        .expect("the test process has a working directory")
        .join(format!("{escaped_name}.ksav"));
    let _ = std::fs::remove_file(&escaped);
    let said = crate::commands::buffer::buffer_write_to(
        shared.clone(),
        escaped_name,
        "לא אמור להיכתב".to_string(),
        into.display().to_string(),
    )
    .refused("a name with a drive prefix is not a document name");
    let left_outside = escaped.exists();
    let _ = std::fs::remove_file(&escaped);
    assert!(
        !left_outside,
        "the copy was written outside the chosen folder: {}",
        escaped.display()
    );
    assert_eq!(
        refusal(&said),
        Some(girsa_app::trouble::Code::NoSuch),
        "{said}"
    );

    // A Hebrew name in a Hebrew folder with spaces is an ordinary copy and
    // must still work.
    let written = crate::commands::buffer::buffer_write_to(
        shared,
        "שיעור ראשון".to_string(),
        "תוכן".to_string(),
        into.display().to_string(),
    )
    .expect("a Hebrew name in a Hebrew folder with spaces is still a copy");
    assert_eq!(
        std::fs::read_to_string(&written).expect("the copy is readable"),
        "תוכן"
    );
    assert!(
        std::path::Path::new(&written).starts_with(&into),
        "the copy did not land in the chosen folder: {written}"
    );
}

#[test]
fn desks_keep_be_refused_and_forget_the_arrangement_they_were_given() {
    use tauri::Manager;

    let (app, _) = fixture_app("desks", false);
    let shared = app.state::<Shared>().clone();

    let rows = crate::commands::desks::desk_keep(shared.clone(), "sugya".to_string(), false)
        .expect("a named desk is kept");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].name, "sugya");
    assert!(rows[0].here);

    // Keeping over a desk of the same name is a destructive overwrite and is
    // refused unless the window says it asked.
    let said = crate::commands::desks::desk_keep(shared.clone(), "sugya".to_string(), false)
        .refused("keeping over a desk without `over` is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::AlreadyThere));
    let rows = crate::commands::desks::desk_keep(shared.clone(), "sugya".to_string(), true)
        .expect("with `over` it overwrites");
    assert_eq!(rows.len(), 1);

    // Opening the desk the reader is already sitting at is not a revert: the
    // desk is written back and then replaced by the clone taken before it, so
    // the arrangement on screen went back to what the desk held last time it
    // was kept — losing every pane opened since.
    crate::commands::panes::open_tab(shared.clone(), "bavli/berakhot".to_string(), None)
        .expect("a tab opens on the fixture shelf");
    crate::commands::desks::desk_keep(shared.clone(), "sugya".to_string(), true)
        .expect("the desk is kept with one tab");
    crate::commands::panes::open_tab(shared.clone(), "bavli/bava-metzia".to_string(), None)
        .expect("a second tab opens");
    crate::commands::desks::desk_open(shared.clone(), "sugya".to_string(), false)
        .expect("opening the desk already sat at answers the list");
    let tabs = {
        let state = shared.lock().expect("unpoisoned");
        state.session.workspace.tabs.len()
    };
    assert_eq!(
        tabs, 2,
        "opening the current desk reverted the arrangement on screen"
    );

    let rows = crate::commands::desks::desk_forget(shared, "sugya".to_string())
        .expect("forgetting a desk answers the remaining list");
    assert!(rows.is_empty(), "the forgotten desk is still listed");
}

#[test]
fn saved_questions_and_folders_round_trip_and_forget_their_members() {
    use tauri::Manager;

    let (app, personal) = fixture_app("questions", false);
    let shared = app.state::<Shared>().clone();

    let kept = crate::commands::questions::query_keep(
        shared.clone(),
        "krias-shema".to_string(),
        "קריאת שמע".to_string(),
    )
    .expect("a saved query is kept");
    assert_eq!(kept.name, "krias-shema");
    assert_eq!(kept.typed, "קריאת שמע");
    assert_eq!(
        crate::commands::questions::query_recall(shared.clone(), "krias-shema".to_string())
            .expect("recalling the saved query hands the line back"),
        "קריאת שמע"
    );

    let members = crate::commands::questions::folder_edit(
        shared.clone(),
        "chaburah".to_string(),
        Some("חבורה".to_string()),
        "put".to_string(),
        "work:bavli/berakhot".to_string(),
    )
    .expect("putting a sefer in a new folder makes the folder");
    assert_eq!(members, 1);
    assert_eq!(
        crate::commands::questions::folder_edit(
            shared.clone(),
            "chaburah".to_string(),
            None,
            "take-out".to_string(),
            "work:bavli/berakhot".to_string(),
        )
        .expect("taking the member out"),
        0
    );
    assert!(
        crate::commands::questions::folder_forget(shared.clone(), "chaburah".to_string())
            .expect("forgetting an existing folder answers true")
    );
    assert!(
        !crate::commands::questions::folder_forget(shared.clone(), "chaburah".to_string())
            .expect("forgetting a missing folder answers false")
    );
    assert!(
        crate::commands::questions::query_forget(shared.clone(), "krias-shema".to_string())
            .expect("forgetting the saved query answers true")
    );

    let into = personal.join("layer-out");
    let exported =
        crate::commands::questions::export_layer(shared, Some(into.display().to_string()))
            .expect("the layer exports into the chosen folder");
    assert!(exported.contains(&into.display().to_string()), "{exported}");
    assert!(into.exists(), "the export folder was not made");
}

#[test]
fn a_result_set_saves_as_one_folder_titled_by_its_name() {
    use tauri::Manager;

    let (app, _personal) = fixture_app("hold-works", false);
    let shared = app.state::<Shared>().clone();

    // F5, G5: *save these results as a folder* — one call for the whole set,
    // the repeated sefer put in once, and the folder titled by the name it was
    // saved under rather than by the first sefer's name.
    let held = crate::commands::questions::folder_hold(
        shared.clone(),
        "ספק ספיקא".to_string(),
        Some("ספק ספיקא".to_string()),
        vec![
            "bavli/berakhot".to_string(),
            "bavli/bava-metzia".to_string(),
            "bavli/berakhot".to_string(),
        ],
    )
    .expect("the result set saves as a folder");
    assert_eq!(held, 2, "each sefer is in it once");

    let folders = crate::commands::questions::folders(shared.clone()).expect("the folders read");
    let folder = folders
        .iter()
        .find(|folder| folder.name == "ספק ספיקא")
        .expect("the folder is there");
    assert_eq!(
        folder.title, "ספק ספיקא",
        "the title is the name it was saved under, not a sefer's name"
    );
    assert_eq!(
        folder
            .members
            .iter()
            .filter_map(|member| member.work.as_deref())
            .collect::<Vec<_>>(),
        ["bavli/berakhot", "bavli/bava-metzia"],
        "the order given is the order kept"
    );

    // No title given: the folder is named by its name, and saving again into
    // it adds nothing it already holds.
    let held = crate::commands::questions::folder_hold(
        shared,
        "שבת".to_string(),
        None,
        vec!["bavli/berakhot".to_string()],
    )
    .expect("a second folder saves");
    assert_eq!(held, 1);
}

#[test]
fn a_folder_member_that_is_a_whole_sefer_follows_the_window_language() {
    use tauri::Manager;

    let (app, _personal) = fixture_app("folder-language", false);
    let shared = app.state::<Shared>().clone();
    crate::commands::settings::set_language(shared.clone(), girsa_app::session::Language::English)
        .expect("english is a language");

    crate::commands::questions::folder_hold(
        shared.clone(),
        "masekhtot".to_string(),
        None,
        vec!["bavli/berakhot".to_string()],
    )
    .expect("the folder saves");

    let folders = crate::commands::questions::folders(shared).expect("the folders read");
    let folder = folders
        .iter()
        .find(|folder| folder.name == "masekhtot")
        .expect("the folder is there");
    let member = folder
        .members
        .iter()
        .find(|member| member.work.as_deref() == Some("bavli/berakhot"))
        .expect("the sefer is a member");
    assert_eq!(
        member.said, "Berakhot",
        "a whole-sefer member was named in Hebrew inside an English window"
    );
}

#[test]
fn notes_and_marks_are_written_read_edited_and_forgotten() {
    use tauri::Manager;

    let (app, _) = fixture_app("notes", false);
    let shared = app.state::<Shared>().clone();
    let at = "girsa:bavli/berakhot/2a:1#1".to_string();

    let note = crate::commands::yours::note_write(
        shared.clone(),
        at.clone(),
        Some("קריאת שמע".to_string()),
        "מה שכתבתי".to_string(),
    )
    .expect("a note is written on a line");
    assert!(!note.name.is_empty(), "the note has no id");
    let paras = crate::commands::yours::note_read(shared.clone(), note.name.clone())
        .expect("the note reads back");
    assert_eq!(paras.len(), 1);
    assert_eq!(paras[0].text, "מה שכתבתי");

    let edited = crate::commands::yours::note_edit(
        shared.clone(),
        note.name.clone(),
        "append".to_string(),
        None,
        Some("ועוד".to_string()),
    )
    .expect("appending a paragraph");
    assert_eq!(edited.len(), 2);
    assert!(
        crate::commands::yours::note_forget(shared.clone(), note.name.clone())
            .expect("forgetting the note answers true")
    );

    let mark = crate::commands::yours::mark_here(
        shared.clone(),
        at.clone(),
        Some(0),
        Some(4),
        Some("פתיחה".to_string()),
        Some("yellow".to_string()),
    )
    .expect("highlighting the first word");
    assert_eq!(mark.at, at);
    assert_eq!(mark.label.as_deref(), Some("פתיחה"));
    let marks = crate::commands::yours::marks_in(shared.clone(), "bavli/berakhot".to_string())
        .expect("marks in the sefer come back placed");
    assert_eq!(marks.len(), 1);
    assert_eq!(marks[0].id, mark.id);
    assert!(
        crate::commands::yours::mark_forget(shared.clone(), mark.id.clone())
            .expect("taking the mark back answers true")
    );
    assert!(!crate::commands::yours::mark_forget(shared, mark.id)
        .expect("forgetting a missing mark answers false"));
}

#[test]
fn a_clip_writes_a_note_and_a_highlight_where_the_reader_stood() {
    use tauri::Manager;

    let (app, _) = fixture_app("clip", false);
    let shared = app.state::<Shared>().clone();
    let at = "girsa:bavli/berakhot/2a:1#1".to_string();

    let clipped = crate::commands::yours::clip_here(shared.clone(), at.clone(), Some(0), Some(9))
        .expect("clipping the first characters of the line");
    assert_eq!(clipped.on, vec![at.clone()]);
    assert!(
        !clipped.title.is_empty(),
        "the clip is named from its words"
    );
    assert_eq!(clipped.paragraphs, 1);
    let paras = crate::commands::yours::note_read(shared.clone(), clipped.name.clone())
        .expect("the clipped note reads back");
    assert_eq!(paras.len(), 1);
    assert_eq!(paras[0].text, clipped.opening);

    let notes = crate::commands::yours::notes(shared.clone()).expect("the notes list");
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].name, clipped.name);

    let marks = crate::commands::yours::marks_in(shared.clone(), "bavli/berakhot".to_string())
        .expect("marks in the sefer come back placed");
    assert_eq!(marks.len(), 1, "the clipped words stay lit");
    assert_eq!(marks[0].kind, "highlight");
    assert_eq!(marks[0].span, Some((0, 9)));
    assert!(!marks[0].was.is_empty());

    // With nothing highlighted the whole line is clipped, and no second mark
    // is made for it.
    let line = crate::commands::yours::clip_here(shared.clone(), at, None, None)
        .expect("clipping the line");
    assert_eq!(line.paragraphs, 1);
    assert_ne!(line.opening, clipped.opening);
    assert_eq!(
        crate::commands::yours::notes(shared.clone())
            .expect("the notes list")
            .len(),
        2
    );
    assert_eq!(
        crate::commands::yours::marks_in(shared, "bavli/berakhot".to_string())
            .expect("marks in the sefer")
            .len(),
        1
    );
}

#[test]
fn the_arrangement_commands_change_the_tree_and_reset_puts_it_back() {
    use tauri::Manager;

    let (app, _) = fixture_app("arrangement", false);
    let shared = app.state::<Shared>().clone();

    let made = crate::commands::shelf::shelf_make(
        shared.clone(),
        girsa_app::arrangement::TOP.to_string(),
        "חבורה".to_string(),
    )
    .expect("a made shelf gets a key");
    assert!(!made.is_empty());
    crate::commands::shelf::shelf_put_work(
        shared.clone(),
        "bavli/berakhot".to_string(),
        made.clone(),
    )
    .expect("a sefer is put on the made shelf");
    // Moving a shelf into its own child is the one arrangement edit with a
    // refusal, and it comes back as a sentence the window can show. It is
    // checked before the shelf is moved, while `תלמוד/בבלי` still hangs under
    // `תלמוד` in the shipped tree.
    let said = crate::commands::shelf::shelf_put_shelf(
        shared.clone(),
        "תלמוד".to_string(),
        "תלמוד/בבלי".to_string(),
    )
    .refused("a shelf cannot be put inside its own child");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::Cycle));
    crate::commands::shelf::shelf_put_shelf(shared.clone(), "תלמוד/בבלי".to_string(), made.clone())
        .expect("a shipped shelf is moved under the made one");
    crate::commands::shelf::shelf_rename(shared.clone(), made.clone(), "חבורה חדשה".to_string())
        .expect("a shelf is renamed");
    crate::commands::shelf::shelf_pin(shared.clone(), made.clone(), "bavli/berakhot".to_string())
        .expect("a sefer is pinned to the front");

    // The map's filter is Rust's too, and a typed word finds a shelf by its
    // title without the window needing a second Hebrew folder.
    let map = crate::commands::shelf::shelf_tree(shared.clone(), Some("חבורה".to_string()))
        .expect("the map filter answers");
    assert!(
        map.iter().any(|branch| branch.title.contains("חבורה")),
        "the typed map kept nothing"
    );
    let empty = crate::commands::shelf::shelf_tree(shared.clone(), Some("זזזז".to_string()))
        .expect("the map filter answers on no match");
    assert!(empty.is_empty(), "a filter matching nothing kept shelves");

    // The commentator register's filter is Rust's as well; a query that is not
    // a name keeps nobody, and the empty query keeps the whole register.
    let all =
        crate::commands::people::commentators(shared.clone(), None).expect("the register reads");
    let none = crate::commands::people::commentators(shared.clone(), Some("זזזז".to_string()))
        .expect("the filtered register reads");
    assert!(none.people.is_empty());
    assert_eq!(none.anonymous, all.anonymous);

    crate::commands::shelf::shelf_reset(shared).expect("resetting the arrangement is not refused");
}

#[test]
fn a_parenthesised_sheet_comes_back_with_its_readable_entries_and_unread_refs() {
    use tauri::Manager;

    let (app, _) = fixture_app("sheet", false);
    let shared = app.state::<Shared>().clone();

    let sheet = crate::commands::nav::sheet_open(
        shared,
        vec![
            "girsa:bavli/berakhot/2a:1".to_string(),
            "girsa:bavli/berakhot/99b:1".to_string(),
        ],
    )
    .expect("the sheet answers with both halves");
    assert_eq!(sheet.entries.len(), 1, "the readable ref did not make it");
    assert!(
        sheet.entries[0].words.contains("מאימתי") || !sheet.entries[0].words.is_empty(),
        "the entry has no words"
    );
    assert_eq!(sheet.unread.len(), 1, "the unreadable ref was swallowed");
    assert_eq!(sheet.unread[0].reference, "girsa:bavli/berakhot/99b:1");
}

#[test]
fn a_reference_opened_by_hand_lands_on_a_segment_and_is_ksav_presence_answers() {
    use tauri::Manager;

    let (app, _) = fixture_app("cite", false);
    let shared = app.state::<Shared>().clone();

    let landing =
        crate::commands::cite::cite_open(shared.clone(), "girsa:bavli/berakhot/2a:1".to_string())
            .expect("a valid reference opens");
    assert_eq!(landing.slug, "bavli/berakhot");
    assert!(landing.id.starts_with("girsa:bavli/berakhot/2a:1"));
    assert_eq!(landing.reference, "girsa:bavli/berakhot/2a:1");

    let said = crate::commands::cite::cite_open(shared, "not a reference".to_string())
        .refused("words that are not a reference are refused");
    assert!(!said.is_empty());

    // Local presence: no endpoint file in a test process, so not live. The
    // command must not panic or need a paired Ksav to answer.
    let presence = crate::commands::cite::ksav_presence();
    assert!(matches!(
        presence,
        girsa_post::Presence::NotRunning
            | girsa_post::Presence::Stale { .. }
            | girsa_post::Presence::Live { .. }
    ));
}

/// The three optional parameters of a `girsa://open` link, resolved against
/// the corpus.
///
/// `index` picks the segment the address names, `m` marks words in it (and
/// picks the segment when no index does), and an index past the end is refused
/// rather than rounded. `mode` is carried, not interpreted, here.
#[test]
fn a_deep_link_index_and_mark_land_where_the_corpus_says_they_do() {
    use tauri::Manager;

    let (app, _) = fixture_app("deep-link-params", false);
    let shared = app.state::<Shared>().clone();
    let reference: girsa_ref::Ref = "girsa:bavli/berakhot/2a".parse().expect("a daf ref");
    let mut state = shared.lock().expect("the state");

    // No parameters: the first segment the address names, unmarked.
    let first = crate::post::land(&mut state, &reference, crate::post::Opening::default())
        .expect("daf 2a is on the fixture shelf");
    assert!(
        first.id.starts_with("girsa:bavli/berakhot/2a:1"),
        "{}",
        first.id
    );
    assert!(first.mark.is_none());
    assert!(first.mode.is_none());

    // `index=1`: the second segment the address names.
    let second = crate::post::land(
        &mut state,
        &reference,
        crate::post::Opening {
            index: Some(1),
            mark: None,
            mode: None,
        },
    )
    .expect("daf 2a has a second segment");
    assert!(
        second.id.starts_with("girsa:bavli/berakhot/2a:2"),
        "{}",
        second.id
    );

    // `index=99` is refused, not rounded to the last segment.
    let said = crate::post::land(
        &mut state,
        &reference,
        crate::post::Opening {
            index: Some(99),
            mark: None,
            mode: None,
        },
    )
    .refused("an index past the end of the address is not a place");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));
    assert!(said.contains("index 99"), "{said}");

    // `m=` without an index lands on the line that says the words and marks
    // them in the pane's drawn offsets.
    let marked = crate::post::land(
        &mut state,
        &reference,
        crate::post::Opening {
            index: None,
            mark: Some("עד חצות"),
            mode: None,
        },
    )
    .expect("the phrase is in the fixture daf");
    assert!(
        marked.id.starts_with("girsa:bavli/berakhot/2a:4"),
        "the mark picks the line it is on: {}",
        marked.id
    );
    let mark = marked.mark.expect("the phrase is marked");
    assert!(mark.from < mark.to, "an empty span is not a mark");

    // With an index, the mark is looked for only there: the phrase is on line
    // four, so line one lands unmarked rather than on another line.
    let wrong_line = crate::post::land(
        &mut state,
        &reference,
        crate::post::Opening {
            index: Some(0),
            mark: Some("עד חצות"),
            mode: None,
        },
    )
    .expect("line one is still a place");
    assert!(wrong_line.id.starts_with("girsa:bavli/berakhot/2a:1"));
    assert!(wrong_line.mark.is_none());

    // `mode` is passed through to the window as the door it asked for.
    let beside = crate::post::land(
        &mut state,
        &reference,
        crate::post::Opening {
            index: None,
            mark: None,
            mode: Some(girsa_post::Mode::Beside),
        },
    )
    .expect("2a is still a place");
    assert_eq!(beside.mode, Some(girsa_post::Mode::Beside));
    let json = serde_json::to_string(&beside).expect("a landing serializes");
    assert!(json.contains(r#""mode":"beside""#), "{json}");
}

#[test]
fn a_link_drawn_by_hand_lands_and_a_bad_reanchor_end_is_refused() {
    use tauri::Manager;

    let (app, _) = fixture_app("links", false);
    let shared = app.state::<Shared>().clone();
    let from = "girsa:bavli/berakhot/2a:1#1";
    let to = "girsa:bavli/berakhot/2a:2#2";

    crate::commands::links::link_draw(
        shared.clone(),
        from.to_string(),
        to.to_string(),
        "comments-on".to_string(),
    )
    .expect("drawing a link by hand writes it into the reader's layer");

    let said = crate::commands::links::link_draw(
        shared.clone(),
        from.to_string(),
        to.to_string(),
        "not-a-kind".to_string(),
    )
    .refused("an unknown link type is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));

    let edge = format!("{from} → {to}");
    let said = crate::commands::links::link_reanchor(
        shared.clone(),
        edge.clone(),
        "nowhere".to_string(),
        "girsa:bavli/berakhot/2a:3#3".to_string(),
    )
    .refused("an unknown end is refused rather than guessed");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));

    // `end` is named for the same reason: the command must inspect it before
    // touching the layer.
    crate::commands::links::link_reanchor(
        shared,
        "not an edge".to_string(),
        "to".to_string(),
        "girsa:bavli/berakhot/2a:3#3".to_string(),
    )
    .refused("an edge that is not an edge is refused");
}

#[test]
fn a_pin_keeps_the_words_the_pane_drew_and_not_the_marked_text() {
    use tauri::Manager;

    // The pane draws the shemos written and only the pointing the reader asked
    // for. `link_pin` took its words from the stored text instead, so a pin on
    // a menukad line stored nikud the reader could not see, and the panel's
    // offsets — which count the drawn characters — could not find it.
    let personal = fresh_personal("link-pin-drawn");
    let mut state = fixture_state(&personal, false);
    state.session.pointing = girsa_app::session::Pointing::Plain;
    let app = app(state);
    let shared = app.state::<Shared>().clone();

    // Berakhot 2a:1 is menukad: `מֵאֵימָתַי קוֹרִין …`, drawn without mark as
    // `מאמתי קורין …`.
    let at = "girsa:bavli/berakhot/2a:1#1";
    let other = "girsa:bavli/berakhot/2a:1#2";
    crate::commands::links::link_draw(
        shared.clone(),
        at.to_string(),
        other.to_string(),
        "comments-on".to_string(),
    )
    .expect("draws a link to pin");
    crate::commands::links::link_pin(
        shared.clone(),
        format!("{at} → {other}"),
        at.to_string(),
        0,
        4,
    )
    .expect("pins on the first four drawn characters");

    let listed = crate::commands::links::links(shared, at.to_string(), None, None, None)
        .expect("the links come back");
    let row = listed
        .links
        .iter()
        .find(|row| row.mine)
        .expect("the drawn link is in the list");
    assert_eq!(row.span, Some((0, 4)), "the pin lands on the words drawn");
    assert_eq!(row.span_from, Some("pinned"));
    assert!(
        !row.lost,
        "the words the reader highlighted are in the line"
    );
}

#[test]
fn a_chain_walk_and_its_forks_read_the_fixture_links_in_both_directions() {
    use tauri::Manager;

    let (app, _) = fixture_app("chain", false);
    let shared = app.state::<Shared>().clone();
    let at = "girsa:bavli/berakhot/2a:1#1".to_string();

    let walk = crate::commands::chain::chain_walk(
        shared.clone(),
        at.clone(),
        "forward".to_string(),
        Some(2),
    )
    .expect("a forward chain walk works");
    let _ = serde_json::to_value(&walk).expect("a chain serializes");
    let back =
        crate::commands::chain::chain_walk(shared.clone(), at.clone(), "back".to_string(), None)
            .expect("a backward chain walk works");
    let _ = serde_json::to_value(&back).expect("a chain serializes");

    let said = crate::commands::chain::chain_walk(
        shared.clone(),
        at.clone(),
        "sideways".to_string(),
        None,
    )
    .refused("an unknown direction is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));

    let forked =
        crate::commands::chain::chain_forks(shared, at).expect("the forks at a line come back");
    let _ = serde_json::to_value(&forked).expect("the forks serialize");
}

#[test]
fn mefarshim_commands_tick_the_list_answer_a_line_and_say_which_are_usual() {
    use tauri::Manager;

    let (app, _) = fixture_app("mefarshim", false);
    let shared = app.state::<Shared>().clone();
    let slug = "bavli/berakhot".to_string();

    let before = crate::commands::mefarshim::mefarshim(shared.clone(), slug.clone())
        .expect("the mefarshim list comes back");
    assert!(
        before.link_counts.is_empty(),
        "margin link counts are off until the reader asks"
    );
    let _ = serde_json::to_value(&before).expect("mefarshim serialize");

    crate::commands::settings::set_look(
        shared.clone(),
        girsa_app::session::Look {
            show_link_counts: true,
            ..girsa_app::session::Look::default()
        },
    )
    .expect("the look setting takes");
    let counted = crate::commands::mefarshim::mefarshim(shared.clone(), slug.clone())
        .expect("the mefarshim list comes back with link counts");
    let _ = serde_json::to_value(&counted).expect("mefarshim serialize");
    crate::commands::settings::set_look(shared.clone(), girsa_app::session::Look::default())
        .expect("the look setting resets");

    let ticked = crate::commands::mefarshim::choose_mefaresh(
        shared.clone(),
        slug.clone(),
        "bavli/rashi-on-berakhot".to_string(),
        true,
    )
    .expect("ticking Rashi answers the whole list");
    let _ = serde_json::to_value(&ticked).expect("mefarshim serialize");

    let usual = crate::commands::mefarshim::choose_the_usual(shared.clone(), slug.clone())
        .expect("choosing the usual mefarshim answers the whole list");
    let _ = serde_json::to_value(&usual).expect("mefarshim serialize");

    let paired = crate::commands::mefarshim::pair_alongside(
        shared.clone(),
        "shulchan-arukh/orach-chayim".to_string(),
        "bavli/berakhot".to_string(),
        true,
    )
    .expect("a reader-made pair alongside is kept");
    let _ = serde_json::to_value(&paired).expect("mefarshim serialize");

    let comments = crate::commands::mefarshim::mefarshim_at(
        shared.clone(),
        slug.clone(),
        "girsa:bavli/berakhot/2a:1#1".to_string(),
    )
    .expect("the ticked mefarshim on a line come back");
    let _ = serde_json::to_value(&comments).expect("comments serialize");

    let opened = crate::commands::mefarshim::open_sefer(shared.clone(), slug.clone())
        .expect("a sefer opens for a pane");
    let opened = serde_json::to_value(&opened).expect("text serializes");
    assert!(opened.get("lines").is_some(), "an opened sefer has lines");

    let contents = crate::commands::mefarshim::sefer_contents(shared.clone(), slug.clone(), None)
        .expect("the table of contents is built from addresses");
    assert!(
        !contents.entries.is_empty(),
        "a non-empty sefer has contents"
    );
    let some = contents
        .entries
        .first()
        .map(|entry| {
            entry
                .address
                .split(' ')
                .next()
                .unwrap_or_default()
                .to_string()
        })
        .unwrap_or_default();
    let filtered =
        crate::commands::mefarshim::sefer_contents(shared.clone(), slug.clone(), Some(some))
            .expect("a typed filter narrows the contents");
    assert!(
        !filtered.entries.is_empty() && filtered.entries.len() <= contents.entries.len(),
        "the typed filter kept nothing or more than there was"
    );
    let indices = crate::commands::mefarshim::sefer_indices_of(
        shared,
        slug,
        vec![
            "girsa:bavli/berakhot/2a:1#1".to_string(),
            "not-a-segment".to_string(),
        ],
    )
    .expect("indices come back in the order asked");
    assert!(
        indices[0].is_some(),
        "the first valid segment was not found"
    );
    assert_eq!(indices[1], None, "a malformed id became an index");
}

#[test]
fn reading_commands_answer_words_a_sheet_and_a_chip_on_the_find_bar() {
    use tauri::Manager;

    let (app, _) = fixture_app("reading", true);
    let shared = app.state::<Shared>().clone();

    let word = crate::commands::reading::sefer_word(
        shared.clone(),
        "girsa:bavli/berakhot/2a:1#1".to_string(),
        0,
        6,
    )
    .expect("the highlighted characters are read out as words");
    assert!(!word.trim().is_empty(), "an empty word came back");

    let said = crate::commands::reading::sefer_said(
        shared.clone(),
        "bavli/berakhot".to_string(),
        "מאימתי".to_string(),
    )
    .expect("a concordance of one word answers");
    let json = serde_json::to_value(&said).expect("said serializes");
    assert!(
        json.get("total")
            .and_then(serde_json::Value::as_u64)
            .is_some(),
        "the answer has no total: {json}"
    );

    let sheet = crate::commands::reading::sefer_sheet(
        shared.clone(),
        "girsa:bavli/berakhot/2a:1#1".to_string(),
    )
    .expect("a printable run of the sefer comes back");
    let sheet = serde_json::to_value(&sheet).expect("a sheet serializes");
    assert!(sheet.get("lines").is_some(), "the sheet has no lines");

    crate::commands::reading::find_here_chip(shared, "match".to_string(), "Contains".to_string())
        .expect("a chip on the find bar can be chosen");
}

#[test]
fn the_search_chips_scope_and_rungs_edit_the_chips_the_engine_reads() {
    use tauri::Manager;

    let (app, _) = fixture_app("search", true);
    let shared = app.state::<Shared>().clone();

    crate::commands::search::find_chip(shared.clone(), "mode".to_string(), "Smart".to_string())
        .expect("a valid chip choice is kept");
    let failed = crate::commands::search::find_chip(
        shared.clone(),
        "mode".to_string(),
        "NotAMode".to_string(),
    )
    .refused("an invented chip choice is refused");
    assert!(!failed.is_empty());

    crate::commands::search::find_narrow(
        shared.clone(),
        girsa_search::facets::Dimension::Sefer,
        girsa_search::facets::Row {
            key: "bavli/berakhot".to_string(),
            label: "ברכות".to_string(),
            count: 0,
            depth: 0,
        },
        false,
    )
    .expect("clicking a facet row narrows the scope");
    let narrowed =
        crate::commands::search::find_scope(shared.clone()).expect("the edited scope comes back");
    let json = serde_json::to_value(&narrowed).expect("scope serializes");
    assert_eq!(
        json.get("seforim").and_then(serde_json::Value::as_u64),
        Some(1),
        "narrowing to one sefer did not count one: {json}"
    );

    crate::commands::search::find_whole_shelf(shared.clone())
        .expect("resetting to the whole shelf");
    let everything =
        crate::commands::search::find_scope(shared.clone()).expect("the scope comes back");
    let json = serde_json::to_value(&everything).expect("scope serializes");
    assert_eq!(
        json.get("everything").and_then(serde_json::Value::as_bool),
        Some(true),
        "{json}"
    );

    crate::commands::search::find_scope_set(
        shared.clone(),
        girsa_search::facets::Dimension::Sefer,
        "bavli/berakhot".to_string(),
        "ברכות".to_string(),
        true,
    )
    .expect("ticking a row in the scope tree sets it");
    let ticked =
        crate::commands::search::find_scope(shared.clone()).expect("the scope after ticking");
    let json = serde_json::to_value(&ticked).expect("scope serializes");
    assert_eq!(
        json.get("seforim").and_then(serde_json::Value::as_u64),
        Some(1),
        "the ticked row did not narrow the scope: {json}"
    );
    crate::commands::search::find_scope_drop(shared.clone(), 0)
        .expect("dropping the first scope step");
    let dropped =
        crate::commands::search::find_scope(shared.clone()).expect("the scope after dropping");
    let json = serde_json::to_value(&dropped).expect("scope serializes");
    assert_eq!(
        json.get("everything").and_then(serde_json::Value::as_bool),
        Some(true),
        "dropping the only step did not restore the shelf: {json}"
    );

    crate::commands::questions::folder_edit(
        shared.clone(),
        "study".to_string(),
        Some("לימוד".to_string()),
        "put".to_string(),
        "work:bavli/berakhot".to_string(),
    )
    .expect("a folder holding one sefer");
    let in_folder =
        crate::commands::search::find_scope_folder(shared.clone(), "study".to_string(), true)
            .expect("the folder narrows the scope");
    let json = serde_json::to_value(&in_folder).expect("scope serializes");
    assert_eq!(
        json.get("seforim").and_then(serde_json::Value::as_u64),
        Some(1),
        "the folder did not narrow to its one sefer: {json}"
    );
    assert!(
        json.get("said")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|said| said.contains("לימוד")),
        "the folder title is not in the scope sentence: {json}"
    );
    crate::commands::search::find_scope_folder(shared, "study".to_string(), false)
        .expect("unticking the folder drops its step");
}

#[test]
fn a_search_answer_carries_the_whole_result_sets_seforim_and_counts() {
    use tauri::Manager;

    let (app, _) = fixture_app("arranged-totals", true);
    let shared = app.state::<Shared>().clone();

    let page = crate::commands::search::find(shared, "מאימתי קורין".to_string(), 1, None)
        .expect("the fixture index answers");
    let json = serde_json::to_value(&page).expect("the page serializes");
    let sefer = json["facets"]["sefer"].as_array().expect("facets");
    assert!(sefer.len() > 1, "the words are in more than one sefer");

    // F5: *save these results as a folder* saves the seforim the search found —
    // the facets' whole-set per-sefer rows — and not only the seforim with a row
    // on this page.
    let works: Vec<&str> = json["arranged"]["works"]
        .as_array()
        .expect("works")
        .iter()
        .filter_map(|work| work["work"].as_str())
        .collect();
    let found: Vec<&str> = sefer.iter().filter_map(|row| row["key"].as_str()).collect();
    assert_eq!(works, found);

    // F1: a group's count is how many hits its sefer has in the whole result
    // set, not how many of its rows landed on this page.
    let groups = json["arranged"]["groups"].as_array().expect("groups");
    assert!(!groups.is_empty());
    for group in groups {
        let slug = group["work"].as_str().expect("a group names its sefer");
        let whole = sefer
            .iter()
            .find(|row| row["key"].as_str() == Some(slug))
            .and_then(|row| row["count"].as_u64())
            .expect("the facets counted every sefer a hit came from");
        assert_eq!(
            group["count"].as_u64(),
            Some(whole),
            "the group count for {slug} is the whole result set's count"
        );
    }
}

#[test]
fn a_search_names_its_seforim_in_the_window_language() {
    use tauri::Manager;

    let (app, _) = fixture_app("facets-language", true);
    let shared = app.state::<Shared>().clone();
    crate::commands::settings::set_language(shared.clone(), girsa_app::session::Language::English)
        .expect("english is a language");

    // `girsa-search`'s catalogue holds each work's Hebrew name — it has no
    // session to ask — so the sefer facet and the totals beside it named every
    // sefer in Hebrew inside an English window.
    let page = crate::commands::search::find(shared, "מאימתי קורין".to_string(), 1, None)
        .expect("the fixture index answers");
    let json = serde_json::to_value(&page).expect("the page serializes");
    let sefer = json["facets"]["sefer"].as_array().expect("facets");
    let row = sefer
        .iter()
        .find(|row| row["key"] == "bavli/berakhot")
        .expect("ברכות answered the words");
    assert_eq!(
        row["label"],
        serde_json::json!("Berakhot"),
        "the facet named the sefer in Hebrew inside an English window: {row}"
    );
    // The same rows are what *save these results as a folder* saves, so the
    // totals carry the same name — one rule, not two.
    let works = json["arranged"]["works"].as_array().expect("works");
    let total = works
        .iter()
        .find(|work| work["work"] == "bavli/berakhot")
        .expect("the totals name every sefer the set holds");
    assert_eq!(total["title"], serde_json::json!("Berakhot"), "{total}");
}

#[test]
fn a_search_can_be_regular_semantic_or_hybrid_and_never_one_list() {
    use tauri::Manager;

    let (app, _) = fixture_app("search-pick", true);
    let shared = app.state::<Shared>().clone();

    // Regular is the default: what a window that does not send `pick` gets.
    let regular =
        crate::commands::search::find(shared.clone(), "מאימתי קורין".to_string(), 1, None)
            .expect("the fixture index answers");
    let regular = serde_json::to_value(&regular).expect("the page serializes");
    assert_eq!(regular["picked"], serde_json::json!("regular"));
    assert!(regular["semantic"].is_null(), "{regular}");
    assert!(regular["fell_back"].is_null(), "{regular}");

    // Semantic: the lane's group and no lexical hit at all.
    let semantic = crate::commands::search::find(
        shared.clone(),
        "מאימתי קורין".to_string(),
        1,
        Some("semantic".to_string()),
    )
    .expect("a semantic search is an answer even when the lane is off");
    let semantic = serde_json::to_value(&semantic).expect("the page serializes");
    assert_eq!(semantic["picked"], serde_json::json!("semantic"));
    assert_eq!(
        semantic["hits"],
        serde_json::json!([]),
        "a semantic search returned lexical hits: {semantic}"
    );
    assert_eq!(semantic["total"], serde_json::json!(0));
    let group = &semantic["semantic"];
    assert!(
        group["refused"]
            .as_str()
            .unwrap_or_default()
            .contains("off"),
        "an off lane is a refusal with a reason: {semantic}"
    );
    assert!(group["coverage"].is_string(), "{semantic}");
    assert!(
        semantic["fell_back"].is_null(),
        "a semantic refusal is a refusal, not a fallback: {semantic}"
    );

    // Hybrid: two groups, both present, the regular one the same page.
    let hybrid = crate::commands::search::find(
        shared.clone(),
        "מאימתי קורין".to_string(),
        1,
        Some("hybrid".to_string()),
    )
    .expect("a hybrid search answers");
    let hybrid = serde_json::to_value(&hybrid).expect("the page serializes");
    assert_eq!(hybrid["picked"], serde_json::json!("hybrid"));
    assert_eq!(hybrid["total"], regular["total"], "{hybrid}");
    assert_eq!(hybrid["hits"], regular["hits"], "{hybrid}");
    assert!(
        hybrid["semantic"]["refused"]
            .as_str()
            .unwrap_or_default()
            .contains("off"),
        "{hybrid}"
    );
    assert!(
        hybrid["fell_back"]
            .as_str()
            .unwrap_or_default()
            .contains("off"),
        "a hybrid answer says why the semantic half did not run: {hybrid}"
    );

    // A word that is not one of the three is refused, never defaulted.
    let said = crate::commands::search::find(
        shared,
        "מאימתי קורין".to_string(),
        1,
        Some("hybred".to_string()),
    )
    .refused("an unknown pick is refused");
    assert!(
        said.contains("hybred") && said.contains("regular"),
        "{said}"
    );
}

#[test]
fn a_search_rung_and_its_refusal_answer_from_the_real_index() {
    use tauri::Manager;

    let (app, _) = fixture_app("rung", true);
    let shared = app.state::<Shared>().clone();

    let page = crate::commands::search::find_rung(
        shared.clone(),
        "יתגבר כארי".to_string(),
        1,
        "prefixes".to_string(),
    )
    .expect("a rung widens a search and reports itself");
    let json = serde_json::to_value(&page).expect("a found page serializes");
    assert!(
        json.get("header").is_some(),
        "a search has no header: {json}"
    );

    let said = crate::commands::search::find_rung(
        shared,
        "יתגבר כארי".to_string(),
        1,
        "not-a-rung".to_string(),
    )
    .refused("an unknown rung is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));
}

#[test]
fn mefarshim_kept_for_a_shelf_open_with_the_tab_and_can_be_forgotten() {
    use tauri::Manager;

    let (app, _) = fixture_app("kept-mefarshim", false);
    let shared = app.state::<Shared>().clone();

    let pane = crate::commands::panes::open_tab(shared.clone(), "bavli/berakhot".to_string(), None)
        .expect("opening a tab");
    crate::commands::panes::split(
        shared.clone(),
        pane,
        "vertical".to_string(),
        "bavli/rashi-on-berakhot".to_string(),
        true,
    )
    .expect("opening Rashi beside the daf");
    crate::commands::panes::keep_mefarshim(shared.clone(), "תלמוד/בבלי".to_string())
        .expect("keeping the open mefarshim for the shelf");

    assert!(
        crate::commands::panes::forget_mefarshim(shared.clone(), "תלמוד/בבלי".to_string(),)
            .expect("forgetting the kept mefarshim answers whether there were any"),
        "there were mefarshim kept a moment ago"
    );
    assert!(
        !crate::commands::panes::forget_mefarshim(shared.clone(), "תלמוד/בבלי".to_string(),)
            .expect("forgetting again is not an error"),
        "there was nothing left to forget"
    );

    crate::commands::panes::close_pane(shared, pane)
        .expect("closing a pane is not refused even after a split");
}

#[test]
fn a_packet_from_a_shelf_that_keeps_mefarshim_carries_them() {
    use tauri::Manager;

    let (app, _) = fixture_app("packet-companions", false);
    let shared = app.state::<Shared>().clone();

    let reference: girsa_ref::Ref = "girsa:bavli/berakhot/2a:1"
        .parse()
        .expect("a ref in the fixture sefer");
    let before = girsa_source::SourcePacket::new(&reference, "ברכות ב.", "…");
    {
        let state = shared.lock().expect("unpoisoned");
        let mut packet = before.clone();
        crate::state::carry_kept_companions(&state, &mut packet);
        assert!(
            packet.companions.is_empty(),
            "a shelf that keeps no mefarshim carries none"
        );
    }

    let pane = crate::commands::panes::open_tab(shared.clone(), "bavli/berakhot".to_string(), None)
        .expect("opening a tab");
    crate::commands::panes::split(
        shared.clone(),
        pane,
        "vertical".to_string(),
        "bavli/rashi-on-berakhot".to_string(),
        true,
    )
    .expect("opening Rashi beside the daf");
    crate::commands::panes::keep_mefarshim(shared.clone(), "תלמוד/בבלי".to_string())
        .expect("keeping the open mefarshim for the shelf");

    let state = shared.lock().expect("unpoisoned");
    let mut packet = before;
    crate::state::carry_kept_companions(&state, &mut packet);
    assert!(
        !packet.companions.is_empty(),
        "the kept mefarshim ride on a packet from that shelf"
    );
    assert!(
        packet.companions.iter().any(|class| class.contains("רש")),
        "Rashi was open and kept: {:?}",
        packet.companions
    );
    let json = packet.to_json().expect("the packet serializes");
    let back = girsa_source::SourcePacket::from_json(&json).expect("and reads back");
    assert_eq!(back.companions, packet.companions);
}

#[test]
fn commentary_classes_are_chosen_from_the_shelfs_list_and_kept_profiles_are_listed() {
    use tauri::Manager;

    let (app, _) = fixture_app("choose-mefarshim", false);
    let shared = app.state::<Shared>().clone();

    // Nothing is open: there is no list to choose from, and that is not an
    // error.
    assert!(
        crate::commands::panes::mefarshim_choices(shared.clone())
            .expect("asking with nothing open")
            .is_none(),
        "no sefer is open to choose beside"
    );

    crate::commands::panes::open_tab(shared.clone(), "bavli/berakhot".to_string(), None)
        .expect("opening a tab");
    let choices = crate::commands::panes::mefarshim_choices(shared.clone())
        .expect("the class list is answered")
        .expect("a sefer is open");
    assert_eq!(choices.base, "bavli/berakhot");
    assert!(
        !choices.classes.is_empty(),
        "the shelf offers at least one class on Berakhot"
    );
    assert!(
        crate::commands::panes::mefarshim_profiles(shared.clone())
            .expect("the kept shelves are listed")
            .is_empty(),
        "no shelf keeps anything yet"
    );

    let key = choices.shelves[0].key.clone();
    let chosen = choices.classes[0].class.clone();
    let kept =
        crate::commands::panes::choose_mefarshim(shared.clone(), key.clone(), vec![chosen.clone()])
            .expect("a class from the shelf's own list is kept");
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].key, chosen);

    let after = crate::commands::panes::mefarshim_choices(shared.clone())
        .expect("the class list is answered")
        .expect("a sefer is open");
    assert!(after.shelves[0].kept, "the shelf keeps the chosen class");
    let profiles = crate::commands::panes::mefarshim_profiles(shared.clone())
        .expect("the kept shelves are listed");
    assert_eq!(profiles.len(), 1);
    assert_eq!(profiles[0].key, key);
    assert_eq!(profiles[0].classes[0].class, chosen);

    // A shelf the sefer does not stand on is refused, and nothing is kept.
    let said = crate::commands::panes::choose_mefarshim(
        shared.clone(),
        "not/a-shelf".to_string(),
        vec![chosen],
    )
    .refused("a shelf the sefer does not stand on is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));

    // And the chooser's own list can forget the shelf again.
    assert!(
        crate::commands::panes::forget_mefarshim(shared, key).expect("forgetting is answered"),
        "the shelf had something kept a moment ago"
    );
}

#[test]
fn a_corpus_can_be_chosen_and_a_folder_that_is_not_one_is_refused() {
    use tauri::Manager;

    let personal = fresh_personal("choose-corpus");
    let state = State::from_opened(
        crate::commands::search::Opened {
            shelf: None,
            trouble: Some("no shelf yet".to_string()),
            timeline: None,
            bar: None,
            no_search: Some("no shelf to search".to_string()),
            lexicon: None,
            lane: None,
        },
        personal,
        girsa_app::Session::default(),
        PathBuf::from("/nonexistent/session.json"),
        girsa_app::gedolah::Profiles::default(),
        Some("no shelf yet".to_string()),
    );
    let app = app(state);
    let shared = app.state::<Shared>().clone();
    let fixture = girsa_fixture::indexed();

    let bogus = fresh_personal("not-a-corpus");
    let said = crate::choose_corpus(shared.clone(), bogus.display().to_string())
        .refused("a folder with no shelf marker is refused");
    assert_eq!(
        refusal(&said),
        Some(girsa_app::trouble::Code::NotACorpus),
        "a non-corpus folder did not name its refusal: {said}"
    );

    crate::choose_corpus(shared.clone(), fixture.root().display().to_string())
        .expect("the fixture corpus opens and is remembered");
    {
        let state = shared.lock().expect("unpoisoned");
        assert!(
            state.shelf.is_some(),
            "the chosen folder did not open a shelf"
        );
        assert_eq!(
            state.session.corpus.as_deref(),
            Some(fixture.root()),
            "the chosen folder was not remembered"
        );
    }
}

#[test]
fn the_ocr_queue_refuses_an_unknown_candidate_and_records_no_decision() {
    use tauri::Manager;

    let (app, _) = fixture_app("queue", false);
    let shared = app.state::<Shared>().clone();

    let said = crate::commands::queue::suspect_at(
        shared.clone(),
        "no-such-suspect".to_string(),
        "girsa:bavli/berakhot/2a:1#1".to_string(),
    )
    .refused("an unknown candidate is refused by name");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));

    let said = crate::commands::queue::suspect_decide(
        shared.clone(),
        "no-such-suspect".to_string(),
        "fixed".to_string(),
    )
    .refused("deciding an unknown candidate is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));

    let said = crate::commands::queue::suspect_decide(
        shared,
        "no-such-suspect".to_string(),
        "not-a-decision".to_string(),
    )
    .refused("an invented decision is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));
}

#[test]
fn the_semantic_lane_reports_its_off_state_answers_and_keeps_its_own_settings() {
    use tauri::Manager;

    let (app, _) = fixture_app("lane", false);
    let shared = app.state::<Shared>().clone();

    let row = crate::commands::lane::lane_state(shared.clone())
        .expect("a lane that is off still reports its state");
    let json = serde_json::to_value(&row).expect("the lane row serializes");
    assert_eq!(
        json.get("state").and_then(serde_json::Value::as_str),
        Some("off"),
        "a fresh lane is not off: {json}"
    );

    let answer = crate::commands::lane::lane_ask(
        shared.clone(),
        "where is krias shema".to_string(),
        Some(2),
    )
    .expect("asking an off lane is an answer, not an error");
    let json = serde_json::to_value(&answer).expect("the lane answer serializes");
    assert!(
        json.get("refused").is_some_and(|value| !value.is_null()),
        "an off lane did not refuse the question in its answer: {json}"
    );

    crate::commands::lane::lane_allow_fetch(shared.clone(), true)
        .expect("allow-fetch is a setting on the lane");
    crate::commands::lane::lane_set(shared.clone(), false, None)
        .expect("turning the lane off is allowed");
    let chosen = crate::commands::lane::lane_choose(
        shared.clone(),
        Some("bavli/berakhot".to_string()),
        true,
        false,
    )
    .expect("choosing one sefer for a lane that is off still keeps the choice");
    let json = serde_json::to_value(&chosen).expect("the lane row serializes");
    assert!(json.get("coverage").is_some(), "{json}");
    crate::commands::lane::lane_stop(shared)
        .expect("stopping a lane that is not working is not an error");
}

/// A model that takes its time, so a job can be caught in the middle of one
/// batch and told to stop.
struct SlowEmbedder {
    calls: Arc<AtomicUsize>,
    delay: std::time::Duration,
}

impl girsa_lane::Embedder for SlowEmbedder {
    fn fingerprint(&self) -> &str {
        "slow-stub-1"
    }

    fn dims(&self) -> usize {
        2
    }

    fn embed(&self, texts: &[&str]) -> Result<Vec<girsa_lane::Embedded>, girsa_lane::ModelError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        std::thread::sleep(self.delay);
        Ok(texts
            .iter()
            .map(|_| girsa_lane::Embedded {
                vector: vec![1.0, 0.0],
                truncated: false,
            })
            .collect())
    }
}

#[test]
fn the_lane_embed_job_runs_on_its_own_thread_and_stops_when_told() {
    use tauri::Manager;

    let personal = fresh_personal("lane-embed");
    let mut state = fixture_state(&personal, false);
    let calls = Arc::new(AtomicUsize::new(0));
    let adjacency = {
        let shelf = state.shelf().expect("a fixture shelf");
        let lane = girsa_lane::Lane::with(
            &personal,
            Arc::new(SlowEmbedder {
                calls: Arc::clone(&calls),
                delay: std::time::Duration::from_millis(250),
            }),
        );
        let root = shelf.root().to_path_buf();
        let mut adjacency = girsa_nearby::Adjacency::with(&root, lane, &shelf);
        adjacency
            .choose(girsa_lane::Chosen::everything(), &shelf)
            .expect("the selection saves");
        adjacency
    };
    state.lane = Some(Arc::new(std::sync::RwLock::new(adjacency)));
    let heard: Arc<std::sync::Mutex<Vec<(String, girsa_app::view::LaneProgress)>>> =
        Arc::new(std::sync::Mutex::new(Vec::new()));
    let sink = Arc::clone(&heard);
    state.lane_events = Some(Arc::new(move |event, progress| {
        sink.lock()
            .expect("the recorder is not poisoned")
            .push((event.to_string(), progress));
    }));

    let app = app(state);
    let shared = app.state::<Shared>().clone();
    crate::commands::lane::lane_embed(shared.clone()).expect("the job starts");

    // Wait until the model is actually inside its first batch.
    let waited = std::time::Instant::now();
    while calls.load(Ordering::SeqCst) == 0 && waited.elapsed() < std::time::Duration::from_secs(2)
    {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(
        calls.load(Ordering::SeqCst) > 0,
        "the job never entered the model"
    );

    let twice = crate::commands::lane::lane_embed(shared.clone())
        .refused("a second job while one is running is refused");
    assert_eq!(
        refusal(&twice),
        Some(girsa_app::trouble::Code::AlreadyWorking)
    );

    crate::commands::lane::lane_stop(shared.clone()).expect("stop is a setting");
    let working = {
        let state = shared.lock().expect("the state is not poisoned");
        Arc::clone(&state.working)
    };
    let waited = std::time::Instant::now();
    while working.load(Ordering::SeqCst) && waited.elapsed() < std::time::Duration::from_secs(5) {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(
        !working.load(Ordering::SeqCst),
        "the job thread never let go of the claim"
    );
    assert_eq!(
        calls.load(Ordering::SeqCst),
        1,
        "the job embedded another batch after stop"
    );
    let events = heard.lock().expect("the recorder is not poisoned");
    assert!(
        events
            .iter()
            .any(|(event, progress)| event == "lane-embed" && progress.doing == "done"),
        "the job never reported that it finished: {:?}",
        events.iter().map(|(event, _)| event).collect::<Vec<_>>()
    );
    assert!(
        events
            .iter()
            .any(|(event, progress)| event == "lane-embed" && progress.doing == "embed"),
        "the job never reported a batch"
    );
}

#[test]
fn the_embedding_job_names_its_sefer_in_the_window_language() {
    use tauri::Manager;

    let personal = fresh_personal("lane-embed-language");
    let mut state = fixture_state(&personal, false);
    let calls = Arc::new(AtomicUsize::new(0));
    let adjacency = {
        let shelf = state.shelf().expect("a fixture shelf");
        let lane = girsa_lane::Lane::with(
            &personal,
            Arc::new(SlowEmbedder {
                calls: Arc::clone(&calls),
                delay: std::time::Duration::from_millis(1),
            }),
        );
        let root = shelf.root().to_path_buf();
        let mut adjacency = girsa_nearby::Adjacency::with(&root, lane, &shelf);
        // One sefer, so the one batch's event names the one sefer.
        adjacency
            .choose(
                girsa_lane::Chosen::nothing().with_work("bavli/berakhot"),
                &shelf,
            )
            .expect("the selection saves");
        adjacency
    };
    state.lane = Some(Arc::new(std::sync::RwLock::new(adjacency)));
    let heard: Arc<std::sync::Mutex<Vec<(String, girsa_app::view::LaneProgress)>>> =
        Arc::new(std::sync::Mutex::new(Vec::new()));
    let sink = Arc::clone(&heard);
    state.lane_events = Some(Arc::new(move |event, progress| {
        sink.lock()
            .expect("the recorder is not poisoned")
            .push((event.to_string(), progress));
    }));

    let app = app(state);
    let shared = app.state::<Shared>().clone();
    crate::commands::settings::set_language(shared.clone(), girsa_app::session::Language::English)
        .expect("english is a language");
    crate::commands::lane::lane_embed(shared.clone()).expect("the job starts");
    let working = {
        let state = shared.lock().expect("the state is not poisoned");
        Arc::clone(&state.working)
    };
    let waited = std::time::Instant::now();
    while working.load(Ordering::SeqCst) && waited.elapsed() < std::time::Duration::from_secs(5) {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(
        !working.load(Ordering::SeqCst),
        "the job thread never let go of the claim"
    );
    let events = heard.lock().expect("the recorder is not poisoned");
    let embedded = events
        .iter()
        .find(|(event, progress)| event == "lane-embed" && progress.doing == "embed")
        .expect("the job never reported a batch");
    assert_eq!(
        embedded.1.what, "Berakhot",
        "the embedding job named its sefer in Hebrew inside an English window"
    );
}

#[test]
fn a_citation_near_miss_names_the_sefer_in_the_window_language() {
    use tauri::Manager;

    let (built, _) = fixture_app("landing-language", false);
    let shared = built.state::<Shared>().clone();
    let landing = girsa_search::citation::Landing {
        typed: "Berakhot 99a".to_string(),
        resolution: girsa_ref::resolve::Resolution::Unresolved,
        places: Vec::new(),
        near: vec![girsa_search::citation::NearMiss::AddressNotThere {
            reference: "girsa:bavli/berakhot/99a:1".parse().expect("a ref"),
            work: "bavli/berakhot".to_string(),
        }],
        more_spellings: 0,
        bare: false,
    };
    let state = shared.lock().expect("the state");
    let shelf = state.shelf().expect("the fixture shelf");
    let english = crate::commands::search::landing_row(
        &landing,
        Some(&*shelf),
        girsa_app::session::Language::English,
        girsa_cite::CiteStyle::HebrewFull,
    );
    let english = serde_json::to_value(&english).expect("the row serializes");
    assert_eq!(
        english["near"][0]["work"],
        serde_json::json!("Berakhot"),
        "a near miss was named in Hebrew inside an English window: {english}"
    );
    let hebrew = crate::commands::search::landing_row(
        &landing,
        Some(&*shelf),
        girsa_app::session::Language::Hebrew,
        girsa_cite::CiteStyle::HebrewFull,
    );
    let hebrew = serde_json::to_value(&hebrew).expect("the row serializes");
    assert_eq!(hebrew["near"][0]["work"], serde_json::json!("ברכות"));
}

#[test]
fn the_lane_names_its_seforim_in_the_window_language() {
    use tauri::Manager;

    let (built, _) = fixture_app("lane-titles-language", false);
    let shared = built.state::<Shared>().clone();
    let state = shared.lock().expect("the state");
    let shelf = state.shelf().expect("the fixture shelf");
    let slugs = vec!["bavli/berakhot".to_string(), "no/such/sefer".to_string()];
    let english =
        crate::commands::lane::lane_titles(&shelf, &slugs, girsa_app::session::Language::English);
    assert_eq!(english["bavli/berakhot"], "Berakhot");
    assert_eq!(
        english["no/such/sefer"], "no/such/sefer",
        "a sefer the shelf does not have is still named by its slug"
    );
    let hebrew =
        crate::commands::lane::lane_titles(&shelf, &slugs, girsa_app::session::Language::Hebrew);
    assert_eq!(hebrew["bavli/berakhot"], "ברכות");
}

#[test]
fn the_lane_coverage_sentence_names_the_chosen_seforim_in_the_window_language() {
    use tauri::Manager;

    let personal = fresh_personal("lane-coverage-language");
    let mut state = fixture_state(&personal, false);
    let adjacency = {
        let shelf = state.shelf().expect("a fixture shelf");
        let lane = girsa_lane::Lane::with(
            &personal,
            Arc::new(SlowEmbedder {
                calls: Arc::new(AtomicUsize::new(0)),
                delay: std::time::Duration::from_millis(0),
            }),
        );
        let root = shelf.root().to_path_buf();
        let mut adjacency = girsa_nearby::Adjacency::with(&root, lane, &shelf);
        adjacency
            .choose(
                girsa_lane::Chosen::nothing().with_work("bavli/berakhot"),
                &shelf,
            )
            .expect("the selection saves");
        adjacency
    };
    state.lane = Some(Arc::new(std::sync::RwLock::new(adjacency)));
    let app = app(state);
    let shared = app.state::<Shared>().clone();

    // What the lane counted with: the Hebrew name, which is what a surface
    // with no language setting (`girsa-lane ask`, the MCP server) prints.
    let hebrew = crate::commands::lane::lane_state(shared.clone()).expect("the lane row");
    let hebrew = serde_json::to_value(&hebrew).expect("the lane row serializes");
    let said = hebrew["coverage"].as_str().expect("a coverage sentence");
    assert!(said.contains("ברכות"), "{said}");

    // And the sentence the window draws is in the window's language: `this
    // lane covers …` named its seforim in Hebrew inside an English window.
    crate::commands::settings::set_language(shared.clone(), girsa_app::session::Language::English)
        .expect("english is a language");
    let english = crate::commands::lane::lane_state(shared).expect("the lane row");
    let english = serde_json::to_value(&english).expect("the lane row serializes");
    let said = english["coverage"].as_str().expect("a coverage sentence");
    assert!(
        said.contains("Berakhot"),
        "the lane's coverage sentence named the sefer in Hebrew inside an English window: {said}"
    );
    assert!(!said.contains("ברכות"), "{said}");
}

#[test]
fn a_search_and_the_lane_status_answer_while_the_embedding_job_is_inside_the_model() {
    use tauri::Manager;

    let personal = fresh_personal("lane-responsive");
    let mut state = fixture_state(&personal, true);
    let calls = Arc::new(AtomicUsize::new(0));
    let adjacency = {
        let shelf = state.shelf().expect("a fixture shelf");
        let lane = girsa_lane::Lane::with(
            &personal,
            Arc::new(SlowEmbedder {
                calls: Arc::clone(&calls),
                // Long enough that a command which waited on the model would be
                // visibly late rather than marginally later.
                delay: std::time::Duration::from_secs(2),
            }),
        );
        let root = shelf.root().to_path_buf();
        let mut adjacency = girsa_nearby::Adjacency::with(&root, lane, &shelf);
        adjacency
            .choose(girsa_lane::Chosen::everything(), &shelf)
            .expect("the selection saves");
        adjacency
    };
    state.lane = Some(Arc::new(std::sync::RwLock::new(adjacency)));
    let app = app(state);
    let shared = app.state::<Shared>().clone();
    crate::commands::lane::lane_embed(shared.clone()).expect("the job starts");
    let waited = std::time::Instant::now();
    while calls.load(Ordering::SeqCst) == 0 && waited.elapsed() < std::time::Duration::from_secs(2)
    {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(
        calls.load(Ordering::SeqCst) > 0,
        "the job never entered the model"
    );

    // Status polling: the lane is on and available for the whole job.
    let started = std::time::Instant::now();
    let row = crate::commands::lane::lane_state(shared.clone()).expect("the status answers");
    let row = serde_json::to_value(&row).expect("the lane row serializes");
    assert_eq!(row["enabled"], serde_json::json!(true), "{row}");
    assert_eq!(row["available"], serde_json::json!(true), "{row}");

    // And a lexical search, which never touches the lane at all.
    let page = crate::commands::search::find(shared.clone(), "מאימתי קורין".to_string(), 1, None)
        .expect("a regular search answers while the lane embeds");
    let page = serde_json::to_value(&page).expect("the page serializes");
    assert!(page["total"].as_u64().unwrap_or(0) > 0, "{page}");
    assert!(
        started.elapsed() < std::time::Duration::from_secs(1),
        "a command waited on the embedding job: {:?}",
        started.elapsed()
    );

    crate::commands::lane::lane_stop(shared.clone()).expect("stop is a setting");
    let working = {
        let state = shared.lock().expect("the state is not poisoned");
        Arc::clone(&state.working)
    };
    let waited = std::time::Instant::now();
    while working.load(Ordering::SeqCst) && waited.elapsed() < std::time::Duration::from_secs(8) {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(
        !working.load(Ordering::SeqCst),
        "the job thread never let go of the claim"
    );
}

#[test]
fn the_update_check_asks_the_release_endpoint_and_reports_what_it_found() {
    use tauri::Manager;

    const ANSWER: &str =
        include_str!("../../../crates/girsa-app/tests/stand-in/github-release.response.json");
    let personal = fresh_personal("updates");
    let mut state = fixture_state(&personal, false);
    state.check_release = Arc::new(|running| girsa_app::newer::release_from(ANSWER, running));
    let app = app(state);
    let shared = app.state::<Shared>().clone();

    let found = crate::commands::updates::check_for_update(shared.clone())
        .expect("the check answers from the response");
    assert_eq!(found.running, env!("CARGO_PKG_VERSION"));
    assert_eq!(found.latest.as_deref(), Some("v9.9.9"));
    assert!(found.newer);
    assert_eq!(
        found.at.as_deref(),
        Some("https://github.com/SYKhayyat/sefer/releases/tag/girsa-v9.9.9")
    );

    {
        let mut state = shared.lock().expect("the state is not poisoned");
        state.check_release = Arc::new(|_| {
            Err(girsa_app::newer::CheckError::Unreachable(
                "no network here".to_string(),
            ))
        });
    }
    let said = crate::commands::updates::check_for_update(shared)
        .refused("an unreachable check is refused, never answered as up to date");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::Offline));
}

#[test]
fn the_refresh_button_hands_the_shelf_tool_to_the_runner_and_says_where_the_shelf_stands() {
    use std::sync::atomic::Ordering;
    use std::sync::Mutex;
    use tauri::Manager;

    let personal = fresh_personal("library-refresh");
    let state = fixture_state(&personal, false);
    let corpus = state
        .shelf()
        .expect("the fixture shelf opens")
        .root()
        .to_path_buf();
    let base = corpus.parent().expect("the fixture root").to_path_buf();
    let markers = corpus.join(".shelf-build");
    let libraries = base.join("libraries");
    let tools = base.join("tools");
    std::fs::create_dir_all(&markers).expect("the markers folder");
    std::fs::create_dir_all(&libraries).expect("the libraries folder");
    std::fs::create_dir_all(&tools).expect("a tools folder beside the shelf");
    // A tool where `tool_near` looks for one, so the plan is built without
    // setting a process-wide variable in a parallel test run.
    std::fs::write(tools.join("build-a-shelf.mjs"), "// a stand-in\n").expect("the toy tool");
    // The record of the library that stands, and a step done for another one.
    std::fs::write(
        libraries.join("otzaria_latest.done"),
        r#"{"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","content":{"sha256":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","files":3,"bytes":9}}"#,
    )
    .expect("the library record");
    std::fs::write(
        markers.join("import.done"),
        r#"{"at":"2026-12-23T00:00:00.000Z","library":"sha256 cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc","content":"dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd"}"#,
    )
    .expect("a step done for another library");

    let app = app(state);
    let shared = app.state::<Shared>().clone();
    let said = crate::commands::updates::library_update(shared.clone())
        .expect("where the shelf stands is read off the markers");
    let json = serde_json::to_value(&said).expect("the standing serializes");
    assert_eq!(json["between"], serde_json::json!(true), "{json}");
    assert_eq!(
        json["steps"][0]["done"]["library"],
        serde_json::json!(
            "sha256 cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"
        ),
        "{json}"
    );
    assert_eq!(
        json["library"]["content"],
        serde_json::json!("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"),
        "{json}"
    );

    // The runner is the seam: no Node, no checkout and no network is touched.
    let seen: Arc<Mutex<Vec<girsa_app::library::Plan>>> = Arc::new(Mutex::new(Vec::new()));
    {
        let mut state = shared.lock().expect("the state is not poisoned");
        let seen = Arc::clone(&seen);
        state.refresh_runner = Arc::new(move |plan| {
            seen.lock()
                .expect("the list is not poisoned")
                .push(plan.clone());
            Ok(girsa_app::library::Refreshed {
                ok: true,
                code: Some(0),
                current: false,
                said: "Done.".to_string(),
            })
        });
    }
    let done = crate::commands::updates::refresh_library(shared.clone())
        .expect("the pressed button runs the tool it was given");
    assert!(done.ok);
    let plan = seen.lock().expect("the list is not poisoned").remove(0);
    assert_eq!(
        plan.args[0],
        tools.join("build-a-shelf.mjs").display().to_string()
    );
    assert_eq!(plan.args[1], corpus.display().to_string());
    assert_eq!(plan.args[2], "--refresh-otzaria");
    let flag = plan
        .args
        .iter()
        .position(|arg| arg == "--libraries")
        .expect("--libraries is passed");
    assert_eq!(plan.args[flag + 1], libraries.display().to_string());
    let flag = plan
        .args
        .iter()
        .position(|arg| arg == "--personal")
        .expect("--personal is passed");
    assert_eq!(plan.args[flag + 1], personal.display().to_string());
    // The claim on the long job is let go however the call ended.
    {
        let state = shared.lock().expect("the state is not poisoned");
        assert!(!state.working.load(Ordering::SeqCst));
        state.working.store(true, Ordering::SeqCst);
    }
    let busy = crate::commands::updates::refresh_library(shared.clone())
        .refused("a second long job while one is running is refused");
    assert_eq!(
        refusal(&busy),
        Some(girsa_app::trouble::Code::AlreadyWorking)
    );
    {
        let state = shared.lock().expect("the state is not poisoned");
        state.working.store(false, Ordering::SeqCst);
    }

    let _ = std::fs::remove_dir_all(&markers);
    let _ = std::fs::remove_dir_all(&libraries);
    let _ = std::fs::remove_dir_all(&tools);
}

#[test]
fn a_scan_answers_its_reading_and_refuses_a_page_it_does_not_have() {
    use tauri::Manager;

    let (app, _) = fixture_app("scans", false);
    let shared = app.state::<Shared>().clone();
    let slug = "bavli/berakhot".to_string();

    let reading = crate::commands::scans::scan_reading(shared.clone(), slug.clone())
        .expect("how far a scan has been read is asked of any work");
    let json = serde_json::to_value(&reading).expect("a reading serializes");
    assert!(json.get("slug").is_some(), "{json}");

    assert!(
        crate::commands::scans::scan_words(shared.clone(), slug.clone(), 1)
            .expect("an unread page answers with no words")
            .is_none(),
        "an unread page answered with words"
    );

    let said = crate::commands::scans::scan_read_page(
        shared.clone(),
        slug.clone(),
        1,
        0.0,
        100.0,
        Vec::new(),
    )
    .refused("a page with no width is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoPage));

    crate::commands::scans::scan_read_page(
        shared.clone(),
        slug.clone(),
        1,
        100.0,
        100.0,
        Vec::new(),
    )
    .expect("glyphs read off a page are recorded");
    let words = crate::commands::scans::scan_words(shared.clone(), slug.clone(), 1)
        .expect("the page just read comes back");
    assert!(words.is_some(), "the page was recorded and then lost");

    let said = crate::commands::scans::scan_ocr_page(
        shared.clone(),
        slug.clone(),
        1,
        10,
        10,
        "not base64 !!!".to_string(),
    )
    .refused("a picture that is not base64 is refused");
    assert!(said.contains("did not decode"), "{said}");

    let said = crate::commands::scans::scan_mark(shared.clone(), slug.clone(), 1, 2, 1, None, None)
        .refused("a reversed highlight is refused");
    assert_eq!(
        refusal(&said),
        Some(girsa_app::trouble::Code::NothingChosen)
    );

    let _ = crate::commands::scans::scan_mark(shared.clone(), slug.clone(), 1, 0, 0, None, None)
        .refused("marking a page nobody read is refused");
    let _ = crate::commands::scans::scan_marks(shared.clone(), slug.clone(), 1)
        .refused("highlights on a work that is not a scan are refused");

    // A work that is not a scan has no paged mapping to address.
    let _ = crate::commands::scans::scan_at(shared.clone(), slug.clone(), 1)
        .refused("a page of a non-scan has no printed address");
    let _ = crate::commands::scans::scan_page_of(shared.clone(), slug.clone(), "2a".to_string())
        .refused("a non-scan cannot answer where a daf is");
    let _ = crate::commands::scans::scan_copy(shared.clone(), slug.clone(), 1)
        .refused("a non-scan cannot be copied as a mareh makom");

    let said = crate::commands::scans::scan_map(
        shared.clone(),
        slug.clone(),
        "not-a-scheme".to_string(),
        Vec::new(),
        None,
    )
    .refused("an unknown paging scheme is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));

    let _ = crate::commands::scans::scan_gap(shared.clone())
        .expect("the gap report answers for a shelf with an index");

    let _ = crate::commands::scans::scan_forget(shared, slug)
        .refused("forgetting a mapping on a non-scan still reaches the scan check");
}

#[test]
fn book_details_answers_the_identity_credits_and_counts_from_the_record() {
    use tauri::Manager;

    let (built, _) = fixture_app("book-details", false);
    let shared = built.state::<Shared>().clone();
    let slug = "bavli/berakhot".to_string();

    let book = crate::commands::shelf::book_details(shared.clone(), slug.clone())
        .expect("a sefer on the shelf has a page");
    let json = serde_json::to_value(&book).expect("the book page serializes");
    assert_eq!(json["work"]["slug"], slug);
    assert!(
        json["credits"]
            .as_array()
            .is_some_and(|credits| credits.iter().any(|credit| credit["of"] == "source")),
        "the credits are generated from the record: {json}"
    );
    assert!(
        json["segments"].as_u64().is_some_and(|n| n > 0),
        "the count is on the page: {json}"
    );
    assert!(
        json["reading"].is_null(),
        "a text sefer has no OCR progress: {json}"
    );
    assert_eq!(json["paged"], false);
    assert!(
        json.get("shelves").is_some_and(serde_json::Value::is_array),
        "where it stands is on the page: {json}"
    );

    let said = crate::commands::shelf::book_details(shared.clone(), "no/such/sefer".to_string())
        .refused("an unknown sefer has no page");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSefer));

    let none = app(no_shelf(Some("no seforim yet")));
    let said = crate::commands::shelf::book_details(none.state::<Shared>().clone(), slug)
        .refused("no shelf has no book page");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoShelf));
}

#[test]
fn a_shelf_row_and_the_book_page_carry_the_sefer_status() {
    use tauri::Manager;

    let (built, _) = fixture_app("status", true);
    let shared = built.state::<Shared>().clone();
    let slug = "bavli/berakhot";
    let cards = crate::commands::shelf::titles(shared.clone(), vec![slug.to_string()])
        .expect("the tab titles answer");
    let card = cards
        .iter()
        .find(|card| card.slug == slug)
        .expect("the sefer is named");
    let row_status = card.status.expect("a shelf row carries the status column");
    assert!(row_status.indexed, "the fixture has a built index");
    assert!(!row_status.ocr_partial, "a text work is not a scan");
    assert!(!row_status.corrected);

    let book = crate::commands::shelf::book_details(shared, slug.to_string())
        .expect("the book page opens");
    assert_eq!(book.status, Some(row_status));
    assert!(book.proof.is_none(), "a text work has no scan proof");
}

#[test]
fn book_note_is_kept_in_the_personal_layer_and_comes_back_with_the_page() {
    use tauri::Manager;

    let (built, personal) = fixture_app("book-note", false);
    let shared = built.state::<Shared>().clone();
    let slug = "bavli/berakhot".to_string();

    let before = crate::commands::shelf::book_details(shared.clone(), slug.clone())
        .expect("the page answers before a note");
    let before = serde_json::to_value(&before).expect("the page serializes");
    assert_eq!(before["note"], "");

    let after = crate::commands::shelf::book_note(
        shared.clone(),
        slug.clone(),
        "  look at the first Tosfos  ".to_string(),
    )
    .expect("the note is kept and the page comes back");
    let after = serde_json::to_value(&after).expect("the page serializes");
    assert_eq!(after["note"], "look at the first Tosfos");

    let kept = std::fs::read_to_string(personal.join("book-notes.json"))
        .expect("the note is written in the personal layer");
    assert!(kept.contains("bavli/berakhot"), "{kept}");
    assert!(kept.contains("look at the first Tosfos"), "{kept}");

    let said = crate::commands::shelf::book_note(
        shared.clone(),
        "no/such/sefer".to_string(),
        "nowhere".to_string(),
    )
    .refused("an unknown sefer cannot be given a note");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSefer));

    // The file is the reader's layer; reopening the real personal directory
    // sees the same note, not a session copy.
    let rebuilt = app(fixture_state(&personal, false));
    let reread = crate::commands::shelf::book_details(rebuilt.state::<Shared>().clone(), slug)
        .expect("the page answers from the reopened shelf");
    let reread = serde_json::to_value(&reread).expect("the page serializes");
    assert_eq!(reread["note"], "look at the first Tosfos");
}

#[test]
fn a_declared_start_page_is_kept_over_the_last_position_and_can_be_cleared() {
    use tauri::Manager;

    let (built, personal) = fixture_app("start-page", false);
    let shared = built.state::<Shared>().clone();
    let slug = "bavli/berakhot".to_string();
    let start: girsa_corpus::segment::SegmentId =
        "girsa:bavli/berakhot/2a:1#1".parse().expect("a segment id");
    let last: girsa_corpus::segment::SegmentId =
        "girsa:bavli/berakhot/2a:2#2".parse().expect("a segment id");

    assert_eq!(
        crate::commands::panes::start_page(shared.clone(), slug.clone())
            .expect("no declared start is not a refusal"),
        None
    );
    assert_eq!(
        crate::commands::panes::set_start_page(shared.clone(), slug.clone(), Some(start.clone()))
            .expect("the start page is kept"),
        Some(start.clone())
    );
    assert_eq!(
        crate::commands::panes::start_page(shared.clone(), slug.clone()).expect("the start page"),
        Some(start.clone())
    );
    let kept = std::fs::read_to_string(personal.join("starts.json")).expect("starts.json");
    assert!(kept.contains("bavli/berakhot"), "{kept}");

    // A fresh window reads what the first one saved and opens at it, even when
    // the session remembers a later line.
    let again = app(fixture_state(&personal, false));
    let shared = again.state::<Shared>().clone();
    assert_eq!(
        crate::commands::panes::start_page(shared.clone(), slug.clone())
            .expect("the declared start survived the restart"),
        Some(start.clone())
    );
    {
        let mut state = shared.lock().expect("unpoisoned");
        state.session.remember(last.clone());
    }
    let pane = crate::commands::panes::open_tab(shared.clone(), slug.clone(), None)
        .expect("opening a tab");
    {
        let state = shared.lock().expect("unpoisoned");
        assert_eq!(
            state
                .session
                .workspace
                .pane(pane)
                .and_then(|pane| pane.at.clone()),
            Some(start.clone()),
            "the declared start did not win over the last position"
        );
    }
    crate::commands::panes::close_pane(shared.clone(), pane).expect("closing the pane");
    assert_eq!(
        crate::commands::panes::set_start_page(shared.clone(), slug.clone(), None)
            .expect("clearing the declared start"),
        None
    );
    let pane = crate::commands::panes::open_tab(shared.clone(), slug.clone(), None)
        .expect("opening a tab again");
    {
        let state = shared.lock().expect("unpoisoned");
        assert_eq!(
            state
                .session
                .workspace
                .pane(pane)
                .and_then(|pane| pane.at.clone()),
            Some(last),
            "with nothing declared, the last position opens"
        );
    }

    let foreign: girsa_corpus::segment::SegmentId =
        "girsa:bavli/shabbat/2a:1#1".parse().expect("a segment id");
    let said = crate::commands::panes::set_start_page(shared.clone(), slug, Some(foreign))
        .refused("another sefer's place is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));
    let said =
        crate::commands::panes::set_start_page(shared.clone(), "no/such/sefer".to_string(), None)
            .refused("an unknown sefer is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSefer));
    let said = crate::commands::panes::start_page(shared, "no/such/sefer".to_string())
        .refused("an unknown sefer has no start page");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSefer));
}

#[test]
fn a_pinned_mefaresh_is_kept_in_the_personal_layer_and_comes_first() {
    use tauri::Manager;

    let (built, personal) = fixture_app("pin-mefaresh", false);
    let shared = built.state::<Shared>().clone();
    let at = "girsa:bavli/berakhot/2a:1#1".to_string();
    let work = "bavli/tosafot-on-berakhot";

    assert_eq!(
        crate::commands::links::pin_mefaresh(shared.clone(), at.clone(), Some(work.to_string()))
            .expect("the pin is kept"),
        Some(work.to_string())
    );
    let kept = std::fs::read_to_string(personal.join("pinned.json")).expect("pinned.json");
    assert!(kept.contains("bavli/berakhot"), "{kept}");
    assert!(kept.contains(work), "{kept}");

    let listed = crate::commands::links::links(shared.clone(), at.clone(), None, None, None)
        .expect("the links come back");
    assert_eq!(listed.pinned.as_deref(), Some(work));
    assert_eq!(
        listed.links.first().map(|link| link.work.as_str()),
        Some(work),
        "the pinned commentary did not come first"
    );

    // A fresh window reads what the first one saved.
    let again = app(fixture_state(&personal, false));
    let shared = again.state::<Shared>().clone();
    let listed = crate::commands::links::links(shared.clone(), at.clone(), None, None, None)
        .expect("the links come back after a restart");
    assert_eq!(listed.pinned.as_deref(), Some(work));
    assert_eq!(
        listed.links.first().map(|link| link.work.as_str()),
        Some(work)
    );

    assert_eq!(
        crate::commands::links::pin_mefaresh(shared.clone(), at.clone(), None)
            .expect("the pin is cleared"),
        None
    );
    let listed = crate::commands::links::links(shared.clone(), at, None, None, None)
        .expect("the links come back after clearing");
    assert_eq!(listed.pinned, None);

    let said = crate::commands::links::pin_mefaresh(
        shared.clone(),
        "girsa:bavli/berakhot/2a:1#1".to_string(),
        Some("no/such/commentary".to_string()),
    )
    .refused("an unknown commentary is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));
    let said = crate::commands::links::pin_mefaresh(
        shared,
        "girsa:bavli/berakhot/2a:1#999".to_string(),
        Some(work.to_string()),
    )
    .refused("a line not in the sefer is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));
}

#[test]
fn a_book_font_is_kept_per_sefer_and_comes_back_on_its_page() {
    use tauri::Manager;

    let (built, personal) = fixture_app("book-font", false);
    let shared = built.state::<Shared>().clone();
    let slug = "bavli/berakhot";

    let before = crate::commands::shelf::book_details(shared.clone(), slug.to_string())
        .expect("the book page opens");
    assert_eq!(before.font, None);
    assert!(!before.fonts.is_empty());

    let after = crate::commands::shelf::set_book_font(
        shared.clone(),
        slug.to_string(),
        Some("David CLM".to_string()),
    )
    .expect("the font is kept");
    assert_eq!(after.font.as_deref(), Some("David CLM"));
    let kept = std::fs::read_to_string(personal.join("book-fonts.json")).expect("book-fonts.json");
    assert!(kept.contains(slug), "{kept}");
    assert!(kept.contains("David CLM"), "{kept}");

    // A fresh window reads the personal layer, and the opening state carries
    // the map so the panes can use it without a second question.
    let again = app(fixture_state(&personal, false));
    let shared = again.state::<Shared>().clone();
    let opening = crate::state(shared.clone()).expect("the opening state");
    assert_eq!(
        opening.book_fonts.get(slug).map(String::as_str),
        Some("David CLM")
    );
    let page = crate::commands::shelf::book_details(shared.clone(), slug.to_string())
        .expect("the page opens after a restart");
    assert_eq!(page.font.as_deref(), Some("David CLM"));

    let cleared = crate::commands::shelf::set_book_font(shared.clone(), slug.to_string(), None)
        .expect("the font is cleared");
    assert_eq!(cleared.font, None);

    let said = crate::commands::shelf::set_book_font(
        shared,
        "no/such/sefer".to_string(),
        Some("David CLM".to_string()),
    )
    .refused("an unknown sefer is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSefer));
}

#[test]
fn a_report_is_saved_with_its_version_and_a_print_range_comes_back() {
    use tauri::Manager;

    let (built, personal) = fixture_app("report", false);
    let shared = built.state::<Shared>().clone();

    let saved = crate::commands::report::save_report(
        shared.clone(),
        "Sefer: ברכות\nPlace: 2a:1".to_string(),
    )
    .expect("a report is saved");
    let json = serde_json::to_value(&saved).expect("saved report serializes");
    let path = json
        .get("path")
        .and_then(serde_json::Value::as_str)
        .expect("the report names its path");
    assert!(path.starts_with(&personal.join("reports").display().to_string()));
    let body = std::fs::read_to_string(path).expect("the report is readable");
    assert!(
        body.starts_with(&format!("Girsa {}\n", env!("CARGO_PKG_VERSION"))),
        "{body}"
    );
    assert!(body.contains("Sefer: ברכות"), "{body}");

    let said = crate::commands::report::save_report(shared.clone(), "   ".to_string())
        .refused("an empty report is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::ReadOnly));

    let sheet = crate::commands::reading::sefer_sheet_range(
        shared.clone(),
        "girsa:bavli/berakhot/2a:1#1".to_string(),
        "girsa:bavli/berakhot/2a:2#2".to_string(),
    )
    .expect("a range of lines comes back as a sheet");
    let json = serde_json::to_value(&sheet).expect("the range sheet serializes");
    assert!(
        json.get("lines")
            .and_then(serde_json::Value::as_array)
            .is_some_and(|lines| lines.len() >= 2),
        "the range sheet has no lines: {json}"
    );
    let said = crate::commands::reading::sefer_sheet_range(
        shared,
        "girsa:bavli/berakhot/2a:1#1".to_string(),
        "girsa:no/such/sefer/1#1".to_string(),
    )
    .refused("a range across two seforim is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));
}

#[test]
fn a_date_converts_both_ways_and_an_impossible_one_is_refused() {
    let answer = crate::commands::luach::convert_date("hebrew".to_string(), 5785, 7, 1)
        .expect("Rosh Hashanah converts");
    let json = serde_json::to_value(&answer).expect("date answer serializes");
    assert_eq!(
        json.pointer("/civil/year")
            .and_then(serde_json::Value::as_i64),
        Some(2024)
    );
    assert_eq!(
        json.pointer("/civil/month")
            .and_then(serde_json::Value::as_u64),
        Some(10)
    );
    assert_eq!(
        json.pointer("/civil/day")
            .and_then(serde_json::Value::as_u64),
        Some(3)
    );
    assert!(
        json.get("hebrew_said")
            .and_then(serde_json::Value::as_str)
            .is_some(),
        "the Hebrew date is said: {json}"
    );

    let said = crate::commands::luach::convert_date("civil".to_string(), 2023, 2, 29)
        .refused("29 February in a common year is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));
    let said = crate::commands::luach::convert_date("lunar".to_string(), 2024, 1, 1)
        .refused("an invented date kind is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));
}

#[test]
fn a_life_event_is_answered_and_an_unknown_one_is_refused() {
    let answer = crate::commands::luach::life_event(
        "yahrzeit".to_string(),
        "hebrew".to_string(),
        5780,
        8,
        12,
        2024,
        1,
        1,
    )
    .expect("a yahrzeit is arithmetic");
    let json = serde_json::to_value(&answer).expect("a life answer serializes");
    assert_eq!(
        json.get("kind").and_then(serde_json::Value::as_str),
        Some("yahrzeit")
    );
    assert!(
        json.pointer("/lines/0/key")
            .and_then(serde_json::Value::as_str)
            == Some("yahrzeitNext"),
        "the life answer names its line: {json}"
    );
    assert!(
        json.pointer("/lines/0/answer/hebrew_said")
            .and_then(serde_json::Value::as_str)
            .is_some(),
        "and says the Hebrew date: {json}"
    );
    let said = crate::commands::luach::life_event(
        "birthday".to_string(),
        "civil".to_string(),
        1990,
        1,
        1,
        2024,
        1,
        1,
    )
    .refused("an invented life event is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));
}

#[test]
fn a_book_look_is_kept_per_sefer_and_falls_back_when_cleared() {
    use tauri::Manager;

    let (built, personal) = fixture_app("book-look", false);
    let shared = built.state::<Shared>().clone();
    let slug = "bavli/berakhot";

    let before = crate::commands::shelf::book_details(shared.clone(), slug.to_string())
        .expect("the book page opens");
    assert_eq!(before.look, None);

    let after = crate::commands::shelf::set_book_look(
        shared.clone(),
        slug.to_string(),
        Some("sepia".to_string()),
        Some(42),
    )
    .expect("the look is kept");
    let look = after.look.expect("the page carries its look");
    assert_eq!(look.paper.as_deref(), Some("sepia"));
    assert_eq!(look.column_ch, Some(42));
    let kept = std::fs::read_to_string(personal.join("book-looks.json")).expect("book-looks.json");
    assert!(kept.contains(slug), "{kept}");
    assert!(kept.contains("sepia"), "{kept}");

    let again = app(fixture_state(&personal, false));
    let shared = again.state::<Shared>().clone();
    let opening = crate::state(shared.clone()).expect("the opening state");
    assert_eq!(
        opening
            .book_looks
            .get(slug)
            .and_then(|l| l.paper.as_deref()),
        Some("sepia")
    );
    let page = crate::commands::shelf::book_details(shared.clone(), slug.to_string())
        .expect("the page opens after a restart");
    assert_eq!(page.look.and_then(|l| l.column_ch), Some(42));

    let cleared =
        crate::commands::shelf::set_book_look(shared.clone(), slug.to_string(), None, Some(0))
            .expect("the look is cleared");
    assert_eq!(cleared.look, None);

    let said = crate::commands::shelf::set_book_look(
        shared.clone(),
        slug.to_string(),
        Some("paper".to_string()),
        None,
    )
    .refused("an unknown paper is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));
    let said = crate::commands::shelf::set_book_look(
        shared,
        "no/such/sefer".to_string(),
        Some("night".to_string()),
        None,
    )
    .refused("an unknown sefer is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSefer));
}

#[test]
fn page_proof_levels_are_refused_for_a_non_scan_and_a_bad_page() {
    use tauri::Manager;

    let (built, _) = fixture_app("proof", false);
    let shared = built.state::<Shared>().clone();
    let slug = "bavli/berakhot".to_string();

    let said = crate::commands::proof::proof_page(shared.clone(), slug.clone(), 1)
        .refused("a text work has no scan page to proof");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoPage));
    let said = crate::commands::proof::set_proof_level(shared.clone(), slug.clone(), 1, 1)
        .refused("a text work cannot be given a proof level");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoPage));
    let said = crate::commands::proof::set_proof_level(shared, slug, 1, 3)
        .refused("a fourth proof state is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoPage));
}

/// I2's data: the page-scoped candidate list is refused for a work with no
/// scan page, and never answers with the whole queue instead.
#[test]
fn the_page_suspects_command_refuses_a_page_the_work_does_not_have() {
    use tauri::Manager;

    let (built, _) = fixture_app("page-suspects", false);
    let shared = built.state::<Shared>().clone();
    let said =
        crate::commands::queue::page_suspects(shared.clone(), "bavli/berakhot".to_string(), 1)
            .refused("a text work has no page for a candidate to sit on");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoPage));
}

/// `/resolve` — smart navigation's one question (#66): *what text does this
/// reference name, or which places could it be.*
///
/// The three answers are asserted against the fixture shelf: a typed masechet
/// and daf comes back as the words; a bare `2a` comes back as the masechtos to
/// choose from; and a line that names nothing says so rather than picking.
#[test]
fn a_typed_reference_answers_with_its_words_or_with_the_places_it_could_be() {
    use tauri::Manager;

    let (built, _) = fixture_app("resolve-text", false);
    let shared = built.state::<Shared>().clone();

    let one: serde_json::Value = serde_json::from_str(
        &crate::post::resolved_text(&shared, "Berakhot 2a", None).expect("a place answers"),
    )
    .expect("it is JSON");
    assert_eq!(one["state"], "one", "{one}");
    assert_eq!(one["ref"], "girsa:bavli/berakhot/2a", "{one}");
    assert!(
        one["text"].as_str().is_some_and(|text| !text.is_empty()),
        "the words of daf 2a came back empty: {one}"
    );
    let segments = one["segments"].as_array().expect("the segments");
    assert!(
        segments
            .iter()
            .all(|segment| segment["id"].is_string() && segment["text"].is_string()),
        "a segment is its id and its text: {one}"
    );
    assert!(
        one["display"].is_string() && one["he_title"].is_string(),
        "the shelf formatted the citation: {one}"
    );

    // `2a` alone is a daf and no masechet: every daf-addressed work, offered.
    let bare: serde_json::Value = serde_json::from_str(
        &crate::post::resolved_text(&shared, "2a", None).expect("a bare daf answers"),
    )
    .expect("it is JSON");
    assert_eq!(bare["state"], "ambiguous", "{bare}");
    let candidates = bare["candidates"].as_array().expect("candidates");
    assert!(
        candidates
            .iter()
            .any(|candidate| candidate["ref"] == "girsa:bavli/berakhot/2a"),
        "Berakhot is one of the masechtos a bare 2a could be in: {bare}"
    );
    assert!(
        candidates
            .iter()
            .all(|candidate| candidate["ref"] != "girsa:shulchan-arukh/orach-chayim/2a"),
        "a sefer addressed by siman is not a masechet: {bare}"
    );
}

#[test]
fn a_setting_that_could_not_be_saved_is_refused_and_not_answered_as_saved() {
    use tauri::Manager;

    // The session file the window was told it wrote is a directory: the write
    // beside succeeds and the rename over it fails, which is what a full disk
    // or a read-only layer looks like from here.
    let (built, personal) = fixture_app("settings-unsaved", false);
    let blocked = personal.join("session.json");
    let _ = std::fs::remove_dir_all(&blocked);
    std::fs::create_dir_all(&blocked).expect("a directory where the session should be");
    let shared = built.state::<Shared>().clone();
    {
        let mut state = shared.lock().expect("the state lock");
        state.session_path = blocked;
    }

    let said = crate::commands::settings::set_text_size(shared.clone(), 140)
        .refused("a session file that will not write was reported as a saved change");
    assert_eq!(
        refusal(&said),
        Some(girsa_app::trouble::Code::ReadOnly),
        "the refusal does not name what went wrong: {said}"
    );
    assert!(
        said.contains("could not be saved"),
        "the reader is not told the setting was not kept: {said}"
    );

    let said = crate::commands::settings::set_language(
        shared.clone(),
        girsa_app::session::Language::English,
    )
    .refused("the language change was reported as saved as well");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::ReadOnly));

    // Every command whose whole job is to change a remembered setting or the
    // arrangement has to answer with the failed write too. Each of these used
    // `State::save`, which logs to the terminal and returns nothing, so the
    // window was told the change was kept and the next start put the old value
    // back with nothing having said so.
    for said in [
        crate::commands::panes::set_pointing(shared.clone(), "plain".to_string())
            .refused("a pointing change that did not save was answered as saved"),
        crate::commands::luach::set_shemos(shared.clone(), "as-written".to_string())
            .refused("a shemos change that did not save was answered as saved"),
        crate::commands::luach::set_day_turns_at(shared.clone(), 20)
            .refused("a day-turn hour that did not save was answered as saved"),
        crate::commands::cite::set_cite_style(shared.clone(), "english".to_string())
            .refused("a citation style that did not save was answered as saved"),
        crate::commands::desks::desk_keep(shared.clone(), "my desk".to_string(), false)
            .refused("a kept desk that did not save was answered as kept"),
        crate::commands::panes::set_ratio(shared.clone(), 0, 500)
            .refused("a divider that did not save was answered as saved"),
    ] {
        assert_eq!(
            refusal(&said),
            Some(girsa_app::trouble::Code::ReadOnly),
            "the failed save did not refuse as read-only: {said}"
        );
        assert!(
            said.contains("could not be saved"),
            "the reader is not told the change was not kept: {said}"
        );
    }
}

#[test]
fn the_plugin_commands_install_switch_and_remove_a_package() {
    use std::io::{Cursor, Write};
    use tauri::Manager;

    // The store is named here so `tools/commands.mjs` sees the command on the
    // surface; the test does not call it because it would reach the network.
    let _store: fn() -> Result<crate::commands::plugins::PluginStore, String> =
        crate::commands::plugins::plugin_store;

    let personal = std::env::temp_dir().join(format!("girsa-shell-plugins-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&personal);
    std::fs::create_dir_all(&personal).expect("temp personal");

    let manifest = r#"{
        "schemaVersion": 1,
        "id": "org.example.words",
        "name": "Daf words",
        "version": "1.0.0",
        "minAppVersion": "0.1.0",
        "contributes": { "toolTab": { "title": "Words", "entry": "index.js" } }
    }"#;
    let mut bytes = Cursor::new(Vec::new());
    {
        let mut writer = zip::ZipWriter::new(&mut bytes);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        writer
            .start_file("manifest.json", options)
            .expect("manifest");
        writer
            .write_all(manifest.as_bytes())
            .expect("manifest write");
        writer.start_file("index.js", options).expect("index");
        writer.write_all(b"export {};").expect("index write");
        writer.finish().expect("zip");
    }
    let package = personal.join("words.girsa-plugin");
    std::fs::write(&package, bytes.into_inner()).expect("package file");

    let mut state = no_shelf(None);
    state.personal = personal.clone();
    let app = app(state);
    let shared = app.state::<Shared>();

    let installed =
        crate::commands::plugins::plugin_install(shared.clone(), package.display().to_string())
            .expect("installs");
    assert_eq!(installed.len(), 1);
    assert!(installed[0].enabled);
    assert_eq!(installed[0].manifest.id, "org.example.words");

    let listed = crate::commands::plugins::plugins(shared.clone()).expect("lists");
    assert_eq!(listed.len(), 1);

    let off = crate::commands::plugins::plugin_set_enabled(
        shared.clone(),
        "org.example.words".to_string(),
        false,
    )
    .expect("disables");
    assert!(!off[0].enabled);

    let left =
        crate::commands::plugins::plugin_remove(shared.clone(), "org.example.words".to_string())
            .expect("removes");
    assert!(left.is_empty());
    let _ = std::fs::remove_dir_all(&personal);
}

#[test]
fn the_dictionary_command_hands_back_the_four_answers_and_refuses_an_unknown_kind() {
    use tauri::Manager;

    let (built, _) = fixture_app("dictionary", false);
    let shared = built.state::<Shared>().clone();
    let root = {
        let state = shared.lock().expect("unpoisoned");
        let shelf = state.shelf().expect("the fixture shelf");
        shelf.root().to_path_buf()
    };

    // No file on this shelf: the answer is *no file*, and that is not an error.
    let none = crate::commands::dictionary::dictionary_lookup(
        shared.clone(),
        "aramaic".to_string(),
        "קקק".to_string(),
    )
    .expect("a shelf with no dictionary is an answer, not a failure");
    assert_eq!(none["kind"], "aramaic");
    assert_eq!(none["answer"]["state"], "no_file");

    // An invented acronym, in a file this fixture shelf never shipped.
    let file = r#"{"version":"fixture-edition-1","source":"invented for this test","entries":[{"headword":"קק״ק","meaning":"an invented expansion"}]}"#;
    std::fs::write(root.join("acronyms.json"), file).expect("write the fixture dictionary");
    let told = crate::commands::dictionary::dictionary_lookup(
        shared.clone(),
        "acronyms".to_string(),
        "קק\"ק".to_string(),
    )
    .expect("a word with a row answers");
    assert_eq!(told["answer"]["state"], "told");
    assert_eq!(told["answer"]["version"], "fixture-edition-1");
    assert_eq!(
        told["answer"]["entries"][0]["meaning"],
        "an invented expansion"
    );
    assert_eq!(
        told["answer"]["entries"][0]["source"],
        "invented for this test"
    );

    let silent = crate::commands::dictionary::dictionary_lookup(
        shared.clone(),
        "acronyms".to_string(),
        "אבג".to_string(),
    )
    .expect("a word the file does not hold is an answer");
    assert_eq!(silent["answer"]["state"], "silent");
    assert_eq!(silent["answer"]["headwords"], 1);

    let _ = std::fs::remove_file(root.join("acronyms.json"));

    let said = crate::commands::dictionary::dictionary_lookup(
        shared,
        "nonsense".to_string(),
        "אבג".to_string(),
    )
    .refused("an unknown dictionary kind is refused by name");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));
}

#[test]
fn a_parallel_drawn_by_hand_is_offered_on_the_lane_and_opens_the_compare_desk() {
    use tauri::Manager;

    // #47 in the shell: the two commands the window asks. A claim drawn as
    // `parallel-to` is offered by the lane, and the compare desk opens the
    // pair from either direction with the claim's provenance. A pair nobody
    // called parallel is refused with a sentence, not an empty panel.
    let (app, _) = fixture_app("parallels", false);
    let shared = app.state::<Shared>().clone();
    let left = "girsa:bavli/berakhot/2a:1#1".to_string();
    let right = "girsa:bavli/berakhot/2a:2#2".to_string();

    // Before anybody says parallel the lane is empty and the comparison is
    // refused — the relation is the graph, not the words.
    let lane = crate::commands::parallels::parallels(shared.clone(), left.clone())
        .expect("the lane answers");
    assert!(lane.parallels.is_empty(), "nothing is parallel yet");
    let said = crate::commands::parallels::compare(shared.clone(), left.clone(), right.clone())
        .expect_err("two unjoined places do not open side by side");
    assert!(said.starts_with("not-parallel: "), "{said}");
    assert!(
        said.contains("nothing in the graph joins"),
        "the refusal says why: {said}"
    );

    crate::commands::links::link_draw(
        shared.clone(),
        left.clone(),
        right.clone(),
        "parallel-to".to_string(),
    )
    .expect("drawing a parallel by hand writes it into the reader's layer");

    let lane = crate::commands::parallels::parallels(shared.clone(), left.clone())
        .expect("the lane answers with the claim");
    assert_eq!(lane.parallels.len(), 1, "the one claim is offered");
    assert_eq!(lane.parallels[0].work, "bavli/berakhot");
    assert!(
        !lane.parallels[0].address.is_empty(),
        "the row names the place it points to"
    );
    assert_eq!(lane.parallels[0].kind, "parallel-to");

    let compared = crate::commands::parallels::compare(shared.clone(), left.clone(), right.clone())
        .expect("the parallel opens the comparison");
    assert_eq!(compared.left.at, left);
    assert_eq!(compared.right.at, right);
    assert_eq!(compared.method, "by-hand");
    assert!(
        compared.curated,
        "a drawn claim is the reader's own assertion"
    );
    assert!(compared.mine, "it is the reader's own drawing");

    // The other way round is the same pair: a comparison is just two refs.
    let reversed = crate::commands::parallels::compare(shared.clone(), right.clone(), left.clone())
        .expect("the comparison opens from either direction");
    assert_eq!(reversed.left.at, right);
    assert_eq!(reversed.right.at, left);

    // Taking the claim back closes the comparison again.
    crate::commands::links::link_repair(
        shared.clone(),
        format!("{left} → {right}"),
        "reject".to_string(),
        None,
    )
    .expect("the claim is rejected");
    let lane = crate::commands::parallels::parallels(shared.clone(), left.clone())
        .expect("the lane answers after a rejection");
    assert!(lane.parallels.is_empty(), "a rejected claim is not offered");
    let said = crate::commands::parallels::compare(shared, left, right)
        .expect_err("a rejected parallel does not open");
    assert!(said.starts_with("parallel-rejected: "), "{said}");
    assert!(
        said.contains("rejected in your own layer"),
        "the refusal names the rejection: {said}"
    );
}

#[test]
fn a_comparison_can_be_copied_as_one_packet() {
    use tauri::Manager;

    // #47: the compare desk is not display-only. A compared pair can be put
    // on the clipboard as one Source Packet, the left side quoted and the
    // right side beside it in `related`.
    let (app, _) = fixture_app("parallels-copy", false);
    let shared = app.state::<Shared>().clone();
    let left = "girsa:bavli/berakhot/2a:1#1".to_string();
    let right = "girsa:bavli/berakhot/2a:2#2".to_string();
    crate::commands::links::link_draw(
        shared.clone(),
        left.clone(),
        right.clone(),
        "parallel-to".to_string(),
    )
    .expect("drawing a parallel by hand writes it into the reader's layer");

    // Unjoined places are refused with the same sentence as the desk.
    let said = match crate::commands::parallels::compare_copy(
        shared.clone(),
        left.clone(),
        "girsa:bavli/berakhot/2a:3#3".to_string(),
    ) {
        Err(said) => said,
        Ok(_) => panic!("nothing joins those two places"),
    };
    assert!(said.contains("nothing in the graph joins"), "{said}");

    let copied = crate::commands::parallels::compare_copy(shared, left, right)
        .expect("the comparison is put down as one packet");
    assert!(
        copied.reference.starts_with("girsa:bavli/berakhot/2a:1"),
        "the left side is the one quoted: {}",
        copied.reference
    );
    assert!(!copied.display.is_empty(), "the citation travels too");
    assert!(copied.lines >= 1, "the quoted side has its words");
}

// The three lanes beside a daf (#50), driven through the shell's commands.
//
// The data types and the engine answers have their own tests. This one pins the
// wiring: every lane command reaches the shelf and the reader's language
// settings, and a language added, hidden and removed moves the beside rows with
// it.
#[test]
fn the_three_lanes_beside_a_daf_reach_the_window_and_keep_their_settings() {
    use tauri::Manager;

    let (app, _) = fixture_app("apparatus", false);
    let shared = app.state::<Shared>().clone();
    let fixture = girsa_fixture::indexed();
    let root = fixture.root().to_path_buf();
    let slug = "mishnah-berakhot".to_string();

    // A real place and its words from the fixture shelf.
    let (at, text) = {
        let state = shared.lock().expect("unpoisoned");
        let held = state.shelf_handle().expect("a fixture shelf");
        let shelf = held.read().expect("the fixture shelf reads");
        let open = shelf
            .read(&slug)
            .expect("the fixture Mishnah Berakhot opens");
        let segment = open.segments.first().expect("a first segment");
        (segment.id.to_string(), segment.text.clone())
    };
    let was: String = text.chars().take(4).collect();
    assert!(!was.is_empty(), "the fixture segment has words");

    let write = |name: &str, value: serde_json::Value| {
        std::fs::write(
            root.join(name),
            serde_json::to_string(&value).expect("json"),
        )
        .expect("a registry is written");
    };
    write(
        "witnesses.json",
        serde_json::json!({
            "version": "fake-witnesses-1",
            "source": "a fake witness register, for tests",
            "witnesses": [{
                "id": "fake-witness-a",
                "he_title": "עדות בדויה א",
                "kind": "manuscript",
                "units": [{ "at": at, "text": "FAKE-WITNESS-TEXT" }]
            }]
        }),
    );
    write(
        "variants.json",
        serde_json::json!({
            "version": "fake-variants-1",
            "source": "a fake variant sheet, for tests",
            "rows": [{
                "id": "fake-variant-1",
                "at": at,
                "from_char": 0,
                "to_char": was.chars().count(),
                "was": was,
                "reads": "FAKE-READING-A",
                "witnesses": ["fake-witness-a"],
                "source": "the fake sheet's first row"
            }]
        }),
    );
    write(
        "translations.json",
        serde_json::json!({
            "version": "fake-translations-1",
            "source": "a fake translation register, for tests",
            "languages": [
                { "code": "en", "name": "English" },
                { "code": "arc", "name": "Aramaic" }
            ],
            "translations": [{
                "id": "fake-translation-en",
                "language": "en",
                "he_title": "תרגום בדוי",
                "units": [{ "at": at, "text": "FAKE-TRANSLATION-TEXT" }]
            }]
        }),
    );

    let lanes = crate::commands::apparatus::lanes_at(shared.clone(), slug.clone(), at.clone())
        .expect("the two text lanes answer");
    match lanes.variants {
        girsa_app::lanes::VariantLane::Read { landed, stale, .. } => {
            assert_eq!(landed.len(), 1, "the variant lands on the fixture words");
            assert!(landed[0].variant.reads.contains("FAKE-READING"));
            assert!(stale.is_empty());
        }
        other => panic!("the variant lane was not read: {other:?}"),
    }
    assert!(
        lanes.notes.is_empty(),
        "there are no notes on the fixture place"
    );

    let classes = crate::commands::apparatus::witnesses_on(shared.clone(), slug.clone())
        .expect("the witness classes answer");
    match classes {
        girsa_app::lanes::Loaded::Read { held, .. } => {
            assert_eq!(held.len(), 1);
            assert_eq!(held[0].class, "fake-witness-a");
        }
        other => panic!("the witness register was not read: {other:?}"),
    }

    let reading = crate::commands::apparatus::in_witness(
        shared.clone(),
        slug.clone(),
        "fake-witness-a".to_string(),
        at.clone(),
    )
    .expect("a witness reads at a place");
    match reading {
        girsa_app::lanes::Loaded::Read { held, .. } => match held {
            girsa_corpus::witness::Answer::Told { seen, .. } => {
                assert_eq!(seen.len(), 1);
                assert_eq!(seen[0].text, "FAKE-WITNESS-TEXT");
            }
            other => panic!("the witness did not speak here: {other:?}"),
        },
        other => panic!("the witness register was not read: {other:?}"),
    }

    let translations = crate::commands::apparatus::translations_on(shared.clone(), slug.clone())
        .expect("the translation classes answer");
    match translations {
        girsa_app::lanes::Loaded::Read { held, .. } => {
            assert_eq!(held.len(), 1);
            assert_eq!(held[0].language, "en");
        }
        other => panic!("the translation register was not read: {other:?}"),
    }

    let choices = crate::commands::apparatus::language_choices(shared.clone())
        .expect("the language choices answer");
    match choices {
        girsa_app::lanes::Loaded::Read { held, .. } => {
            assert_eq!(held.len(), 2);
            assert!(held.iter().all(|choice| !choice.chosen));
        }
        other => panic!("the language choices were not read: {other:?}"),
    }

    assert!(
        !crate::commands::apparatus::translation_languages(shared.clone())
            .expect("translation settings answer")
            .side_by_side,
        "side by side starts off"
    );
    assert!(
        crate::commands::apparatus::set_side_by_side(shared.clone(), true)
            .expect("side by side turns on")
            .side_by_side
    );
    assert_eq!(
        crate::commands::apparatus::add_language(shared.clone(), "en".to_string())
            .expect("English can be added")
            .chosen,
        vec!["en".to_string()]
    );

    let beside = crate::commands::apparatus::beside(shared.clone(), slug.clone(), at.clone())
        .expect("beside answers");
    match beside {
        girsa_app::lanes::Loaded::Read { held, .. } => match &held[0] {
            girsa_app::lanes::LanguageRow::Told { said, .. } => {
                assert_eq!(said[0].text, "FAKE-TRANSLATION-TEXT");
            }
            other => panic!("English was not told at the place: {other:?}"),
        },
        other => panic!("the translation register was not read: {other:?}"),
    }

    assert_eq!(
        crate::commands::apparatus::hide_language(shared.clone(), "en".to_string())
            .expect("English can be hidden")
            .hidden,
        vec!["en".to_string()]
    );
    assert!(
        crate::commands::apparatus::unhide_language(shared.clone(), "en".to_string())
            .expect("English can be brought back")
            .hidden
            .is_empty()
    );
    assert!(
        crate::commands::apparatus::remove_language(shared.clone(), "en".to_string())
            .expect("English can be removed")
            .chosen
            .is_empty()
    );

    for name in ["witnesses.json", "variants.json", "translations.json"] {
        let _ = std::fs::remove_file(root.join(name));
    }
}

#[test]
fn shelf_series_answers_the_suggestions_and_a_shelf_is_still_required() {
    use tauri::Manager;

    // No shelf: the refusal is the ordinary one, not an empty list that looks
    // like a shelf with no series.
    let without = app(no_shelf(Some("no seforim yet")));
    let said = crate::commands::shelf::shelf_series(without.state::<Shared>().clone())
        .refused("shelf_series answered without a shelf");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoShelf));

    // On the fixture shelf the answer is a JSON array, and every suggestion it
    // makes has at least two members with a slug and a volume.
    let (built, _) = fixture_app("shelf-series", false);
    let series = crate::commands::shelf::shelf_series(built.state::<Shared>().clone())
        .expect("a shelf answers its series suggestions");
    let json = serde_json::to_value(&series).expect("the suggestions serialize");
    let rows = json.as_array().expect("an array");
    for row in rows {
        assert!(
            row["title"].as_str().is_some_and(|title| !title.is_empty()),
            "{row}"
        );
        let members = row["members"].as_array().expect("members");
        assert!(
            members.len() >= 2,
            "a series is at least two volumes: {row}"
        );
        assert!(
            row["key"].as_str().is_some_and(|key| !key.is_empty()),
            "{row}"
        );
        for member in members {
            assert!(
                member["slug"].as_str().is_some_and(|slug| !slug.is_empty()),
                "{row}"
            );
            assert!(
                member["volume"].as_str().is_some_and(|v| !v.is_empty()),
                "{row}"
            );
        }
    }
}

/// G9: the OCR queue's three commands on the fixture shelf.
///
/// The fixture has no scan of the reader's own, so `scan_queue` is an empty
/// queue rather than a refusal — the panel's empty state is a real answer. A
/// pause is written to the personal layer and read back, a non-scan slug is
/// refused by name, and a scan queue row would carry the title's language.
#[test]
fn the_ocr_queue_answers_empty_pauses_and_refuses_a_sefer_that_is_not_a_scan() {
    use tauri::Manager;

    let (built, personal) = fixture_app("ocr-queue", false);
    let shared = built.state::<Shared>().clone();

    let view = crate::commands::scans::scan_queue(shared.clone()).expect("an empty queue answers");
    assert!(
        view.rows.is_empty(),
        "the fixture has no scan of the reader's own"
    );
    assert!(!view.paused, "a fresh queue is not paused");

    let paused =
        crate::commands::scans::scan_queue_pause(shared.clone(), true).expect("a pause saves");
    assert!(paused.paused);
    let (on_disk, trouble) = girsa_app::ocrqueue::OcrQueue::load(&personal);
    assert!(trouble.is_none());
    assert!(
        on_disk.paused,
        "the pause is in the personal layer, not only in memory"
    );

    // A sefer that is a text work is not a scan, and asking for it by name is a
    // refusal rather than a row that pretends to be readable.
    let text = "bavli/berakhot";
    let said = crate::commands::scans::scan_queue_prioritise(shared.clone(), text.to_string())
        .err()
        .expect("a text sefer is not a scan");
    assert_eq!(
        refusal(&said),
        Some(girsa_app::trouble::Code::NoSuch),
        "the refusal does not name what went wrong: {said}"
    );

    let resumed = crate::commands::scans::scan_queue_pause(shared, false).expect("a resume saves");
    assert!(!resumed.paused);
}

#[test]
fn the_plugin_runner_runs_a_wasm_handler_and_the_store_install_is_on_the_surface() {
    use std::io::{Cursor, Write};
    use tauri::Manager;

    #[allow(clippy::type_complexity)]
    let _install: fn(
        tauri::State<'_, Shared>,
        String,
        String,
    ) -> Result<Vec<girsa_plugin::Installed>, String> =
        crate::commands::plugins::plugin_store_install;

    // A one-function module: `(memory (export "memory") 1)`
    // `(func (export "run") (result i32) i32.const 0)`.
    let wasm: &[u8] = &[
        0, 97, 115, 109, 1, 0, 0, 0, 1, 5, 1, 96, 0, 1, 127, 3, 2, 1, 0, 5, 3, 1, 0, 1, 7, 16, 2,
        6, 109, 101, 109, 111, 114, 121, 2, 0, 3, 114, 117, 110, 0, 0, 10, 6, 1, 4, 0, 65, 0, 11,
    ];
    let personal =
        std::env::temp_dir().join(format!("girsa-shell-plugin-run-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&personal);
    std::fs::create_dir_all(&personal).expect("temp personal");
    let manifest = r#"{
        "schemaVersion": 1,
        "id": "org.example.runner",
        "name": "Runner",
        "version": "1.0.0",
        "minAppVersion": "0.1.0",
        "contributes": {
            "commands": [
                { "name": "noop", "title": "No-op", "handler": "run", "module": "run.wasm" }
            ]
        }
    }"#;
    let mut bytes = Cursor::new(Vec::new());
    {
        let mut writer = zip::ZipWriter::new(&mut bytes);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        writer
            .start_file("manifest.json", options)
            .expect("manifest");
        writer
            .write_all(manifest.as_bytes())
            .expect("manifest write");
        writer.start_file("run.wasm", options).expect("wasm");
        writer.write_all(wasm).expect("wasm write");
        writer.finish().expect("zip");
    }
    let package = personal.join("runner.girsa-plugin");
    std::fs::write(&package, bytes.into_inner()).expect("package file");

    let mut state = no_shelf(None);
    state.personal = personal.clone();
    let app = app(state);
    let shared = app.state::<Shared>();

    crate::commands::plugins::plugin_install(shared.clone(), package.display().to_string())
        .expect("installs");
    let outcome = crate::commands::plugins::plugin_run(
        shared.clone(),
        "org.example.runner".to_string(),
        "noop".to_string(),
        None,
    )
    .expect("runs");
    assert_eq!(outcome.status, 0);
    assert!(outcome.output.is_empty());

    crate::commands::plugins::plugin_set_enabled(
        shared.clone(),
        "org.example.runner".to_string(),
        false,
    )
    .expect("disables");
    assert!(crate::commands::plugins::plugin_run(
        shared.clone(),
        "org.example.runner".to_string(),
        "noop".to_string(),
        None,
    )
    .is_err());
    let _ = std::fs::remove_dir_all(&personal);
}

#[test]
fn the_measure_command_answers_both_readings_and_refuses_a_measure_it_does_not_know() {
    // G7 in the shell: the window asks for the table, and for one quantity
    // under both published readings. The converter never chooses a posek for
    // the reader and every answer carries the sentence that says so.
    let table = crate::commands::measure::measure_units();
    assert!(table.iter().any(|unit| unit.key == "amah"));
    assert!(table.iter().any(|unit| unit.key == "reviit"));

    let answer =
        crate::commands::measure::measure_convert(1.0, "amah".to_string(), Some("cm".to_string()))
            .expect("a conversion");
    assert!(answer.caveat.contains("not a pesak"), "{}", answer.caveat);
    assert_eq!(answer.readings.len(), 2, "both readings, never one");
    assert_eq!(answer.readings[0].called, "R. Chaim Naeh");
    assert_eq!(answer.readings[0].converted[0].amount, 48.0);
    assert_eq!(answer.readings[1].called, "Chazon Ish");
    assert_eq!(answer.readings[1].converted[0].amount, 57.6);

    // An empty target is no target: every measure of the kind is listed.
    let all =
        crate::commands::measure::measure_convert(1.0, "amah".to_string(), Some(String::new()))
            .expect("a conversion with no target");
    assert!(all
        .readings
        .iter()
        .all(|row| row.converted.iter().any(|unit| unit.unit == "etzba")));

    let refused = crate::commands::measure::measure_convert(1.0, "parsec".to_string(), None)
        .expect_err("an unknown measure is refused");
    assert_eq!(refusal(&refused), Some(girsa_app::trouble::Code::NoSuch));
}
