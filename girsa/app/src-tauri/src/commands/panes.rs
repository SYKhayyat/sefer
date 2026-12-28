//! Panes and tabs — what is open, and how the window is arranged.
//!
//! Moved out of `lib.rs` whole (#68): the banner that introduced it there is this
//! file's title, and the text under it is unchanged. Nothing here decides
//! anything — see the note at the top of `lib.rs` for why that rule is not
//! negotiable.

use girsa_app::workspace::{Axis, PaneId};
use girsa_corpus::segment::SegmentId;
use serde::Serialize;

use crate::{Shared, State};

service! {
    open_tab_service, "open_tab", "panes",
    call: open_tab,
    required { slug: String }
    optional { again: bool }
    order { slug, again }
}

pub(crate) fn open_tab(
    shared: tauri::State<'_, Shared>,
    slug: String,
    again: Option<bool>,
) -> Result<PaneId, String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    // A sefer reopens at its declared start page (C12) if it has one, and
    // otherwise where it was left (BUILDER.md W9, per-sefer position memory).
    let at = girsa_app::starts::opening_at(
        &state.starts,
        state.session.where_i_was(&slug).cloned(),
        &slug,
    );
    // **Go to it if it is open**, rather than opening a second tab on one sefer
    // — `Workspace::open`, and the reason is in its doc comment. `again` is the
    // reader having asked for the other thing in so many words: see
    // `Workspace::open_again`.
    //
    // And where a tab is made, it opens with the mefarshim kept for the shelf
    // the sefer stands on (#44). Whether it does, and with which, is
    // `girsa_app::gedolah::open`'s to say.
    let State {
        shelf,
        session,
        kept,
        ..
    } = &mut *state;
    let shelf = match shelf.as_ref() {
        Some(shelf) => Some(shelf.read().map_err(|_| State::poisoned())?),
        None => None,
    };
    let pane = girsa_app::gedolah::open(
        &mut session.workspace,
        shelf.as_deref(),
        kept,
        &slug,
        at,
        again.unwrap_or(false),
    );
    drop(shelf);
    state.try_save()?;
    Ok(pane)
}

service! {
    start_page_service, "start_page", "panes",
    call: start_page,
    required { slug: String }
    optional { }
    order { slug }
}

/// The declared start page for a sefer, if the reader has set one (C12).
pub(crate) fn start_page(
    shared: tauri::State<'_, Shared>,
    slug: String,
) -> Result<Option<SegmentId>, String> {
    let state = shared.lock().map_err(|_| State::poisoned())?;
    let held = state.shelf_handle()?;
    let shelf = held.read().map_err(|_| State::poisoned())?;
    girsa_app::starts::start_of(&state.starts, &shelf, &slug).map_err(|e| e.to_string())
}

service! {
    set_start_page_service, "set_start_page", "panes",
    call: set_start_page,
    required { slug: String }
    optional { at: SegmentId }
    order { slug, at }
}

/// Set or clear a sefer's declared start page (C12). `None` returns it to the
/// last position the session remembers.
pub(crate) fn set_start_page(
    shared: tauri::State<'_, Shared>,
    slug: String,
    at: Option<SegmentId>,
) -> Result<Option<SegmentId>, String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    let personal = state.personal.clone();
    let held = state.shelf_handle()?;
    let shelf = held.read().map_err(|_| State::poisoned())?;
    girsa_app::starts::set_start(&shelf, &mut state.starts, &personal, &slug, at)
        .map_err(|e| e.to_string())
}

service! {
    keep_mefarshim_service, "keep_mefarshim", "panes",
    call: keep_mefarshim,
    required { shelf: String }
    optional { }
    order { shelf }
}

