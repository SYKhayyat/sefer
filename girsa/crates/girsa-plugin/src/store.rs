//! The plugin store protocol: one catalogue, versioned releases, compatibility
//! with this Girsa, and ratings.
//!
//! # Offline first
//!
//! Nothing here runs on start. The shell calls [`fetch`] only when somebody
//! presses the store button, the same way `check_for_update` works, and a
//! plugin that never asks the store keeps working with no network at all. The
//! catalogue is plain JSON in the Girsa repository so a plugin author can add
//! a release with a pull request and no server.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::manifest::{check_id, Manifest};
use crate::package::{Package, PackageError};

/// The only store schema this build understands.
pub const SCHEMA_VERSION: u32 = 1;

/// The largest release file the store will download.
pub const MAX_RELEASE_BYTES: u64 = 32 * 1024 * 1024;
/// The largest catalogue the store will read.
pub const MAX_CATALOGUE_BYTES: u64 = 2 * 1024 * 1024;

/// Where the catalogue lives: a file in the Girsa repository, so the store is
/// a press rather than a service.
pub const STORE_URL: &str =
    "https://raw.githubusercontent.com/SYKhayyat/sefer/main/girsa/plugins-store.json";

/// How long the store press waits before saying the network is not there.
const PATIENCE: Duration = Duration::from_secs(8);

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("could not reach the store: {0}")]
    Unreachable(String),
    #[error("the store answered something that is not a catalogue: {0}")]
    Unreadable(String),
    #[error("the download was refused: {0}")]
    Refused(String),
}

/// The whole catalogue.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StoreIndex {
    #[serde(default = "one")]
    pub schema_version: u32,
    #[serde(default)]
    pub plugins: Vec<StorePlugin>,
}

fn one() -> u32 {
    1
}

/// One plugin in the catalogue, with every release it has ever published.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StorePlugin {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub releases: Vec<Release>,
}

/// One published version.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Release {
    pub version: String,
    pub min_app_version: String,
    /// Where the `.girsa-plugin` file is fetched from.
    pub url: String,
    /// SHA-256 of the exact `.girsa-plugin` bytes, as 64 hex digits. Required
    /// before anything downloaded from the store may be installed.
    #[serde(default)]
    pub sha256: Option<String>,
    #[serde(default)]
    pub published: Option<String>,
    #[serde(default)]
    pub downloads: u64,
    #[serde(default)]
    pub rating: Rating,
}

/// What readers said about a release.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Rating {
    #[serde(default)]
    pub average: f64,
    #[serde(default)]
    pub count: u64,
}

impl Default for Rating {
    fn default() -> Self {
        Self {
            average: 0.0,
            count: 0,
        }
    }
}

impl StoreIndex {
    /// The newest release of `plugin` this Girsa can run.
    pub fn best_release<'a>(
        &'a self,
        plugin: &'a StorePlugin,
        running: &str,
    ) -> Option<&'a Release> {
        compatible_release(plugin, running)
    }
}

/// The newest release whose `minAppVersion` is not newer than `running`.
pub fn compatible_release<'a>(plugin: &'a StorePlugin, running: &str) -> Option<&'a Release> {
    let now = semver::Version::parse(running).ok()?;
    plugin
        .releases
        .iter()
        .filter(|release| {
            semver::Version::parse(&release.min_app_version)
                .map(|min| min <= now)
                .unwrap_or(false)
        })
        .max_by(|a, b| {
            let av = semver::Version::parse(&a.version);
            let bv = semver::Version::parse(&b.version);
            match (av, bv) {
                (Ok(av), Ok(bv)) => av.cmp(&bv),
                _ => std::cmp::Ordering::Equal,
            }
        })
}

/// Read and check a catalogue.
pub fn parse(text: &str) -> Result<StoreIndex, StoreError> {
    let index: StoreIndex =
        serde_json::from_str(text).map_err(|e| StoreError::Unreadable(e.to_string()))?;
    validate(&index)?;
    Ok(index)
}

