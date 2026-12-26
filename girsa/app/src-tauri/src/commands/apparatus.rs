//! The three lanes beside the daf (#50): textual variants, witnesses and
//! translations.
//!
//! Every command here adapts what the window asked to one call on
//! [`girsa_app::lanes`], which holds the decisions: a variant is a candidate
//! reading and never applied, a witness is a class over anchored units, and a
//! language's side-by-side and hidden state is the reader's own setting in
//! `personal/languages.json`. Nothing here decides anything.

use girsa_app::lanes::{LanguageChoice, Languages, Loaded};
use girsa_corpus::segment::SegmentId;
use girsa_corpus::translation;
use girsa_corpus::witness;

use crate::{Shared, State};

fn parsed(at: &str) -> Result<SegmentId, String> {
    at.parse().map_err(|e| format!("{e}"))
}

fn corpus_root(state: &State) -> Result<std::path::PathBuf, String> {
    let held = state.shelf_handle()?;
    let shelf = held.read().map_err(|_| State::poisoned())?;
    Ok(shelf.root().to_path_buf())
}

service! {
    lanes_at_service, "lanes_at", "apparatus",
    call: lanes_at,
    required { slug: String, at: String }
    optional { }
    order { slug, at }
}

/// The textual-variant lane and the content-note lane at one place, kept apart.
pub(crate) fn lanes_at(
    shared: tauri::State<'_, Shared>,
    slug: String,
    at: String,
) -> Result<girsa_app::lanes::Lanes, String> {
    let id = parsed(&at)?;
    let state = shared.lock().map_err(|_| State::poisoned())?;
    let held = state.shelf_handle()?;
    let shelf = held.read().map_err(|_| State::poisoned())?;
    let open = shelf.read(&slug).map_err(|e| e.to_string())?;
    Ok(girsa_app::lanes::at(&shelf, &open, &id))
}

service! {
    witnesses_on_service, "witnesses_on", "apparatus",
    call: witnesses_on,
    required { slug: String }
    optional { }
    order { slug }
}

/// The manuscripts and printings that have units in this sefer.
pub(crate) fn witnesses_on(
    shared: tauri::State<'_, Shared>,
    slug: String,
) -> Result<Loaded<Vec<witness::Class>>, String> {
    let state = shared.lock().map_err(|_| State::poisoned())?;
    let root = corpus_root(&state)?;
    Ok(girsa_app::lanes::witnesses_on(&root, &slug))
}

service! {
    in_witness_service, "in_witness", "apparatus",
    call: in_witness,
    required { slug: String, witness: String, at: String }
    optional { }
    order { slug, witness, at }
}

/// What one witness reads at one place — "show me what this daf looks like in
/// witness X".
pub(crate) fn in_witness(
    shared: tauri::State<'_, Shared>,
    slug: String,
    witness: String,
    at: String,
) -> Result<Loaded<witness::Answer>, String> {
    let id = parsed(&at)?;
    let state = shared.lock().map_err(|_| State::poisoned())?;
    let held = state.shelf_handle()?;
    let shelf = held.read().map_err(|_| State::poisoned())?;
    let open = shelf.read(&slug).map_err(|e| e.to_string())?;
    let standing = open.standing(&id);
    Ok(girsa_app::lanes::in_witness(
        shelf.root(),
        &witness,
        &standing,
    ))
}

service! {
    translations_on_service, "translations_on", "apparatus",
    call: translations_on,
    required { slug: String }
    optional { }
    order { slug }
}

/// The translation classes that companion this sefer.
pub(crate) fn translations_on(
    shared: tauri::State<'_, Shared>,
    slug: String,
) -> Result<Loaded<Vec<translation::Class>>, String> {
    let state = shared.lock().map_err(|_| State::poisoned())?;
    let root = corpus_root(&state)?;
    Ok(girsa_app::lanes::translations_on(&root, &slug))
}

service! {
    language_choices_service, "language_choices", "apparatus",
    call: language_choices,
    required { }
    optional { }
    order { }
}

