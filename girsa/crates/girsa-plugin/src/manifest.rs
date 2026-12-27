//! The manifest inside a `.girsa-plugin`: who the plugin is, what it asks for,
//! and what it adds to the window.
//!
//! The format is Girsa's own, read as prior art from Otzaria's plugin SDK and
//! copied from neither. A plugin is a zip whose root holds `manifest.json`
//! beside its module. Every field that grants anything — a bridge command, a
//! network host, private storage — is declared here and denied when absent, so
//! an installed plugin with no `permissions` object can ask the shell for
//! nothing.

use serde::{Deserialize, Serialize};

/// The only manifest schema this build understands.
pub const SCHEMA_VERSION: u32 = 1;

/// The root file every plugin package carries.
pub const MANIFEST_FILE: &str = "manifest.json";

/// The largest manifest read, so a malformed zip cannot make the shell allocate
/// without a bound.
pub const MANIFEST_LIMIT: u64 = 256 * 1024;

/// One plugin, as its author wrote it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Manifest {
    #[serde(default = "one")]
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub version: String,
    pub min_app_version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub permissions: Permissions,
    #[serde(default)]
    pub contributes: Contributes,
}

fn one() -> u32 {
    1
}

/// Everything a plugin may ask the shell for. Absent means none of it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Permissions {
    /// Bridge commands (`girsa_call` names) the plugin may invoke.
    #[serde(default)]
    pub commands: Vec<String>,
    /// Private key-value storage under the reader's personal layer.
    #[serde(default)]
    pub storage: bool,
    /// Hosts the plugin may reach, exact (`example.org`) or a subdomain
    /// wildcard (`*.example.org`). Empty means the plugin runs fully offline.
    #[serde(default)]
    pub network: Vec<String>,
}

/// What the plugin adds to the window.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Contributes {
    /// A tab in the tools area, when the plugin contributes one.
    #[serde(default)]
    pub tool_tab: Option<ToolTab>,
    /// Commands the plugin registers on the bridge.
    #[serde(default)]
    pub commands: Vec<PluginCommand>,
}

/// A tools tab and the module entry it opens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ToolTab {
    pub title: String,
    /// A relative path inside the package, e.g. `index.js`.
    pub entry: String,
}

/// One command a plugin registers, with the handler it names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PluginCommand {
    pub name: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    /// The exported handler name in the plugin's WebAssembly module.
    #[serde(default)]
    pub handler: Option<String>,
    /// A relative path to the WebAssembly module that exports `handler`.
    /// Absent means the command is declared but cannot be run.
    #[serde(default)]
    pub module: Option<String>,
}

/// What validation refused. One sentence each, so the window can say exactly
/// what is wrong with a package rather than "invalid manifest".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Refusal {
    pub field: String,
    pub said: String,
}

impl Refusal {
    fn at(field: &str, said: impl Into<String>) -> Self {
        Self {
            field: field.to_string(),
            said: said.into(),
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.field, self.said)
    }
}

/// Parse a manifest, keeping unknown fields refused by serde so a typo in a
/// permission is an error instead of a silent omission.
pub fn parse(text: &str) -> Result<Manifest, Refusal> {
    let manifest: Manifest = serde_json::from_str(text)
        .map_err(|e| Refusal::at(MANIFEST_FILE, format!("could not be read: {e}")))?;
    validate(&manifest)?;
    Ok(manifest)
}

impl Manifest {
    /// Whether the plugin declared this bridge command.
    pub fn allows_command(&self, command: &str) -> bool {
        self.permissions.commands.iter().any(|c| c == command)
    }

    /// Whether the plugin declared this network host.
    pub fn allows_host(&self, host: &str) -> bool {
        let host = host.to_ascii_lowercase();
        self.permissions.network.iter().any(|allowed| {
            let allowed = allowed.to_ascii_lowercase();
            match allowed.strip_prefix("*.") {
                Some(base) => host.ends_with(&format!(".{base}")) && host.len() > base.len() + 1,
                None => host == allowed,
            }
        })
    }

