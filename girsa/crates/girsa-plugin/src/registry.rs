//! The reader's installed plugins: where a package lands, whether it is on, the
//! lifecycle events, and the private key-value store each plugin may keep.
//!
//! Everything lives under `personal/plugins/`, in the reader's own layer and
//! never under the corpus: the corpus is re-downloadable and a plugin's storage
//! is not. A plugin is one folder named by its id, with its files at the root,
//! and `state.json` beside them holds the on/off switch. Removing a plugin
//! removes its folder and its data.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::manifest::{check_id, parse, Manifest};
use crate::package::{Package, PackageError};

/// The most keys one plugin's store may hold.
pub const MAX_KEYS: usize = 1000;
/// The largest value one key may hold.
pub const MAX_VALUE_BYTES: usize = 64 * 1024;
/// The largest a key may be.
pub const MAX_KEY_CHARS: usize = 128;

#[derive(Debug, thiserror::Error)]
pub enum PluginError {
    #[error("the plugin files could not be read: {0}")]
    Io(String),
    #[error("the plugin was refused: {0}")]
    Refused(String),
    #[error("no plugin called '{0}' is installed")]
    NotFound(String),
    #[error("the package was refused: {0}")]
    Package(#[from] PackageError),
}

/// One installed plugin, as the window lists it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Installed {
    pub manifest: Manifest,
    pub enabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EventKind {
    Install,
    Enable,
    Disable,
    Remove,
}

/// One line of `plugins/events.jsonl`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LifecycleEvent {
    pub event: EventKind,
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    pub at: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct State {
    #[serde(default)]
    enabled: BTreeMap<String, bool>,
}

/// The plugins folder under one personal root.
#[derive(Debug, Clone)]
pub struct Registry {
    root: PathBuf,
}

impl Registry {
    /// `personal` is the reader's own layer, the same root notes and
    /// corrections use.
    pub fn new(personal: impl Into<PathBuf>) -> Self {
        Self {
            root: personal.into().join("plugins"),
        }
    }

    /// Where installed plugins live, for tests and for the panel's own words.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// A file inside one installed plugin, after checking both the id and the
    /// relative path. Installed packages were checked when they were opened,
    /// and this checks again for a path built or changed later.
    pub fn plugin_file(&self, id: &str, relative: &str) -> Result<PathBuf, PluginError> {
        let dir = self.plugin_dir(id)?;
        crate::manifest::check_relative_path("plugin file", relative)
            .map_err(|e| PluginError::Refused(e.said))?;
        Ok(dir.join(relative))
    }

    fn plugin_dir(&self, id: &str) -> Result<PathBuf, PluginError> {
        check_id(id).map_err(|e| PluginError::Refused(e.said))?;
        Ok(self.root.join(id))
    }

    fn kv_path(&self, id: &str) -> Result<PathBuf, PluginError> {
        check_id(id).map_err(|e| PluginError::Refused(e.said))?;
        Ok(self.root.join("kv").join(format!("{id}.json")))
    }

    fn state_path(&self) -> PathBuf {
        self.root.join("state.json")
    }