/// Every refusal is a sentence the store panel can show.
pub fn validate(index: &StoreIndex) -> Result<(), StoreError> {
    if index.schema_version != SCHEMA_VERSION {
        return Err(StoreError::Unreadable(format!(
            "unsupported schema version {}",
            index.schema_version
        )));
    }
    let mut ids = std::collections::BTreeSet::new();
    for plugin in &index.plugins {
        if let Err(refusal) = check_id(&plugin.id) {
            return Err(StoreError::Unreadable(format!(
                "plugin id '{}': {}",
                plugin.id, refusal.said
            )));
        }
        if !ids.insert(plugin.id.as_str()) {
            return Err(StoreError::Unreadable(format!(
                "plugin '{}' appears twice",
                plugin.id
            )));
        }
        if plugin.name.trim().is_empty() {
            return Err(StoreError::Unreadable(format!(
                "plugin '{}' has no name",
                plugin.id
            )));
        }
        let mut versions = std::collections::BTreeSet::new();
        for release in &plugin.releases {
            if semver::Version::parse(&release.version).is_err() {
                return Err(StoreError::Unreadable(format!(
                    "plugin '{}' has a bad version '{}'",
                    plugin.id, release.version
                )));
            }
            if semver::Version::parse(&release.min_app_version).is_err() {
                return Err(StoreError::Unreadable(format!(
                    "plugin '{}' release {} has a bad minAppVersion",
                    plugin.id, release.version
                )));
            }
            if !versions.insert(release.version.as_str()) {
                return Err(StoreError::Unreadable(format!(
                    "plugin '{}' publishes {} twice",
                    plugin.id, release.version
                )));
            }
            check_release_url(&plugin.id, &release.version, &release.url)?;
            if let Some(sha256) = &release.sha256 {
                if !valid_sha256(sha256) {
                    return Err(StoreError::Unreadable(format!(
                        "plugin '{}' release {} has a malformed sha256",
                        plugin.id, release.version
                    )));
                }
            }
            if !(0.0..=5.0).contains(&release.rating.average) || release.rating.average.is_nan() {
                return Err(StoreError::Unreadable(format!(
                    "plugin '{}' release {} has a rating outside 0 to 5",
                    plugin.id, release.version
                )));
            }
        }
    }
    Ok(())
}

/// Ask the store for its catalogue. Only ever called from the button.
pub fn fetch() -> Result<StoreIndex, StoreError> {
    let mut response = ureq::get(STORE_URL)
        .header("User-Agent", "girsa-plugin-store")
        .header("Accept", "application/json")
        .config()
        .max_redirects(0)
        .timeout_global(Some(PATIENCE))
        .build()
        .call()
        .map_err(|e| StoreError::Unreachable(e.to_string()))?;
    if !response.status().is_success() {
        return Err(StoreError::Unreachable(format!(
            "the server answered {}",
            response.status()
        )));
    }
    let body = response
        .body_mut()
        .with_config()
        .limit(MAX_CATALOGUE_BYTES)
        .read_to_string()
        .map_err(|e| StoreError::Unreachable(e.to_string()))?;
    parse(&body)
}

/// A URL the store may fetch: https only, with a host, and no credential in
/// the authority.
fn check_release_url(id: &str, version: &str, url: &str) -> Result<(), StoreError> {
    let parsed = url::Url::parse(url).map_err(|_| {
        StoreError::Unreadable(format!(
            "plugin '{id}' release {version} has a malformed url"
        ))
    })?;
    if parsed.scheme() != "https"
        || parsed.host_str().is_none()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
    {
        return Err(StoreError::Unreadable(format!(
            "plugin '{id}' release {version} must be fetched over https from a plain host"
        )));
    }
    Ok(())
}

fn valid_sha256(text: &str) -> bool {
    text.len() == 64 && text.chars().all(|c| c.is_ascii_hexdigit())
}

/// The hex SHA-256 of some bytes.
pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// Download one release. No redirects are followed, so the host that was
/// checked in the catalogue is the host that answers, and the body is capped.
pub fn download(release: &Release, id: &str) -> Result<Vec<u8>, StoreError> {
    check_release_url(id, &release.version, &release.url)?;
    let mut response = ureq::get(&release.url)
        .header("User-Agent", "girsa-plugin-store")
        .header("Accept", "application/octet-stream")
        .config()
        .max_redirects(0)
        .timeout_global(Some(PATIENCE))
        .build()
        .call()
        .map_err(|e| StoreError::Unreachable(e.to_string()))?;
    if !response.status().is_success() {
        return Err(StoreError::Unreachable(format!(
            "the server answered {}",
            response.status()
        )));
    }
    if let Some(length) = response
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok())
    {
        if length > MAX_RELEASE_BYTES {
            return Err(StoreError::Refused(format!(
                "the release is larger than {MAX_RELEASE_BYTES} bytes"
            )));
        }
    }
    response
        .body_mut()
        .with_config()
        .limit(MAX_RELEASE_BYTES)
        .read_to_vec()
        .map_err(|e| StoreError::Unreachable(e.to_string()))
}