    /// Whether this Girsa build can run the plugin at all.
    pub fn compatible_with(&self, running: &str) -> bool {
        match (
            semver::Version::parse(&self.min_app_version),
            semver::Version::parse(running),
        ) {
            (Ok(min), Ok(now)) => min <= now,
            _ => false,
        }
    }

    /// Every path the package must carry: the entry a tools tab opens and the
    /// module each contributed command runs from.
    pub fn required_files(&self) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(tab) = &self.contributes.tool_tab {
            out.push(tab.entry.clone());
        }
        for command in &self.contributes.commands {
            if let Some(module) = &command.module {
                if !out.contains(module) {
                    out.push(module.clone());
                }
            }
        }
        out
    }
}

/// Check every field of a manifest. Returns the first refusal in field order.
pub fn validate(manifest: &Manifest) -> Result<(), Refusal> {
    if manifest.schema_version != SCHEMA_VERSION {
        return Err(Refusal::at(
            "schemaVersion",
            format!("unsupported schema version {}", manifest.schema_version),
        ));
    }
    check_id(&manifest.id)?;
    if manifest.name.trim().is_empty() {
        return Err(Refusal::at("name", "must not be empty"));
    }
    if manifest.name.chars().count() > 80 {
        return Err(Refusal::at("name", "must be at most 80 characters"));
    }
    check_version("version", &manifest.version)?;
    check_version("minAppVersion", &manifest.min_app_version)?;
    if manifest.description.chars().count() > 500 {
        return Err(Refusal::at("description", "must be at most 500 characters"));
    }
    if let Some(author) = &manifest.author {
        if author.trim().is_empty() || author.chars().count() > 80 {
            return Err(Refusal::at("author", "must be 1 to 80 characters"));
        }
    }
    validate_permissions(&manifest.permissions)?;
    validate_contributes(&manifest.contributes)?;
    Ok(())
}

pub fn check_id(id: &str) -> Result<(), Refusal> {
    if id.len() < 3 || id.len() > 64 {
        return Err(Refusal::at("id", "must be 3 to 64 characters"));
    }
    if !id
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '-' || c == '_')
    {
        return Err(Refusal::at(
            "id",
            "may only use lowercase letters, digits, '.', '-' and '_'",
        ));
    }
    let first = id.chars().next().unwrap_or('.');
    let last = id.chars().last().unwrap_or('.');
    if !first.is_ascii_alphanumeric() || !last.is_ascii_alphanumeric() {
        return Err(Refusal::at(
            "id",
            "must start and end with a letter or digit",
        ));
    }
    if id.contains("..") {
        return Err(Refusal::at("id", "must not contain '..'"));
    }
    Ok(())
}

fn check_version(field: &str, version: &str) -> Result<semver::Version, Refusal> {
    semver::Version::parse(version)
        .map_err(|_| Refusal::at(field, format!("'{version}' is not a semantic version")))
}

fn validate_permissions(permissions: &Permissions) -> Result<(), Refusal> {
    let mut seen = std::collections::BTreeSet::new();
    for command in &permissions.commands {
        if command.is_empty()
            || command.len() > 64
            || !command
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        {
            return Err(Refusal::at(
                "permissions.commands",
                format!("'{command}' is not a command name"),
            ));
        }
        if !seen.insert(command.as_str()) {
            return Err(Refusal::at(
                "permissions.commands",
                format!("'{command}' is listed twice"),
            ));
        }
    }
    let mut hosts = std::collections::BTreeSet::new();
    for host in &permissions.network {
        let bare = host.strip_prefix("*.").unwrap_or(host);
        if !valid_host(bare) {
            return Err(Refusal::at(
                "permissions.network",
                format!("'{host}' is not a host name"),
            ));
        }
        if !hosts.insert(host.to_ascii_lowercase()) {
            return Err(Refusal::at(
                "permissions.network",
                format!("'{host}' is listed twice"),
            ));
        }
    }
    Ok(())
}

/// A host name only: no scheme, no path, no port, no wildcard except the one
/// leading `*.` the caller already stripped.
fn valid_host(host: &str) -> bool {
    if host.is_empty() || host.len() > 253 {
        return false;
    }
    if host.split('.').any(|label| {
        label.is_empty()
            || label.len() > 63
            || label.starts_with('-')
            || label.ends_with('-')
            || !label
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    }) {
        return false;
    }
    true
}

