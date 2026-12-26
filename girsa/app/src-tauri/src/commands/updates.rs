//! Whether there is a newer Girsa, the releases page, and the library refresh.
//!
//! Moved out of `lib.rs` whole (#68): the banner that introduced it there is this
//! file's title, and the text under it is unchanged. Nothing here decides
//! anything — see the note at the top of `lib.rs` for why that rule is not
//! negotiable.
//!
//! The two `library_*` commands are the window's way to the one library updater
//! (#21): `library_update` reads where the shelf stands between two libraries,
//! and `refresh_library` is the button that runs `tools/build-a-shelf.mjs
//! --refresh-otzaria` once. **Neither runs on its own** — spec.md §14 — and the
//! refresh is the only one of them that can touch the network, because it is
//! the only one called by a person's click.

use std::sync::atomic::Ordering;
use std::sync::Arc;

use girsa_app::library::{Plan, Refreshed, Standing};
use girsa_app::trouble::{refuse, Code};

use crate::{Shared, State};

service! {
    check_for_update_service, "check_for_update", "updates",
    call: check_for_update,
    required { }
    optional { }
    order {  }
}

pub(crate) fn check_for_update(
    shared: tauri::State<'_, Shared>,
) -> Result<girsa_app::newer::Newer, String> {
    // The function comes out of the state, not a URL out of the window: the
    // release endpoint is compiled in, and the only thing a test changes is
    // which function answers it — see `State::check_release`.
    let check = {
        let state = shared.lock().map_err(|_| State::poisoned())?;
        Arc::clone(&state.check_release)
    };
    check(env!("CARGO_PKG_VERSION"))
        .map_err(|e| girsa_app::trouble::refuse(girsa_app::trouble::Code::Offline, e.to_string()))
}

service! {
    open_releases_service, "open_releases", "updates",
    bare: open_releases,
    required { }
    optional { }
    order {  }
}

/// Open the releases page on the machine's own browser.
///
/// No argument, on purpose: [`girsa_app::newer::open_releases`] opens one
/// address, compiled in. A command that opened whatever URL it was handed is a
/// command that opens whatever a bug hands it.
pub(crate) fn open_releases() -> Result<(), String> {
    girsa_app::newer::open_releases()
        .map_err(|e| girsa_app::trouble::refuse(girsa_app::trouble::Code::Offline, e.to_string()))
}

service! {
    library_update_service, "library_update", "updates",
    call: library_update,
    required { }
    optional { }
    order {  }
}

/// Where the shelf stands between two libraries, and which step is unfinished.
///
/// Local only: it reads the markers `tools/build-a-shelf.mjs` wrote under the
/// corpus. A shelf that is mid-update reads like any other on screen, which is
/// what this is for.
pub(crate) fn library_update(shared: tauri::State<'_, Shared>) -> Result<Standing, String> {
    let corpus = {
        let state = shared.lock().map_err(|_| State::poisoned())?;
        let shelf = state.shelf()?;
        shelf.root().to_path_buf()
    };
    Ok(girsa_app::library::standing(&corpus))
}

/// Held for the length of one refresh and released when it drops, however it
/// ends. The same one claim on a long job [`State::working`] already carries.
struct Working(Arc<std::sync::atomic::AtomicBool>);

impl Drop for Working {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

service! {
    refresh_library_service, "refresh_library", "updates",
    call: refresh_library,
    required { }
    optional { }
    order {  }
}

/// Refresh the library: the button somebody presses.
///
/// The command is the shelf tool's, with `--refresh-otzaria` and the corpus and
/// the three folders beside it — it asks the release API once, compares the
/// release's provenance sha256 with the library's, downloads the whole archive
/// only while they differ, verifies it before and after it is unpacked, and
/// runs the steps. Nothing here keeps time or checks on start (spec.md §14).
///
/// The plan is built here and handed to [`State::refresh_runner`], so a test
/// presses this button without Node, a checkout or a network.
pub(crate) fn refresh_library(shared: tauri::State<'_, Shared>) -> Result<Refreshed, String> {
    let (corpus, personal, runner, working) = {
        let state = shared.lock().map_err(|_| State::poisoned())?;
        let corpus = state.shelf()?.root().to_path_buf();
        (
            corpus,
            state.personal.clone(),
            Arc::clone(&state.refresh_runner),
            Arc::clone(&state.working),
        )
    };
    // One long job at a time — the lane's and this one share the claim. `swap`
    // and not a read-then-write: two clicks arriving together must not both
    // read false.
    if working.swap(true, Ordering::SeqCst) {
        return Err(refuse(
            Code::AlreadyWorking,
            "a long job is already running — wait for it to finish",
        ));
    }
    let _holding = Working(working);
    let plan: Plan = girsa_app::library::plan_for(&corpus, &personal)
        .map_err(|why| refuse(Code::NoUpdater, why))?;
    runner(&plan).map_err(|why| refuse(Code::NoUpdater, why))
}