/// Keep the mefarshim open beside the sefer being read, for one of the shelves
/// it stands on (#44).
///
/// Which columns are mefarshim, whose they are, what is kept from a tab that
/// was already opened this way, and every refusal — nothing to keep, a shelf
/// this sefer is not on, a layer that will not take the write — are
/// `girsa_app::gedolah::keep`'s. The window reads the result off `state`.
pub(crate) fn keep_mefarshim(
    shared: tauri::State<'_, Shared>,
    shelf: String,
) -> Result<(), String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    let trouble = state.trouble();
    let State {
        shelf: held,
        session,
        kept,
        ..
    } = &mut *state;
    let held = held
        .as_ref()
        .ok_or(trouble)?
        .read()
        .map_err(|_| State::poisoned())?;
    girsa_app::gedolah::keep(&mut session.workspace, &held, kept, &shelf)?;
    drop(held);
    state.try_save()?;
    Ok(())
}

service! {
    forget_mefarshim_service, "forget_mefarshim", "panes",
    call: forget_mefarshim,
    required { shelf: String }
    optional { }
    order { shelf }
}

/// Stop keeping any mefarshim for a shelf. Answers whether it had any.
///
/// The columns that are open stay open: see `girsa_app::gedolah::forget`.
pub(crate) fn forget_mefarshim(
    shared: tauri::State<'_, Shared>,
    shelf: String,
) -> Result<bool, String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    let State {
        personal,
        session,
        kept,
        ..
    } = &mut *state;
    let had = girsa_app::gedolah::forget(&mut session.workspace, personal, kept, &shelf)?;
    state.try_save()?;
    Ok(had)
}

service! {
    mefarshim_choices_service, "mefarshim_choices", "panes",
    call: mefarshim_choices,
    required { }
    optional { }
    order { }
}

/// The commentary classes the shelf offers on the sefer being read, the
/// shelves it stands on, and every shelf that already keeps a set (#44).
///
/// `None` where no tab is open with a sefer to choose beside. What is in the
/// list, and which seforim each class has here, is `girsa_app::gedolah::available`'s
/// — the same answer `choose_mefarshim` accepts keys from — and the profiles
/// are `girsa_app::gedolah::kept_profiles`'s, so a shelf can be forgotten from
/// the chooser with no strip open on one of its seforim.
pub(crate) fn mefarshim_choices(
    shared: tauri::State<'_, Shared>,
) -> Result<Option<girsa_app::view::GedolahChoices>, String> {
    let state = shared.lock().map_err(|_| State::poisoned())?;
    let shelf = state.shelf()?;
    Ok(girsa_app::view::GedolahChoices::of(
        &state.session.workspace,
        &shelf,
        &state.kept,
    ))
}

service! {
    mefarshim_profiles_service, "mefarshim_profiles", "panes",
    call: mefarshim_profiles,
    required { }
    optional { }
    order { }
}

/// Every shelf that keeps commentary classes, with its title and what it keeps
/// (#44).
///
/// Askable with no sefer open: a shelf that keeps a set can be listed and
/// forgotten without a strip standing over one of its seforim.
pub(crate) fn mefarshim_profiles(
    shared: tauri::State<'_, Shared>,
) -> Result<Vec<girsa_app::gedolah::KeptProfile>, String> {
    let state = shared.lock().map_err(|_| State::poisoned())?;
    let shelf = state.shelf()?;
    Ok(girsa_app::gedolah::kept_profiles(&shelf, &state.kept))
}

service! {
    choose_mefarshim_service, "choose_mefarshim", "panes",
    call: choose_mefarshim,
    required { shelf: String, classes: Vec<String> }
    optional { }
    order { shelf, classes }
}

/// Keep a chosen set of commentary classes for a shelf, from the shelf's own
/// list rather than only from the columns open on this sefer (#44).
///
/// The keys are the classes `mefarshim_choices` offered here; every refusal —
/// no base to choose beside, a shelf this sefer does not stand on, a key the
/// shelf names nowhere, a layer that will not take the write — is
/// `girsa_app::gedolah::choose`'s, and nothing in memory moves when one is
/// raised.
pub(crate) fn choose_mefarshim(
    shared: tauri::State<'_, Shared>,
    shelf: String,
    classes: Vec<String>,
) -> Result<Vec<girsa_app::workspace::Class>, String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    let trouble = state.trouble();
    let State {
        shelf: held,
        session,
        kept,
        ..
    } = &mut *state;
    let held = held
        .as_ref()
        .ok_or(trouble)?
        .read()
        .map_err(|_| State::poisoned())?;
    let chosen = girsa_app::gedolah::choose(&mut session.workspace, &held, kept, &shelf, &classes)?;
    drop(held);
    state.try_save()?;
    Ok(chosen)
}

