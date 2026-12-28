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
    plugins: Vec<StorePluginRow>,
}

/// One store plugin with the release this Girsa can actually install beside it.
///
/// The window used to carry the version comparison in TypeScript, while
/// `girsa_plugin::store::compatible_release` already answered the same question.
/// Two rules for *which release fits this build* is one rule too many.
#[derive(serde::Serialize)]
pub(crate) struct StorePluginRow {
    #[serde(flatten)]
    plugin: girsa_plugin::StorePlugin,
    /// `null` when no release's `minAppVersion` is no newer than `running`.
    compatible: Option<girsa_plugin::store::Release>,
}

/// Ask the store for its catalogue. Only ever reached from the store button:
/// no timer, no start-up check, no traffic a reader did not ask for.
pub(crate) fn plugin_store() -> Result<PluginStore, String> {
    let index = girsa_plugin::store::fetch().map_err(|e| {
        girsa_app::trouble::refuse(girsa_app::trouble::Code::Offline, e.to_string())
    })?;
    let running = env!("CARGO_PKG_VERSION");
    let plugins = index
        .plugins
        .into_iter()
        .map(|plugin| {
            let compatible = girsa_plugin::store::compatible_release(&plugin, running).cloned();
            StorePluginRow { plugin, compatible }
        })
        .collect();
    Ok(PluginStore {
        running: running.to_string(),
        plugins,
    })
}

service! {
    plugin_run_service, "plugin_run", "plugins",
    call: plugin_run,
    required { id: String, command: String }
    optional { args: String }
    order { id, command, args }
}

/// Run one contributed command in the sandboxed WebAssembly runner.
pub(crate) fn plugin_run(
    shared: tauri::State<'_, Shared>,
    id: String,
    command: String,
    args: Option<String>,
) -> Result<girsa_plugin::RunOutcome, String> {
    let _ = args;
    let personal = personal(&shared)?;
    girsa_plugin::runner::run_command(&girsa_plugin::Registry::new(personal), &id, &command, None)
        .map_err(run_refused)
}

service! {
    plugin_store_install_service, "plugin_store_install", "plugins",
    call: plugin_store_install,
    required { id: String, version: String }
    optional { }
    order { id, version }
}

/// Download one store release, check its checksum, package, id, version and
/// compatibility in memory, and only then install it.
pub(crate) fn plugin_store_install(
    shared: tauri::State<'_, Shared>,
    id: String,
    version: String,
) -> Result<Vec<girsa_plugin::Installed>, String> {
    let running = env!("CARGO_PKG_VERSION");
    let index = girsa_plugin::store::fetch().map_err(store_refused)?;
    let plugin = index.plugins.iter().find(|p| p.id == id).ok_or_else(|| {
        girsa_app::trouble::refuse(
            girsa_app::trouble::Code::NoSuch,
            format!("the store has no plugin '{id}'"),
        )
    })?;
    let release = plugin
        .releases
        .iter()
        .find(|r| r.version == version)
        .ok_or_else(|| {
            girsa_app::trouble::refuse(
                girsa_app::trouble::Code::NoSuch,
                format!("plugin '{id}' has no release {version}"),
            )
        })?;
    let bytes = girsa_plugin::store::download(release, &plugin.id).map_err(store_refused)?;
    let package = girsa_plugin::store::verify_download(plugin, release, &bytes, running)
        .map_err(store_refused)?;
    let personal = personal(&shared)?;
    let registry = girsa_plugin::Registry::new(personal);
    registry
        .install_package(package, running)
        .map_err(refused)?;
    registry.list().map_err(refused)
}

fn store_refused(e: girsa_plugin::StoreError) -> String {
    let code = match e {
        girsa_plugin::StoreError::Unreachable(_) => girsa_app::trouble::Code::Offline,
        girsa_plugin::StoreError::Unreadable(_) | girsa_plugin::StoreError::Refused(_) => {
            girsa_app::trouble::Code::ReadOnly
        }
    };
    girsa_app::trouble::refuse(code, e.to_string())
}

fn run_refused(e: girsa_plugin::RunError) -> String {
    let code = match e {
        girsa_plugin::RunError::NoSuchCommand(_, _) => girsa_app::trouble::Code::NoSuch,
        girsa_plugin::RunError::Plugin(girsa_plugin::PluginError::NotFound(_)) => {
            girsa_app::trouble::Code::NoSuch
        }
        _ => girsa_app::trouble::Code::ReadOnly,
    };
    girsa_app::trouble::refuse(code, e.to_string())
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
