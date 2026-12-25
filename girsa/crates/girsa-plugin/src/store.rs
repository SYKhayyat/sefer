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

use crate::manifest::check_id;

/// The only store schema this build understands.
pub const SCHEMA_VERSION: u32 = 1;

/// Where the catalogue lives: a file in the Girsa repository, so the store is
/// a press rather than a service.
pub const STORE_URL: &str =
    "https://raw.githubusercontent.com/SYKhayyat/girsa/main/plugins-store.json";

/// How long the store press waits before saying the network is not there.
const PATIENCE: Duration = Duration::from_secs(8);

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("could not reach the store: {0}")]
    Unreachable(String),
    #[error("the store answered something that is not a catalogue: {0}")]
    Unreadable(String),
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
            if !release.url.starts_with("https://") {
                return Err(StoreError::Unreadable(format!(
                    "plugin '{}' release {} must be fetched over https",
                    plugin.id, release.version
                )));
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
    let body = ureq::get(STORE_URL)
        .header("User-Agent", "girsa-plugin-store")
        .header("Accept", "application/json")
        .config()
        .timeout_global(Some(PATIENCE))
        .build()
        .call()
        .map_err(|e| StoreError::Unreachable(e.to_string()))?
        .body_mut()
        .read_to_string()
        .map_err(|e| StoreError::Unreachable(e.to_string()))?;
    parse(&body)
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
    fn duplicate_ids_are_refused() {
        let twice = SAMPLE.replace("]", ",{\"id\":\"org.example.words\",\"name\":\"Again\"}]");
        assert!(parse(&twice).is_err());
    }
}