/// One sefer that is open, for the switcher.
///
/// **Both names, and the window chooses.** This row used to answer with one
/// `title`, picked here by `Language::title_of` — which made it the one row in
/// the tree that decided for itself which of a sefer's two names to print, and
/// `the_rules_this_repository_wrote_down` said so the day this command moved out
/// of `lib.rs` (it had been whitelisted there, per file, which is the cost of a
/// whitelist). `Card` and `mefarshim::Choice` carry both names for this reason:
/// `names.ts` is the one place in the window allowed to make the choice, and a
/// switcher row is in the window.
#[derive(Serialize)]
pub(crate) struct OpenSefer {
    slug: String,
    /// The sefer's own two names, or both empty when the shelf does not have it —
    /// then the window prints the slug, which is what it already knows.
    he_title: String,
    en_title: String,
    /// Whether it is the one being read right now.
    here: bool,
}

service! {
    open_set_service, "open_set", "panes",
    call: open_set,
    required { }
    optional { }
    order {  }
}

/// Every sefer that is open, most recently read first.
///
/// The open set is not the tab strip — see `girsa_app::workspace::Workspace`.
/// A tab holding a Gemara, its Rashi and its Tosafos is one entry in the strip
/// and three seforim that are open, and the strip cannot say so.
pub(crate) fn open_set(shared: tauri::State<'_, Shared>) -> Result<Vec<OpenSefer>, String> {
    let state = shared.lock().map_err(|_| State::poisoned())?;
    let here = state
        .session
        .workspace
        .active_tab()
        .and_then(|tab| tab.pane(tab.focused))
        .map(|pane| pane.slug.clone());
    let shelf = state.shelf().ok();
    Ok(state
        .session
        .workspace
        .open_set()
        .into_iter()
        .map(|slug| {
            let named = shelf.as_ref().and_then(|s| s.work(&slug));
            OpenSefer {
                he_title: named.map(|w| w.he_title.to_string()).unwrap_or_default(),
                en_title: named.map(|w| w.en_title.to_string()).unwrap_or_default(),
                here: here.as_deref() == Some(slug.as_str()),
                slug,
            }
        })
        .collect())
}

service! {
    split_service, "split", "panes",
    call: split,
    required { pane: PaneId, axis: String, slug: String, follow: bool }
    optional { }
    order { pane, axis, slug, follow }
}

pub(crate) fn split(
    shared: tauri::State<'_, Shared>,
    pane: PaneId,
    axis: String,
    slug: String,
    follow: bool,
) -> Result<Option<PaneId>, String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    let axis = if axis == "horizontal" {
        Axis::Horizontal
    } else {
        Axis::Vertical
    };
    let new = state.session.workspace.split(pane, axis, slug, follow);
    state.try_save()?;
    Ok(new)
}

service! {
    move_pane_service, "move_pane", "panes",
    call: move_pane,
    required { pane: PaneId }
    optional { into: usize }
    order { pane, into }
}

/// Move a pane into another tab (A12).
///
/// > *"make me be able to move from tab into another tab."*
///
/// `into` is a tab by index; `null` is a tab of its own. Answers whether
/// anything moved, so the window can tell *there was nowhere to go* from *it
/// went* — see `girsa_app::workspace::Workspace::move_pane`, which holds the
/// two refusals.
pub(crate) fn move_pane(
    shared: tauri::State<'_, Shared>,
    pane: PaneId,
    into: Option<usize>,
) -> Result<bool, String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    let moved = state.session.workspace.move_pane(pane, into);
    state.try_save()?;
    Ok(moved)
}

service! {
    close_pane_service, "close_pane", "panes",
    call: close_pane,
    required { pane: PaneId }
    optional { }
    order { pane }
}

pub(crate) fn close_pane(shared: tauri::State<'_, Shared>, pane: PaneId) -> Result<(), String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    state.session.workspace.close(pane);
    state.try_save()?;
    Ok(())
}

