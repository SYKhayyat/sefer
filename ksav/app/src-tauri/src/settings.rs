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
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use ksav_settings::{merge_changes, read_ksav_blob, Boot, ReaderSession, Rules, Snapshot};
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

/// A name beside `path` that is not already taken, so a second unreadable file
/// does not fail to move because the first one is still there.
///
/// `rename` will not replace an existing file on Windows, and the first
/// unreadable session was left at `session.json.unreadable`. A second boot with
/// a corrupt file therefore could not be moved aside at all, and the fresh
/// session written afterwards overwrote the only copy of the corrupt one.
fn aside_path(path: &Path) -> PathBuf {
    let plain = path.with_extension("json.unreadable");
    if !plain.exists() {
        return plain;
    }
    for n in 2..1000 {
        let candidate = path.with_extension(format!("json.unreadable.{n}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    path.with_extension(format!("json.unreadable.{}", std::process::id()))
}

/// Keep a copy of a session file that loaded only in part, and say where it
/// went. The original stays where it is so Girsa's workspace keeps being
/// saved to it.
fn keep_copy_aside(path: &Path, discarded: &[String]) -> String {
    let aside = aside_path(path);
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
    let aside = aside_path(path);
    let moved = std::fs::rename(path, &aside)
        .or_else(|_| std::fs::copy(path, &aside).and_then(|_| std::fs::remove_file(path)));
    let where_it_went = match moved {
        Ok(()) => format!("it is at {}", aside.display()),
        Err(e) => format!("it could not be moved aside either ({e})"),
    };
    format!(
        "your session file would not read ({because}) — {where_it_went}, and a fresh \
         workspace is being shown"
    )
}

/// One writer's own temporary name beside the session file.
///
/// It used to be one fixed `session.writing` for every window. Two windows
/// writing at the same moment wrote into the same temporary file and then raced
/// to rename it, so one could rename the other's half-written body into place,
/// or fail because the temporary file had already moved.
fn temp_path(path: &Path) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("session.json");
    path.with_file_name(format!(".{name}.{}.{n}.writing", std::process::id()))
}

/// Write beside and rename over, as every file this layer rewrites in place is.
fn write(path: &Path, body: &str) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let temp = temp_path(path);
    if let Err(e) = std::fs::write(&temp, body) {
        let _ = std::fs::remove_file(&temp);
        return Err(format!("{}: {e}", temp.display()));
    }
    if let Err(e) = std::fs::rename(&temp, path) {
        let _ = std::fs::remove_file(&temp);
        return Err(format!("{}: {e}", path.display()));
    }
    Ok(())
}

/// The session file as it stands right now, if it still reads.
fn reopen(path: &Path) -> Option<ReaderSession> {
    let body = std::fs::read_to_string(path).ok()?;
    ReaderSession::from_session_json(&body).ok()
}

/// Apply one window's change to the session file as it stands now.
///
/// `current` is the session this window loaded; the file is read again and only
/// the fields that differ between `current` and `next` are laid over it, so a
/// change another window saved in the meantime survives. Returns the session as
/// it was written and the snapshot the view should now show.
fn save_changed(
    path: &Path,
    current: &ReaderSession,
    next: Snapshot,
) -> Result<(ReaderSession, Snapshot), String> {
    let mut working = reopen(path).unwrap_or_else(|| current.clone());
    let merged = merge_changes(&current.snapshot(), &next, &working.snapshot());
    let canonical = working.apply(merged)?;
    let body = working.to_json()?;
    write(path, &body)?;
    Ok((working, canonical))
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
    // Another window may have saved since this one booted. Read the file again
    // and lay only this window's change over it; replacing the whole writer
    // block with the stale snapshot would undo the other window's change.
    let (working, canonical) = save_changed(&store.path, &store.session, next)?;
    store.session = working;
    Ok(Boot {
        settings: canonical,
        rules: Rules::default(),
        failure: None,
        imported: false,
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use ksav_settings::Theme;

    /// A clean directory of this test's own.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ksav-settings-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_second_unreadable_session_is_moved_aside_beside_the_first() {
        let dir = scratch("aside");
        let path = dir.join("session.json");
        let first = dir.join("session.json.unreadable");
        std::fs::write(&first, "first corrupt").unwrap();
        std::fs::write(&path, "second corrupt").unwrap();
        let said = keep_aside(&path, "not JSON");
        assert!(!path.exists(), "the corrupt file was moved away");
        assert_eq!(std::fs::read_to_string(&first).unwrap(), "first corrupt");
        let aside = along(&dir);
        assert_eq!(
            std::fs::read_to_string(&aside).unwrap(),
            "second corrupt",
            "the second copy is kept too: {said}"
        );
    }

    fn along(dir: &Path) -> PathBuf {
        std::fs::read_dir(dir)
            .unwrap()
            .filter_map(Result::ok)
            .map(|e| e.path())
            .find(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with("session.json.unreadable."))
            })
            .expect("a second aside name")
    }

    #[test]
    fn a_write_leaves_no_temporary_file_behind() {
        let dir = scratch("write");
        let path = dir.join("session.json");
        write(&path, "{}").unwrap();
        write(&path, r#"{"a": 1}"#).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), r#"{"a": 1}"#);
        let leftovers: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|e| e.path() != path)
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
    }

    #[test]
    fn two_windows_do_not_undo_each_others_changes() {
        let dir = scratch("windows");
        let path = dir.join("session.json");
        // Both windows boot from the same fresh session.
        let window_a = ReaderSession::fresh();
        let window_b = ReaderSession::fresh();
        // A changes the zoom...
        let mut a_wants = window_a.snapshot();
        a_wants.writer.zoom = 1.8;
        let (a_after, _) = save_changed(&path, &window_a, a_wants).unwrap();
        // ...and B, still holding the session it booted with, changes the theme.
        let mut b_wants = window_b.snapshot();
        b_wants.theme = Theme::Dark;
        let (_, canonical) = save_changed(&path, &window_b, b_wants).unwrap();
        assert_eq!(canonical.theme, Theme::Dark);
        assert_eq!(canonical.writer.zoom, 1.8, "A's zoom survives B's save");
        let on_disk = reopen(&path).unwrap().snapshot();
        assert_eq!(on_disk.writer.zoom, 1.8);
        assert_eq!(on_disk.theme, Theme::Dark);
        assert_eq!(a_after.snapshot().writer.zoom, 1.8);
    }
}