fn validate_contributes(contributes: &Contributes) -> Result<(), Refusal> {
    if let Some(tab) = &contributes.tool_tab {
        if tab.title.trim().is_empty() || tab.title.chars().count() > 60 {
            return Err(Refusal::at(
                "contributes.toolTab.title",
                "must be 1 to 60 characters",
            ));
        }
        check_relative_path("contributes.toolTab.entry", &tab.entry)?;
    }
    let mut names = std::collections::BTreeSet::new();
    for command in &contributes.commands {
        if command.name.is_empty()
            || command.name.len() > 80
            || !command.name.chars().all(|c| {
                c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '-' || c == '_'
            })
        {
            return Err(Refusal::at(
                "contributes.commands",
                format!("'{}' is not a command name", command.name),
            ));
        }
        if !names.insert(command.name.as_str()) {
            return Err(Refusal::at(
                "contributes.commands",
                format!("'{}' is registered twice", command.name),
            ));
        }
        if command.title.trim().is_empty() || command.title.chars().count() > 60 {
            return Err(Refusal::at(
                "contributes.commands",
                format!("'{}' needs a title of 1 to 60 characters", command.name),
            ));
        }
        if let Some(handler) = &command.handler {
            if handler.trim().is_empty()
                || handler.len() > 80
                || handler.chars().any(char::is_control)
            {
                return Err(Refusal::at(
                    "contributes.commands",
                    format!("'{}' has an invalid handler", command.name),
                ));
            }
        }
        if let Some(module) = &command.module {
            check_relative_path("contributes.commands.module", module)?;
            if command.handler.is_none() {
                return Err(Refusal::at(
                    "contributes.commands",
                    format!("'{}' names a module but no handler", command.name),
                ));
            }
        }
    }
    Ok(())
}

/// A path inside the package: forward slashes, relative, and no way out.
pub fn check_relative_path(field: &str, path: &str) -> Result<(), Refusal> {
    if path.is_empty() || path.len() > 200 {
        return Err(Refusal::at(
            field,
            "must be a relative path inside the package",
        ));
    }
    if path.starts_with('/') || path.contains('\\') || path.contains('\0') {
        return Err(Refusal::at(
            field,
            "must use forward slashes and stay inside the package",
        ));
    }
    if path.chars().any(|c| c.is_control()) {
        return Err(Refusal::at(field, "must not contain control characters"));
    }
    if path.contains(':') {
        return Err(Refusal::at(field, "must not contain a drive or scheme"));
    }
    for part in path.split('/') {
        if part.is_empty() || part == "." || part == ".." {
            return Err(Refusal::at(
                field,
                "must not contain empty, '.' or '..' segments",
            ));
        }
        // Windows strips a trailing dot or space from a path component, so
        // `index.js.` would land on top of `index.js`, and a reserved device
        // name (`CON`, `NUL`, `COM1`, with or without an extension) reaches a
        // device rather than a file. Refuse both on every platform so one
        // package means the same thing wherever it is opened.
        if part.ends_with('.') || part.ends_with(' ') {
            return Err(Refusal::at(
                field,
                "a path segment must not end with a dot or a space",
            ));
        }
        if is_reserved_windows_name(part) {
            return Err(Refusal::at(field, "must not use a reserved device name"));
        }
    }
    Ok(())
}