    fn read_state(&self) -> State {
        std::fs::read_to_string(self.state_path())
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    fn write_state(&self, state: &State) -> Result<(), PluginError> {
        std::fs::create_dir_all(&self.root).map_err(io(&self.root))?;
        let text =
            serde_json::to_string_pretty(state).map_err(|e| PluginError::Refused(e.to_string()))?;
        std::fs::write(self.state_path(), format!("{text}\n")).map_err(io(&self.state_path()))
    }

    /// Record one lifecycle event.
    fn record(&self, event: EventKind, id: &str, version: Option<&str>) -> Result<(), PluginError> {
        std::fs::create_dir_all(&self.root).map_err(io(&self.root))?;
        let at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let line = serde_json::to_string(&LifecycleEvent {
            event,
            id: id.to_string(),
            version: version.map(str::to_string),
            at,
        })
        .map_err(|e| PluginError::Refused(e.to_string()))?;
        let path = self.root.join("events.jsonl");
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(io(&path))?;
        use std::io::Write;
        writeln!(file, "{line}").map_err(io(&path))
    }

    /// Every lifecycle event so far, oldest first. A malformed line is skipped
    /// rather than losing the rest of the log.
    pub fn events(&self) -> Vec<LifecycleEvent> {
        std::fs::read_to_string(self.root.join("events.jsonl"))
            .map(|text| {
                text.lines()
                    .filter_map(|line| serde_json::from_str(line).ok())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Every installed plugin, sorted by id.
    pub fn list(&self) -> Result<Vec<Installed>, PluginError> {
        let state = self.read_state();
        let entries = match std::fs::read_dir(&self.root) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(io(&self.root)(e)),
        };
        let mut plugins = Vec::new();
        for entry in entries {
            let entry = entry.map_err(io(&self.root))?;
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || name == "kv" || !entry.path().is_dir() {
                continue;
            }
            let manifest_path = entry.path().join(crate::manifest::MANIFEST_FILE);
            let Ok(text) = std::fs::read_to_string(manifest_path) else {
                continue;
            };
            let Ok(manifest) = parse(&text) else {
                continue;
            };
            let enabled = state.enabled.get(&manifest.id).copied().unwrap_or(false);
            plugins.push(Installed { manifest, enabled });
        }
        plugins.sort_by(|a, b| a.manifest.id.cmp(&b.manifest.id));
        Ok(plugins)
    }

    /// One installed plugin.
    pub fn get(&self, id: &str) -> Result<Installed, PluginError> {
        self.list()?
            .into_iter()
            .find(|p| p.manifest.id == id)
            .ok_or_else(|| PluginError::NotFound(id.to_string()))
    }

    /// Install a package from a file, replacing an older copy of the same id.
    /// The plugin's private storage survives an update.
    pub fn install(&self, package: &Path, running: &str) -> Result<Installed, PluginError> {
        self.install_package(Package::open(package)?, running)
    }

    /// Install a package that has already been read and checked in memory.
    /// Nothing is written until the whole package has been verified, so a
    /// downloaded release that fails its checks never reaches the disk.
    pub fn install_package(
        &self,
        opened: Package,
        running: &str,
    ) -> Result<Installed, PluginError> {
        let manifest = opened.manifest.clone();
        if !manifest.compatible_with(running) {
            return Err(PluginError::Refused(format!(
                "'{}' needs Girsa {} or newer",
                manifest.id, manifest.min_app_version
            )));
        }
        let target = self.plugin_dir(&manifest.id)?;
        std::fs::create_dir_all(&self.root).map_err(io(&self.root))?;
        let stage = self.root.join(format!(".staging-{}", manifest.id));
        if stage.exists() {
            std::fs::remove_dir_all(&stage).map_err(io(&stage))?;
        }
        std::fs::create_dir_all(&stage).map_err(io(&stage))?;
        let staged_manifest = serde_json::to_vec_pretty(&manifest)
            .map_err(|e| PluginError::Refused(e.to_string()))?;
        std::fs::write(stage.join(crate::manifest::MANIFEST_FILE), staged_manifest)
            .map_err(io(&stage))?;
        for (name, body) in opened.files() {
            let path = stage.join(name);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(io(parent))?;
            }
            std::fs::write(&path, body).map_err(io(&path))?;
        }
        if target.exists() {
            std::fs::remove_dir_all(&target).map_err(io(&target))?;
        }
        std::fs::rename(&stage, &target).map_err(io(&target))?;
        let mut state = self.read_state();
        state.enabled.insert(manifest.id.clone(), true);
        self.write_state(&state)?;
        self.record(EventKind::Install, &manifest.id, Some(&manifest.version))?;
        Ok(Installed {
            manifest,
            enabled: true,
        })
    }

    /// Turn an installed plugin on or off.
    pub fn set_enabled(&self, id: &str, enabled: bool) -> Result<Installed, PluginError> {
        let mut installed = self.get(id)?;
        let mut state = self.read_state();
        state.enabled.insert(id.to_string(), enabled);
        self.write_state(&state)?;
        self.record(
            if enabled {
                EventKind::Enable
            } else {
                EventKind::Disable
            },
            id,
            Some(&installed.manifest.version),
        )?;
        installed.enabled = enabled;
        Ok(installed)
    }

    /// Remove an installed plugin and its private storage.
    pub fn remove(&self, id: &str) -> Result<(), PluginError> {
        let dir = self.plugin_dir(id)?;
        if !dir.is_dir() {
            return Err(PluginError::NotFound(id.to_string()));
        }
        let version = self.get(id).ok().map(|p| p.manifest.version);
        std::fs::remove_dir_all(&dir).map_err(io(&dir))?;
        let kv = self.kv_path(id)?;
        if kv.exists() {
            std::fs::remove_file(&kv).map_err(io(&kv))?;
        }
        let mut state = self.read_state();
        state.enabled.remove(id);
        self.write_state(&state)?;
        self.record(EventKind::Remove, id, version.as_deref())?;
        Ok(())
    }

    // --- private key-value storage -----------------------------------------

    /// A key from one plugin's private store. Only the plugin itself reads it;
    /// the reader sees it as a plugin's own data, never as a shared channel.
    pub fn kv_get(&self, id: &str, key: &str) -> Result<Option<String>, PluginError> {
        self.storage_allowed(id)?;
        check_key(key)?;
        Ok(self.read_kv(id)?.remove(key))
    }

    /// Every key in one plugin's private store.
    pub fn kv_list(&self, id: &str) -> Result<BTreeMap<String, String>, PluginError> {
        self.storage_allowed(id)?;
        self.read_kv(id)
    }

    /// Write one key in a plugin's private store.
    pub fn kv_set(&self, id: &str, key: &str, value: &str) -> Result<(), PluginError> {
        self.storage_allowed(id)?;
        check_key(key)?;
        if value.len() > MAX_VALUE_BYTES {
            return Err(PluginError::Refused(format!(
                "a value may be at most {MAX_VALUE_BYTES} bytes"
            )));
        }
        let mut kv = self.read_kv(id)?;
        if !kv.contains_key(key) && kv.len() >= MAX_KEYS {
            return Err(PluginError::Refused(format!(
                "a plugin may keep at most {MAX_KEYS} keys"
            )));
        }
        kv.insert(key.to_string(), value.to_string());
        self.write_kv(id, &kv)
    }

    /// Remove one key from a plugin's private store.
    pub fn kv_remove(&self, id: &str, key: &str) -> Result<(), PluginError> {
        self.storage_allowed(id)?;
        check_key(key)?;
        let mut kv = self.read_kv(id)?;
        kv.remove(key);
        self.write_kv(id, &kv)
    }

    fn storage_allowed(&self, id: &str) -> Result<(), PluginError> {
        let installed = self.get(id)?;
        if !installed.manifest.permissions.storage {
            return Err(PluginError::Refused(format!(
                "'{id}' did not declare the storage permission"
            )));
        }
        Ok(())
    }

    fn read_kv(&self, id: &str) -> Result<BTreeMap<String, String>, PluginError> {
        let path = self.kv_path(id)?;
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
            Err(e) => return Err(io(&path)(e)),
        };
        Ok(serde_json::from_str(&text).unwrap_or_default())
    }

    fn write_kv(&self, id: &str, kv: &BTreeMap<String, String>) -> Result<(), PluginError> {
        let path = self.kv_path(id)?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(io(parent))?;
        }
        let text =
            serde_json::to_string_pretty(kv).map_err(|e| PluginError::Refused(e.to_string()))?;
        std::fs::write(&path, format!("{text}\n")).map_err(io(&path))
    }
}

fn check_key(key: &str) -> Result<(), PluginError> {
    if key.is_empty() || key.chars().count() > MAX_KEY_CHARS {
        return Err(PluginError::Refused(format!(
            "a key must be 1 to {MAX_KEY_CHARS} characters"
        )));
    }
    if key.chars().any(char::is_control) {
        return Err(PluginError::Refused(
            "a key must not control characters".to_string(),
        ));
    }
    Ok(())
}

fn io(path: &Path) -> impl FnOnce(std::io::Error) -> PluginError + '_ {
    let shown = path.display().to_string();
    move |e| PluginError::Io(format!("{shown}: {e}"))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use std::io::{Cursor, Write};

