//! Page proof status for scans (I1).
//!
//! The reader's own record lives in `personal/proof-levels.json`, beside the
//! corrections. Nothing here decides what a proof level means — that is
//! `girsa_app::proof` — it only asks the held sefer how many pages it has and
//! forwards.

use crate::state::State;
use crate::Shared;
use girsa_app::view::ProofPage;

service! {
    proof_page_service, "proof_page", "proof",
    call: proof_page,
    required { slug: String, page: u32 }
    optional { }
    order { slug, page }
}

/// One page's proof level and the book's aggregate.
pub(crate) fn proof_page(
    shared: tauri::State<'_, Shared>,
    slug: String,
    page: u32,
) -> Result<ProofPage, String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    let sefer = state.held(&slug)?;
    let pages = girsa_app::scanning::pages_of(&sefer);
    girsa_app::proof::page(&state.proof_levels, &slug, page, pages).map_err(|e| e.to_string())
}

service! {
    set_proof_level_service, "set_proof_level", "proof",
    call: set_proof_level,
    required { slug: String, page: u32, level: u8 }
    optional { }
    order { slug, page, level }
}

/// Set or clear one page's proof level and hand back the page and aggregate.
pub(crate) fn set_proof_level(
    shared: tauri::State<'_, Shared>,
    slug: String,
    page: u32,
    level: u8,
) -> Result<ProofPage, String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    let sefer = state.held(&slug)?;
    let pages = girsa_app::scanning::pages_of(&sefer);
    let personal = state.personal.clone();
    girsa_app::proof::set_level(
        &mut state.proof_levels,
        &personal,
        &slug,
        page,
        level,
        pages,
    )
    .map_err(|e| e.to_string())
}