service! {
    close_tab_service, "close_tab", "panes",
    call: close_tab,
    required { index: usize }
    optional { }
    order { index }
}

/// Close a whole tab, from the tab strip, without opening it first (W40).
pub(crate) fn close_tab(shared: tauri::State<'_, Shared>, index: usize) -> Result<(), String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    state.session.workspace.close_tab(index);
    state.try_save()?;
    Ok(())
}

service! {
    focus_service, "focus", "panes",
    call: focus,
    required { pane: PaneId }
    optional { }
    order { pane }
}

pub(crate) fn focus(shared: tauri::State<'_, Shared>, pane: PaneId) -> Result<(), String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    state.session.workspace.focus(pane);
    state.try_save()?;
    Ok(())
}

service! {
    set_follows_service, "set_follows", "panes",
    call: set_follows,
    required { pane: PaneId }
    optional { leader: PaneId }
    order { pane, leader }
}

pub(crate) fn set_follows(
    shared: tauri::State<'_, Shared>,
    pane: PaneId,
    leader: Option<PaneId>,
) -> Result<(), String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    state.session.workspace.set_follows(pane, leader);
    state.try_save()?;
    Ok(())
}

service! {
    set_ratio_service, "set_ratio", "panes",
    call: set_ratio,
    required { split: usize, ratio: u16 }
    optional { }
    order { split, ratio }
}

pub(crate) fn set_ratio(
    shared: tauri::State<'_, Shared>,
    split: usize,
    ratio: u16,
) -> Result<(), String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    state.session.workspace.set_ratio(split, ratio);
    state.try_save()?;
    Ok(())
}

service! {
    turn_split_service, "turn_split", "panes",
    call: turn_split,
    required { split: usize }
    optional { }
    order { split }
}

/// Turn the split this pane stands in, side by side to stacked and back.
///
/// > *"Tabs should be splittable in any way and movable, like we want in
/// > ksav."*
///
/// Answers whether there was a split to turn, so the window can leave the
/// control off a pane standing alone rather than offering a gesture that does
/// nothing. See [`girsa_app::workspace::Workspace::turn_split`].
pub(crate) fn turn_split(shared: tauri::State<'_, Shared>, split: usize) -> Result<bool, String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    let turned = state.session.workspace.turn_split(split).is_some();
    state.try_save()?;
    Ok(turned)
}

service! {
    swap_split_service, "swap_split", "panes",
    call: swap_split,
    required { split: usize }
    optional { }
    order { split }
}

/// Swap the two halves of the split this pane stands in.
pub(crate) fn swap_split(shared: tauri::State<'_, Shared>, split: usize) -> Result<bool, String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    let swapped = state.session.workspace.swap_split(split);
    state.try_save()?;
    Ok(swapped)
}

service! {
    move_tab_service, "move_tab", "panes",
    call: move_tab,
    required { from: usize, to: usize }
    optional { }
    order { from, to }
}

/// Move a tab along the strip — the drag half of *movable*.
pub(crate) fn move_tab(
    shared: tauri::State<'_, Shared>,
    from: usize,
    to: usize,
) -> Result<bool, String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    let moved = state.session.workspace.move_tab(from, to);
    state.try_save()?;
    Ok(moved)
}

service! {
    set_pointing_service, "set_pointing", "panes",
    call: set_pointing,
    required { pointing: String }
    optional { }
    order { pointing }
}

pub(crate) fn set_pointing(
    shared: tauri::State<'_, Shared>,
    pointing: String,
) -> Result<(), String> {
    let Some(pointing) = girsa_app::session::Pointing::named(&pointing) else {
        // Refused by name rather than defaulted. A window that sent a spelling
        // this project does not write has a wiring bug, and silently drawing
        // the sefer with everything on is how it would never be found —
        // `girsa_search::chips::choose` says the same thing at more length.
        return Err(girsa_app::trouble::refuse(
            girsa_app::trouble::Code::NoSuch,
            format!("no such pointing: {pointing}"),
        ));
    };
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    state.session.pointing = pointing;
    state.try_save()?;
    Ok(())
}