    fn temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("girsa-plugin-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn package_bytes(manifest: &str, extra: &[(&str, &[u8])]) -> Vec<u8> {
        let mut out = Cursor::new(Vec::new());
        {
            let mut writer = zip::ZipWriter::new(&mut out);
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);
            writer.start_file("manifest.json", options).unwrap();
            writer.write_all(manifest.as_bytes()).unwrap();
            for (name, body) in extra {
                writer.start_file(*name, options).unwrap();
                writer.write_all(body).unwrap();
            }
            writer.finish().unwrap();
        }
        out.into_inner()
    }

    fn manifest(storage: bool) -> String {
        format!(
            r#"{{
  "schemaVersion": 1,
  "id": "org.example.words",
  "name": "Daf words",
  "version": "1.0.0",
  "minAppVersion": "0.1.0",
  "permissions": {{ "storage": {storage} }},
  "contributes": {{ "toolTab": {{ "title": "Words", "entry": "index.js" }} }}
}}"#
        )
    }

    fn package_file(dir: &Path, manifest: &str) -> PathBuf {
        let path = dir.join("words.girsa-plugin");
        std::fs::write(
            &path,
            package_bytes(manifest, &[("index.js", b"export {};")]),
        )
        .unwrap();
        path
    }

    #[test]
    fn install_list_disable_remove_and_events() {
        let personal = temp_dir("lifecycle");
        let registry = Registry::new(&personal);
        let package = package_file(&personal, &manifest(true));
        let installed = registry.install(&package, "0.1.2").unwrap();
        assert!(installed.enabled);
        assert_eq!(registry.list().unwrap().len(), 1);
        assert!(personal
            .join("plugins/org.example.words/index.js")
            .is_file());

        let off = registry.set_enabled("org.example.words", false).unwrap();
        assert!(!off.enabled);
        assert!(!registry.get("org.example.words").unwrap().enabled);

        let kinds: Vec<EventKind> = registry.events().into_iter().map(|e| e.event).collect();
        assert_eq!(kinds, vec![EventKind::Install, EventKind::Disable]);

        registry.remove("org.example.words").unwrap();
        assert!(registry.list().unwrap().is_empty());
        assert!(!personal.join("plugins/org.example.words").exists());
        assert!(matches!(
            registry.remove("org.example.words"),
            Err(PluginError::NotFound(_))
        ));
        let _ = std::fs::remove_dir_all(&personal);
    }

    #[test]
    fn a_plugin_newer_than_girsa_is_refused() {
        let personal = temp_dir("version");
        let registry = Registry::new(&personal);
        let package = package_file(&personal, &manifest(true));
        let err = registry.install(&package, "0.0.9").unwrap_err();
        assert!(err.to_string().contains("needs Girsa"));
        assert!(registry.list().unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&personal);
    }

    #[test]
    fn private_storage_needs_the_permission() {
        let personal = temp_dir("kv");
        let registry = Registry::new(&personal);
        let refused = package_file(&personal, &manifest(false));
        registry.install(&refused, "0.1.2").unwrap();
        assert!(registry.kv_set("org.example.words", "k", "v").is_err());

        let allowed = package_file(&personal, &manifest(true));
        registry.install(&allowed, "0.1.2").unwrap();
        registry.kv_set("org.example.words", "k", "v").unwrap();
        assert_eq!(
            registry.kv_get("org.example.words", "k").unwrap(),
            Some("v".to_string())
        );
        assert_eq!(registry.kv_list("org.example.words").unwrap().len(), 1);
        registry.kv_remove("org.example.words", "k").unwrap();
        assert_eq!(registry.kv_get("org.example.words", "k").unwrap(), None);
        assert!(registry.kv_set("org.example.words", "", "v").is_err());
        let _ = std::fs::remove_dir_all(&personal);
    }

    #[test]
    fn an_update_keeps_the_plugins_data() {
        let personal = temp_dir("update");
        let registry = Registry::new(&personal);
        let package = package_file(&personal, &manifest(true));
        registry.install(&package, "0.1.2").unwrap();
        registry
            .kv_set("org.example.words", "saved", "yes")
            .unwrap();
        registry.install(&package, "0.1.2").unwrap();
        assert_eq!(
            registry.kv_get("org.example.words", "saved").unwrap(),
            Some("yes".to_string())
        );
        let _ = std::fs::remove_dir_all(&personal);
    }

    #[test]
    fn a_traversal_id_is_refused_before_it_touches_the_disk() {
        let personal = temp_dir("traversal");
        let registry = Registry::new(&personal);
        assert!(registry.remove("../outside").is_err());
        assert!(registry.kv_get("../../x", "k").is_err());
        let _ = std::fs::remove_dir_all(&personal);
    }
}