/// Every language the translations register names, with whether the reader has
/// added it and whether they have hidden it.
pub(crate) fn language_choices(
    shared: tauri::State<'_, Shared>,
) -> Result<Loaded<Vec<LanguageChoice>>, String> {
    let state = shared.lock().map_err(|_| State::poisoned())?;
    let root = corpus_root(&state)?;
    Ok(girsa_app::lanes::language_choices(&root, &state.languages))
}

service! {
    translation_languages_service, "translation_languages", "apparatus",
    call: translation_languages,
    required { }
    optional { }
    order { }
}

/// The reader's own translation settings: side-by-side, chosen and hidden.
pub(crate) fn translation_languages(shared: tauri::State<'_, Shared>) -> Result<Languages, String> {
    let state = shared.lock().map_err(|_| State::poisoned())?;
    Ok(state.languages.clone())
}

service! {
    set_side_by_side_service, "set_side_by_side", "apparatus",
    call: set_side_by_side,
    required { on: bool }
    optional { }
    order { on }
}

/// Turn the side-by-side rendering of chosen translation languages on or off.
pub(crate) fn set_side_by_side(
    shared: tauri::State<'_, Shared>,
    on: bool,
) -> Result<Languages, String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    let State {
        personal,
        languages,
        ..
    } = &mut *state;
    girsa_app::lanes::set_side_by_side(personal, languages, on)?;
    Ok(languages.clone())
}

service! {
    add_language_service, "add_language", "apparatus",
    call: add_language,
    required { code: String }
    optional { }
    order { code }
}

/// Add a translation language beside the text, in the reader's order.
pub(crate) fn add_language(
    shared: tauri::State<'_, Shared>,
    code: String,
) -> Result<Languages, String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    let root = corpus_root(&state)?;
    let State {
        personal,
        languages,
        ..
    } = &mut *state;
    girsa_app::lanes::add_language(&root, personal, languages, &code)?;
    Ok(languages.clone())
}

service! {
    remove_language_service, "remove_language", "apparatus",
    call: remove_language,
    required { code: String }
    optional { }
    order { code }
}

/// Take a translation language off the list beside the text.
pub(crate) fn remove_language(
    shared: tauri::State<'_, Shared>,
    code: String,
) -> Result<Languages, String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    let State {
        personal,
        languages,
        ..
    } = &mut *state;
    girsa_app::lanes::remove_language(personal, languages, &code)?;
    Ok(languages.clone())
}

service! {
    hide_language_service, "hide_language", "apparatus",
    call: hide_language,
    required { code: String }
    optional { }
    order { code }
}

/// Hide a translation language wherever it would show, keeping it chosen.
pub(crate) fn hide_language(
    shared: tauri::State<'_, Shared>,
    code: String,
) -> Result<Languages, String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    let root = corpus_root(&state)?;
    let State {
        personal,
        languages,
        ..
    } = &mut *state;
    girsa_app::lanes::hide_language(&root, personal, languages, &code)?;
    Ok(languages.clone())
}

service! {
    unhide_language_service, "unhide_language", "apparatus",
    call: unhide_language,
    required { code: String }
    optional { }
    order { code }
}

/// Bring a hidden translation language back.
pub(crate) fn unhide_language(
    shared: tauri::State<'_, Shared>,
    code: String,
) -> Result<Languages, String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    let State {
        personal,
        languages,
        ..
    } = &mut *state;
    girsa_app::lanes::unhide_language(personal, languages, &code)?;
    Ok(languages.clone())
}

service! {
    beside_service, "beside", "apparatus",
    call: beside,
    required { slug: String, at: String }
    optional { }
    order { slug, at }
}

/// What the reader's chosen languages say beside this place, in their order.
pub(crate) fn beside(
    shared: tauri::State<'_, Shared>,
    slug: String,
    at: String,
) -> Result<Loaded<Vec<girsa_app::lanes::LanguageRow>>, String> {
    let id = parsed(&at)?;
    let state = shared.lock().map_err(|_| State::poisoned())?;
    let held = state.shelf_handle()?;
    let shelf = held.read().map_err(|_| State::poisoned())?;
    let open = shelf.read(&slug).map_err(|e| e.to_string())?;
    let standing = open.standing(&id);
    Ok(girsa_app::lanes::beside(
        shelf.root(),
        &state.languages,
        &standing,
    ))
}
