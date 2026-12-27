//! The writer's preferences: the shell's half of the one session store.
//!
//! The schema, the defaults, the migrations and the clamp live in
//! `ksav-settings`, the same crate Girsa uses and the wasm build compiles. This
//! module owns only what a desktop shell has and a browser tab does not: the
//! file. It reads `session.json` from the application's data directory at
//! startup, keeps Girsa's fields in it untouched, and moves an unreadable file
//! aside before showing a fresh one — the contract `Session::load` states on
//! Girsa's side.
//!
//! Two commands reach the page before its application module runs:
//! [`ksav_settings_boot`] hands over the boot snapshot (and adopts an existing
//! `ksav.settings` `localStorage` blob once), and [`ksav_settings_save`] writes
//! a change through the one clamp and the atomic rename. An existing reader's
//! blob is read by the same `read_ksav_blob` the browser build calls through
//! wasm, so the effective values are the same in both.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ksav_settings::{read_ksav_blob, Boot, ReaderSession, Rules, Snapshot};
use tauri::Manager as _;

/// The open session file, and the notice from loading it if it would not read.
struct Store {
    path: PathBuf,
    session: ReaderSession,
    notice: Option<String>,
}

/// Held by the Tauri app for the life of the window.
#[derive(Default)]
pub struct SettingsHold(Mutex<Option<Store>>);

/// Load the session file and put the store where the commands can find it.
///
/// Called from `setup`, before the page has asked for anything.
pub fn install<R: tauri::Runtime>(app: &tauri::App<R>) {
    let data = app
        .path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."));
    let path = data.join("session.json");
    let (session, notice) = load(&path);
    if let Ok(mut hold) = app.state::<SettingsHold>().0.lock() {
        *hold = Some(Store {
            path,
            session,
            notice,
        });
    }
}

fn load(path: &Path) -> (ReaderSession, Option<String>) {
    match std::fs::read_to_string(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (ReaderSession::fresh(), None),
        Err(e) => {
            let said = keep_aside(path, &e.to_string());
            (ReaderSession::fresh(), Some(said))
        }
        Ok(body) => match ReaderSession::from_session_json(&body) {
            Ok(session) => {
                let notice = if session.discarded().is_empty() {
                    None
                } else {
                    Some(keep_copy_aside(path, session.discarded()))
                };
                (session, notice)
            }
            Err(e) => {
                let said = keep_aside(path, &e);
                (ReaderSession::fresh(), Some(said))
            }
        },
    }
}

/// Keep a copy of a session file that loaded only in part, and say where it
/// went. The original stays where it is so Girsa's workspace keeps being
/// saved to it.
fn keep_copy_aside(path: &Path, discarded: &[String]) -> String {
    let mut aside = path.with_extension("json.unreadable");
    let mut n = 1;
    while aside.exists() {
        n += 1;
        aside = path.with_extension(format!("json.unreadable.{n}"));
    }
    let where_it_went = match std::fs::copy(path, &aside) {
        Ok(_) => format!("a copy of the original is at {}", aside.display()),
        Err(e) => format!("the original could not be copied aside either ({e})"),
    };
    format!(
        "some Ksav settings in your session file would not read ({}) — the rest of the \
         session was kept, and {where_it_went}",
        discarded.join(", ")
    )
}

/// Move a file that would not read out of the way, and say where it went.
fn keep_aside(path: &Path, because: &str) -> String {
    let aside = path.with_extension("json.unreadable");
    let where_it_went = match std::fs::rename(path, &aside) {
        Ok(()) => format!("it is at {}", aside.display()),
        Err(e) => format!("it could not be moved aside either ({e})"),
    };
    format!(
        "your session file would not read ({because}) — {where_it_went}, and a fresh \
         workspace is being shown"
    )
}

/// Write beside and rename over, as every file this layer rewrites in place is.
fn write(path: &Path, body: &str) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let temp = path.with_extension("writing");
    std::fs::write(&temp, body).map_err(|e| format!("{}: {e}", temp.display()))?;
    std::fs::rename(&temp, path).map_err(|e| format!("{}: {e}", path.display()))
}

fn lock<'a>(
    state: &'a tauri::State<'_, SettingsHold>,
) -> Result<std::sync::MutexGuard<'a, Option<Store>>, String> {
    state
        .0
        .lock()
        .map_err(|_| "the settings store is unavailable".to_string())
}

/// The page's first call: the boot snapshot, its rules and what to report.
///
/// `legacy` is the reader's `ksav.settings` `localStorage` blob, if the page
/// still has one. A readable blob is migrated into the session file once and
/// `imported` says the old copy may be dropped; an unreadable one is reported
/// and left for the page to quarantine, never silently overwritten.
///
/// # Errors
///
/// If the store was never installed or its lock is poisoned.
#[tauri::command]
pub fn ksav_settings_boot(
    state: tauri::State<'_, SettingsHold>,
    legacy: Option<String>,
) -> Result<Boot, String> {
    let mut guard = lock(&state)?;
    let store = guard
        .as_mut()
        .ok_or_else(|| "the settings store is unavailable".to_string())?;
    if let Some(blob) = legacy {
        return Ok(match read_ksav_blob(&blob) {
            Ok(snapshot) => {
                let canonical = store.session.apply(snapshot)?;
                let body = store.session.to_json()?;
                match write(&store.path, &body) {
                    Ok(()) => Boot {
                        settings: canonical,
                        rules: Rules::default(),
                        failure: store.notice.take(),
                        imported: true,
                    },
                    Err(e) => Boot {
                        settings: canonical,
                        rules: Rules::default(),
                        failure: Some(format!(
                            "your preferences were read but could not be saved ({e}) — \
                             they will be asked for again next time"
                        )),
                        imported: false,
                    },
                }
            }
            Err(why) => Boot {
                settings: store.session.snapshot(),
                rules: Rules::default(),
                failure: Some(format!(
                    "your Ksav preferences would not read ({why}) — a fresh set is being shown"
                )),
                imported: false,
            },
        });
    }
    let failure = store.notice.take();
    Ok(Boot {
        settings: store.session.snapshot(),
        rules: Rules::default(),
        failure,
        imported: false,
    })
}

/// Write the page's settings into the one session file, clamped as they go.
///
/// Returns the settings as they were actually written, so the view can show a
/// value the clamp moved rather than keep the number it typed.
///
/// # Errors
///
/// If the settings are not a settings snapshot, the store is unavailable, or
/// the file cannot be written.
#[tauri::command]
pub fn ksav_settings_save(
    state: tauri::State<'_, SettingsHold>,
    settings: serde_json::Value,
) -> Result<Boot, String> {
    let next: Snapshot =
        serde_json::from_value(settings).map_err(|e| format!("settings would not read: {e}"))?;
    let mut guard = lock(&state)?;
    let store = guard
        .as_mut()
        .ok_or_else(|| "the settings store is unavailable".to_string())?;
    let canonical = store.session.apply(next)?;
    let body = store.session.to_json()?;
    write(&store.path, &body)?;
    Ok(Boot {
        settings: canonical,
        rules: Rules::default(),
        failure: None,
        imported: false,
    })
}
