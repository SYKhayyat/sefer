//! Plugins: what is installed, installing a package the reader chose, turning
//! one on or off, removing one, and the store when its button is pressed.
//!
//! Nothing here decides what a plugin may do; `girsa-plugin` owns the format,
//! the validation and the permission checks. The shell only hands it the
//! reader's personal layer and the running version.

use crate::{Shared, State};

service! {
    plugins_service, "plugins", "plugins",
    call: plugins,
    required { }
    optional { }
    order { }
}

pub(crate) fn plugins(
    shared: tauri::State<'_, Shared>,
) -> Result<Vec<girsa_plugin::Installed>, String> {
    let personal = personal(&shared)?;
    girsa_plugin::Registry::new(personal)
        .list()
        .map_err(refused)
}

service! {
    plugin_install_service, "plugin_install", "plugins",
    call: plugin_install,
    required { path: String }
    optional { }
    order { path }
}

/// Install a `.girsa-plugin` from a path the reader picked.
pub(crate) fn plugin_install(
    shared: tauri::State<'_, Shared>,
    path: String,
) -> Result<Vec<girsa_plugin::Installed>, String> {
    let personal = personal(&shared)?;
    let registry = girsa_plugin::Registry::new(personal);
    registry
        .install(std::path::Path::new(&path), env!("CARGO_PKG_VERSION"))
        .map_err(refused)?;
    registry.list().map_err(refused)
}

service! {
    plugin_set_enabled_service, "plugin_set_enabled", "plugins",
    call: plugin_set_enabled,
    required { id: String, enabled: bool }
    optional { }
    order { id, enabled }
}

pub(crate) fn plugin_set_enabled(
    shared: tauri::State<'_, Shared>,
    id: String,
    enabled: bool,
) -> Result<Vec<girsa_plugin::Installed>, String> {
    let personal = personal(&shared)?;
    let registry = girsa_plugin::Registry::new(personal);
    registry.set_enabled(&id, enabled).map_err(refused)?;
    registry.list().map_err(refused)
}

service! {
    plugin_remove_service, "plugin_remove", "plugins",
    call: plugin_remove,
    required { id: String }
    optional { }
    order { id }
}

pub(crate) fn plugin_remove(
    shared: tauri::State<'_, Shared>,
    id: String,
) -> Result<Vec<girsa_plugin::Installed>, String> {
    let personal = personal(&shared)?;
    let registry = girsa_plugin::Registry::new(personal);
    registry.remove(&id).map_err(refused)?;
    registry.list().map_err(refused)
}

service! {
    plugin_store_service, "plugin_store", "plugins",
    bare: plugin_store,
    required { }
    optional { }
    order { }
}

/// What the store button answers: this Girsa's version, so the panel can say
/// which releases fit it, and the catalogue itself.
#[derive(serde::Serialize)]
pub(crate) struct PluginStore {
    running: String,
    plugins: Vec<girsa_plugin::StorePlugin>,
}

/// Ask the store for its catalogue. Only ever reached from the store button:
/// no timer, no start-up check, no traffic a reader did not ask for.
pub(crate) fn plugin_store() -> Result<PluginStore, String> {
    let index = girsa_plugin::store::fetch().map_err(|e| {
        girsa_app::trouble::refuse(girsa_app::trouble::Code::Offline, e.to_string())
    })?;
    Ok(PluginStore {
        running: env!("CARGO_PKG_VERSION").to_string(),
        plugins: index.plugins,
    })
}

fn personal(shared: &tauri::State<'_, Shared>) -> Result<std::path::PathBuf, String> {
    let state = shared.lock().map_err(|_| State::poisoned())?;
    Ok(state.personal.clone())
}

fn refused(e: girsa_plugin::PluginError) -> String {
    let code = match e {
        girsa_plugin::PluginError::NotFound(_) => girsa_app::trouble::Code::NoSuch,
        girsa_plugin::PluginError::Package(_) | girsa_plugin::PluginError::Refused(_) => {
            girsa_app::trouble::Code::ReadOnly
        }
        girsa_plugin::PluginError::Io(_) => girsa_app::trouble::Code::WillNotOpen,
    };
    girsa_app::trouble::refuse(code, e.to_string())
}
