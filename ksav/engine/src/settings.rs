//! The writer's preferences, asked of the engine.
//!
//! One crate — `ksav-settings` — owns the schema, the defaults, the migrations
//! and the one clamp. This module is only the door to it over the engine's
//! service wire, so the three builds that speak that wire get the same rules:
//! the HTTP server answers `POST /settings`, the wasm module answers
//! `ksav_call("settings", …)`, and the desktop shell's `ksav_call` routes there
//! too. The shell's own `ksav_settings_boot` / `ksav_settings_save` commands
//! add the file store on top of the same crate.
//!
//! Nothing here touches the filesystem, so the wasm build can link it.

use serde_json::json;

use ksav_settings::{boot_from_blob, read_ribbon_file, Snapshot};

use crate::services::Reply;

/// One call on the settings service.
///
/// `op` is one of:
///
/// - `"boot"` — `{op, stored?: string | null}` → the boot snapshot, its rules
///   and a report if `stored` could not be read;
/// - `"save"` — `{op, settings}` → the same settings after the one clamp;
/// - `"ribbon"` — `{op, text}` → the ribbon made whole, or `null`.
pub fn request(body: &str) -> Reply {
    let value: serde_json::Value = match serde_json::from_str(body) {
        Ok(value) => value,
        Err(e) => return Reply::fail(format!("settings: the body is not JSON: {e}")),
    };
    let Some(object) = value.as_object() else {
        return Reply::fail("settings: the body is not an object");
    };
    let op = object
        .get("op")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("");
    match op {
        "boot" => {
            let stored = object.get("stored").and_then(serde_json::Value::as_str);
            Reply::ok(json!(boot_from_blob(stored)))
        }
        "save" => {
            let Some(settings) = object.get("settings") else {
                return Reply::fail("settings: no settings were sent");
            };
            match serde_json::from_value::<Snapshot>(settings.clone()) {
                Ok(mut snapshot) => {
                    snapshot.writer = snapshot.writer.sane();
                    Reply::ok(json!({ "settings": snapshot }))
                }
                Err(e) => Reply::fail(format!("settings: the settings would not read: {e}")),
            }
        }
        "ribbon" => {
            let text = object
                .get("text")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("");
            Reply::ok(json!({ "ribbon": read_ribbon_file(text) }))
        }
        other => Reply::fail(format!("settings: no such operation: {other}")),
    }
}