/// Check a downloaded release before anything is written: its checksum, the
/// package inside it, that the package is the plugin and version the catalogue
/// promised, and that this Girsa can run it.
pub fn verify_download(
    plugin: &StorePlugin,
    release: &Release,
    bytes: &[u8],
    running: &str,
) -> Result<Package, StoreError> {
    let expected = release.sha256.as_deref().ok_or_else(|| {
        StoreError::Refused(format!(
            "plugin '{}' release {} has no sha256 to check",
            plugin.id, release.version
        ))
    })?;
    if !valid_sha256(expected) {
        return Err(StoreError::Refused(format!(
            "plugin '{}' release {} has a malformed sha256",
            plugin.id, release.version
        )));
    }
    let actual = sha256_hex(bytes);
    if !actual.eq_ignore_ascii_case(expected) {
        return Err(StoreError::Refused(format!(
            "the download does not match the sha256 of plugin '{}' release {}",
            plugin.id, release.version
        )));
    }
    let package = Package::open_bytes(bytes).map_err(|e| match e {
        PackageError::Zip(e) => StoreError::Refused(format!("not a plugin package: {e}")),
        other => StoreError::Refused(other.to_string()),
    })?;
    let manifest: &Manifest = &package.manifest;
    if manifest.id != plugin.id {
        return Err(StoreError::Refused(format!(
            "the download is '{}', not '{}'",
            manifest.id, plugin.id
        )));
    }
    if manifest.version != release.version {
        return Err(StoreError::Refused(format!(
            "the download is version {}, not {}",
            manifest.version, release.version
        )));
    }
    if !manifest.compatible_with(running) {
        return Err(StoreError::Refused(format!(
            "'{}' needs Girsa {} or newer",
            manifest.id, manifest.min_app_version
        )));
    }
    Ok(package)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    const SAMPLE: &str = r#"{
        "schemaVersion": 1,
        "plugins": [
            {
                "id": "org.example.words",
                "name": "Daf words",
                "description": "Counts words on a page.",
                "releases": [
                    {
                        "version": "1.0.0",
                        "minAppVersion": "0.1.0",
                        "url": "https://example.org/words-1.0.0.girsa-plugin",
                        "downloads": 12,
                        "rating": { "average": 4.5, "count": 2 }
                    },
                    {
                        "version": "2.0.0",
                        "minAppVersion": "9.0.0",
                        "url": "https://example.org/words-2.0.0.girsa-plugin"
                    }
                ]
            }
        ]
    }"#;

    #[test]
    fn a_catalogue_parses_and_picks_the_newest_compatible_release() {
        let index = parse(SAMPLE).unwrap();
        let plugin = &index.plugins[0];
        let release = index.best_release(plugin, "0.1.2").unwrap();
        assert_eq!(release.version, "1.0.0");
        assert_eq!(release.downloads, 12);
        assert_eq!(release.rating.average, 4.5);
        assert!(index
            .best_release(plugin, "9.0.0")
            .is_some_and(|r| r.version == "2.0.0"));
    }

    #[test]
    fn no_compatible_release_is_none() {
        let index = parse(SAMPLE).unwrap();
        assert!(index.best_release(&index.plugins[0], "0.0.1").is_none());
    }

    #[test]
    fn the_window_and_the_engine_choose_the_same_release() {
        // These are the cases the window's own `atLeast`/`newestCompatible`
        // used to hold. They are the engine's answer now.
        let plugin = StorePlugin {
            id: "org.example.words".into(),
            name: "Daf words".into(),
            description: String::new(),
            author: None,
            releases: vec![
                release("1.0.0", "0.1.0"),
                release("2.0.0", "9.0.0"),
                release("1.1.0", "0.1.0"),
            ],
        };
        assert_eq!(
            compatible_release(&plugin, "0.1.2").map(|r| r.version.as_str()),
            Some("1.1.0")
        );
        assert_eq!(
            compatible_release(&plugin, "0.1.0").map(|r| r.version.as_str()),
            Some("1.1.0")
        );
        assert_eq!(
            compatible_release(&plugin, "1.0.0").map(|r| r.version.as_str()),
            Some("1.1.0")
        );
        assert!(compatible_release(&plugin, "0.0.1").is_none());
        assert!(compatible_release(&plugin, "one").is_none());
        assert_eq!(
            compatible_release(&plugin, "2.0.0").map(|r| r.version.as_str()),
            Some("1.1.0")
        );
    }

    fn release(version: &str, min: &str) -> Release {
        Release {
            version: version.into(),
            min_app_version: min.into(),
            url: format!("https://example.org/{version}.girsa-plugin"),
            sha256: None,
            published: None,
            downloads: 0,
            rating: Rating::default(),
        }
    }

    #[test]
    fn a_catalogue_refuses_bad_versions_ratings_and_urls() {
        let bad = SAMPLE
            .replace("\"version\": \"1.0.0\"", "\"version\": \"one\"")
            .replace(
                "\"url\": \"https://example.org/words-2.0.0.girsa-plugin\"",
                "\"url\": \"http://example.org/x\"",
            );
        assert!(parse(&bad).is_err());
        let rating = SAMPLE.replace("4.5", "9.0");
        assert!(parse(&rating).is_err());
        let plain = SAMPLE.replace(
            "https://example.org/words-1.0.0",
            "http://example.org/words-1.0.0",
        );
        assert!(parse(&plain).is_err());
    }

    #[test]
    fn a_release_without_a_well_formed_checksum_is_refused() {
        let bare = SAMPLE.replace(
            "\"url\": \"https://example.org/words-1.0.0.girsa-plugin\",",
            "\"url\": \"https://example.org/words-1.0.0.girsa-plugin\", \"sha256\": \"abc\",",
        );
        assert!(parse(&bare).is_err());
        let missing = SAMPLE.replace(
            "\"url\": \"https://example.org/words-1.0.0.girsa-plugin\",",
            "\"url\": \"https://example.org/words-1.0.0.girsa-plugin\", \"sha256\": \"0000000000000000000000000000000000000000000000000000000000000000\",",
        );
        assert!(parse(&missing).is_ok());
    }

    #[test]
    fn a_download_must_match_its_checksum_and_manifest() {
        let plugin = StorePlugin {
            id: "org.example.words".to_string(),
            name: "Daf words".to_string(),
            description: String::new(),
            author: None,
            releases: vec![],
        };
        let bytes = b"not a zip";
        let mut release = Release {
            version: "1.0.0".to_string(),
            min_app_version: "0.1.0".to_string(),
            url: "https://example.org/words.girsa-plugin".to_string(),
            sha256: Some(sha256_hex(bytes)),
            published: None,
            downloads: 0,
            rating: Rating::default(),
        };
        let ok_sum_bad_zip = verify_download(&plugin, &release, bytes, "0.1.2");
        assert!(ok_sum_bad_zip.is_err());
        release.sha256 = Some("0".repeat(64));
        assert!(verify_download(&plugin, &release, bytes, "0.1.2").is_err());
        release.sha256 = None;
        assert!(verify_download(&plugin, &release, bytes, "0.1.2").is_err());
    }

    #[test]
    fn duplicate_ids_are_refused() {
        let twice = SAMPLE.replace("]", ",{\"id\":\"org.example.words\",\"name\":\"Again\"}]");
        assert!(parse(&twice).is_err());
    }

    fn sample_package(manifest: &str) -> Vec<u8> {
        use std::io::{Cursor, Write};
        let mut out = Cursor::new(Vec::new());
        {
            let mut writer = zip::ZipWriter::new(&mut out);
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);
            writer.start_file("manifest.json", options).unwrap();
            writer.write_all(manifest.as_bytes()).unwrap();
            writer.start_file("index.js", options).unwrap();
            writer.write_all(b"export {};").unwrap();
            writer.finish().unwrap();
        }
        out.into_inner()
    }

    #[test]
    fn a_matching_download_verifies_and_a_different_one_does_not() {
        let plugin = StorePlugin {
            id: "org.example.words".to_string(),
            name: "Daf words".to_string(),
            description: String::new(),
            author: None,
            releases: vec![],
        };
        let manifest = |id: &str, version: &str, min: &str| {
            format!(
                r#"{{
  "schemaVersion": 1,
  "id": "{id}",
  "name": "Daf words",
  "version": "{version}",
  "minAppVersion": "{min}",
  "contributes": {{ "toolTab": {{ "title": "Words", "entry": "index.js" }} }}
}}"#
            )
        };
        let bytes = sample_package(&manifest("org.example.words", "1.0.0", "0.1.0"));
        let release = Release {
            version: "1.0.0".to_string(),
            min_app_version: "0.1.0".to_string(),
            url: "https://example.org/words.girsa-plugin".to_string(),
            sha256: Some(sha256_hex(&bytes)),
            published: None,
            downloads: 0,
            rating: Rating::default(),
        };
        assert!(verify_download(&plugin, &release, &bytes, "0.1.2").is_ok());

        let wrong_id = sample_package(&manifest("org.example.other", "1.0.0", "0.1.0"));
        let mut other_release = release.clone();
        other_release.sha256 = Some(sha256_hex(&wrong_id));
        assert!(verify_download(&plugin, &other_release, &wrong_id, "0.1.2").is_err());

        let wrong_version = sample_package(&manifest("org.example.words", "1.1.0", "0.1.0"));
        let mut third_release = release.clone();
        third_release.sha256 = Some(sha256_hex(&wrong_version));
        assert!(verify_download(&plugin, &third_release, &wrong_version, "0.1.2").is_err());

        assert!(verify_download(&plugin, &release, &bytes, "0.0.1").is_err());
    }
}