/// Whether one path component is one of Windows' device names. The device is
/// named by the stem before the first dot, in either case.
fn is_reserved_windows_name(part: &str) -> bool {
    let stem = part.split('.').next().unwrap_or(part).to_ascii_uppercase();
    match stem.as_str() {
        "CON" | "PRN" | "AUX" | "NUL" => true,
        _ => {
            let bytes = stem.as_bytes();
            bytes.len() == 4
                && (stem.starts_with("COM") || stem.starts_with("LPT"))
                && bytes[3].is_ascii_digit()
                && bytes[3] != b'0'
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    fn sample() -> serde_json::Value {
        serde_json::json!({
            "schemaVersion": 1,
            "id": "org.example.words",
            "name": "Daf words",
            "version": "1.0.0",
            "minAppVersion": "0.1.0",
            "description": "Counts words on a page.",
            "permissions": {
                "commands": ["search"],
                "storage": true,
                "network": ["example.org", "*.example.edu"]
            },
            "contributes": {
                "toolTab": { "title": "Words", "entry": "index.js" },
                "commands": [
                    { "name": "words.count", "title": "Count words", "handler": "count" }
                ]
            }
        })
    }

    #[test]
    fn a_reasonable_manifest_parses() {
        let m = parse(&sample().to_string()).unwrap();
        assert_eq!(m.id, "org.example.words");
        assert!(m.allows_command("search"));
        assert!(!m.allows_command("export_sefer"));
        assert!(m.allows_host("example.org"));
        assert!(!m.allows_host("evil.example.org"));
        assert!(m.allows_host("a.example.edu"));
        assert!(!m.allows_host("example.edu"));
        assert!(m.compatible_with("0.1.2"));
        assert!(!m.compatible_with("0.0.9"));
        assert_eq!(m.required_files(), vec!["index.js"]);
    }

    #[test]
    fn a_permission_not_declared_is_not_granted() {
        let mut json = sample();
        json["permissions"] = serde_json::json!({});
        let m = parse(&json.to_string()).unwrap();
        assert!(!m.allows_command("search"));
        assert!(!m.allows_host("example.org"));
        assert!(!m.permissions.storage);
    }

    #[test]
    fn bad_ids_are_refused() {
        for id in [
            "ab",
            "Org.Example",
            "example..org",
            "-example",
            "example/org",
        ] {
            let mut json = sample();
            json["id"] = serde_json::json!(id);
            assert!(parse(&json.to_string()).is_err(), "{id} should be refused");
        }
    }

    #[test]
    fn bad_versions_are_refused() {
        for field in ["version", "minAppVersion"] {
            let mut json = sample();
            json[field] = serde_json::json!("one");
            let err = parse(&json.to_string()).unwrap_err();
            assert_eq!(err.field, field);
        }
    }

    #[test]
    fn hosts_are_names_not_urls() {
        for host in [
            "https://example.org",
            "example.org/path",
            "example.org:443",
            "a..b",
            "bad_host",
        ] {
            let mut json = sample();
            json["permissions"]["network"] = serde_json::json!([host]);
            assert!(
                parse(&json.to_string()).is_err(),
                "{host} should be refused"
            );
        }
    }

    #[test]
    fn a_tool_tab_cannot_escape_the_package() {
        for entry in [
            "../index.js",
            "/index.js",
            "a\\b.js",
            "a//b.js",
            "C:index.js",
            "index.js.",
            "index.js ",
            "CON",
            "aux.txt",
            "a/COM1.js",
            "a/line\nbreak.js",
        ] {
            let mut json = sample();
            json["contributes"]["toolTab"]["entry"] = serde_json::json!(entry);
            assert!(
                parse(&json.to_string()).is_err(),
                "{entry} should be refused"
            );
        }
    }

    #[test]
    fn a_command_module_is_checked_and_required() {
        let mut json = sample();
        json["contributes"]["commands"] = serde_json::json!([
            { "name": "words.count", "title": "Count", "handler": "count", "module": "count.wasm" }
        ]);
        let m = parse(&json.to_string()).unwrap();
        assert!(m.required_files().contains(&"count.wasm".to_string()));
        assert!(m.required_files().contains(&"index.js".to_string()));

        let mut no_handler = json.clone();
        no_handler["contributes"]["commands"][0]
            .as_object_mut()
            .unwrap()
            .remove("handler");
        assert!(parse(&no_handler.to_string()).is_err());

        let mut bad_path = json.clone();
        bad_path["contributes"]["commands"][0]["module"] = serde_json::json!("../escape.wasm");
        assert!(parse(&bad_path.to_string()).is_err());
    }

    #[test]
    fn unknown_keys_are_refused_not_dropped() {
        let mut json = sample();
        json["permissions"]["filesystem"] = serde_json::json!("all");
        assert!(parse(&json.to_string()).is_err());
    }
}
