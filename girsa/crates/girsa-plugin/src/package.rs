//! Opening a `.girsa-plugin`: a zip with `manifest.json` at its root.
//!
//! Nothing in a package is trusted by name. Every entry is checked before it is
//! read — no absolute path, no `..`, no backslash, no symlink, no duplicate,
//! and a bound on each file and on the whole archive — because a zip is a
//! format that will happily describe a path outside the folder it is unpacked
//! into. Validation happens on the bytes before anything touches the disk.

use std::io::{Cursor, Read};

use crate::manifest::{
    check_relative_path, parse, Manifest, Refusal, MANIFEST_FILE, MANIFEST_LIMIT,
};

/// The most files one plugin package may hold.
pub const MAX_ENTRIES: usize = 128;
/// The most one file may unpack to.
pub const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;
/// The most the whole package may unpack to.
pub const MAX_TOTAL_BYTES: u64 = 16 * 1024 * 1024;
/// The largest compressed package file this reader will load at all.
pub const MAX_PACKAGE_BYTES: u64 = 32 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum PackageError {
    #[error("the package could not be read: {0}")]
    Io(String),
    #[error("not a .girsa-plugin zip: {0}")]
    Zip(String),
    #[error("the package is not allowed: {0}")]
    Refused(String),
    #[error("the manifest was refused: {0}")]
    Manifest(Refusal),
}

impl From<Refusal> for PackageError {
    fn from(refusal: Refusal) -> Self {
        PackageError::Manifest(refusal)
    }
}

/// One checked plugin package, held in memory.
#[derive(Debug, Clone)]
pub struct Package {
    pub manifest: Manifest,
    files: Vec<(String, Vec<u8>)>,
}

impl Package {
    /// Open a package from a file on disk.
    pub fn open(path: &std::path::Path) -> Result<Self, PackageError> {
        let size = std::fs::metadata(path)
            .map_err(|e| PackageError::Io(format!("{}: {e}", path.display())))?
            .len();
        if size > MAX_PACKAGE_BYTES {
            return Err(PackageError::Refused(format!(
                "the package file is larger than {MAX_PACKAGE_BYTES} bytes"
            )));
        }
        let bytes = std::fs::read(path)
            .map_err(|e| PackageError::Io(format!("{}: {e}", path.display())))?;
        Self::open_bytes(&bytes)
    }

    /// Open a package from its bytes.
    pub fn open_bytes(bytes: &[u8]) -> Result<Self, PackageError> {
        if bytes.len() as u64 > MAX_PACKAGE_BYTES {
            return Err(PackageError::Refused(format!(
                "the package file is larger than {MAX_PACKAGE_BYTES} bytes"
            )));
        }
        let mut zip = zip::ZipArchive::new(Cursor::new(bytes))
            .map_err(|e| PackageError::Zip(e.to_string()))?;
        if zip.len() > MAX_ENTRIES {
            return Err(PackageError::Refused(format!(
                "more than {MAX_ENTRIES} files"
            )));
        }
        // Filesystems differ in case and in whether a name can be both a file
        // and a directory. Track both here, folded to lowercase, so a package
        // that is accepted on Linux cannot overwrite a sibling on Windows.
        let mut names = std::collections::BTreeSet::new();
        let mut dirs = std::collections::BTreeSet::new();
        let mut files = Vec::new();
        let mut total: u64 = 0;
        let mut manifest_text: Option<String> = None;
        for i in 0..zip.len() {
            let mut entry = zip
                .by_index(i)
                .map_err(|e| PackageError::Zip(e.to_string()))?;
            let raw_name = entry.name().to_string();
            if raw_name.ends_with('/') {
                // A directory entry: checked as a path and otherwise ignored.
                let dir = raw_name.trim_end_matches('/');
                if !dir.is_empty() {
                    check_relative_path("package entry", dir)
                        .map_err(|e| PackageError::Refused(e.said))?;
                    let folded = dir.to_lowercase();
                    if names.contains(&folded) {
                        return Err(PackageError::Refused(format!(
                            "'{dir}' is both a file and a directory"
                        )));
                    }
                    if has_file_parent(&folded, &names) {
                        return Err(PackageError::Refused(format!("'{dir}' is inside a file")));
                    }
                    dirs.insert(folded);
                }
                continue;
            }
            check_relative_path("package entry", &raw_name)
                .map_err(|e| PackageError::Refused(e.said))?;
            if let Some(mode) = entry.unix_mode() {
                let kind = mode & 0o170000;
                if kind == 0o120000 {
                    return Err(PackageError::Refused(format!(
                        "'{raw_name}' is a symbolic link"
                    )));
                }
                if kind != 0 && kind != 0o100000 {
                    return Err(PackageError::Refused(format!(
                        "'{raw_name}' is not a regular file"
                    )));
                }
            }
            let folded = raw_name.to_lowercase();
            if !names.insert(folded.clone()) {
                return Err(PackageError::Refused(format!(
                    "'{raw_name}' appears twice (names are compared without case)"
                )));
            }
            if dirs.contains(&folded) {
                return Err(PackageError::Refused(format!(
                    "'{raw_name}' is both a file and a directory"
                )));
            }
            // A file cannot also be the parent folder of another entry, in
            // either order.
            if has_file_parent(&folded, &names) {
                return Err(PackageError::Refused(format!(
                    "'{raw_name}' is inside a file"
                )));
            }
            let inside = format!("{folded}/");
            if names.iter().any(|name| name.starts_with(&inside)) {
                return Err(PackageError::Refused(format!(
                    "'{raw_name}' is a file and also a folder"
                )));
            }
            let limit = if raw_name == MANIFEST_FILE {
                MANIFEST_LIMIT
            } else {
                MAX_FILE_BYTES
            };
            if entry.size() > limit {
                return Err(PackageError::Refused(format!(
                    "'{raw_name}' is larger than {limit} bytes"
                )));
            }
            let mut body = Vec::new();
            let mut handle = (&mut entry).take(limit + 1);
            handle
                .read_to_end(&mut body)
                .map_err(|e| PackageError::Io(e.to_string()))?;
            if body.len() as u64 > limit {
                return Err(PackageError::Refused(format!(
                    "'{raw_name}' is larger than {limit} bytes"
                )));
            }
            total = total.saturating_add(body.len() as u64);
            if total > MAX_TOTAL_BYTES {
                return Err(PackageError::Refused(format!(
                    "the package unpacks to more than {MAX_TOTAL_BYTES} bytes"
                )));
            }
            if raw_name == MANIFEST_FILE {
                manifest_text = Some(String::from_utf8(body).map_err(|_| {
                    PackageError::Refused("manifest.json is not UTF-8".to_string())
                })?);
            } else {
                files.push((raw_name, body));
            }
        }
        let manifest_text = manifest_text
            .ok_or_else(|| PackageError::Refused("the package has no manifest.json".to_string()))?;
        let manifest = parse(&manifest_text)?;
        let present: std::collections::BTreeSet<&str> =
            files.iter().map(|(name, _)| name.as_str()).collect();
        for needed in manifest.required_files() {
            if !present.contains(needed.as_str()) {
                return Err(PackageError::Refused(format!(
                    "the manifest names '{needed}' but the package does not carry it"
                )));
            }
        }
        Ok(Self { manifest, files })
    }

    /// The files beside the manifest, each checked.
    pub fn files(&self) -> &[(String, Vec<u8>)] {
        &self.files
    }
}

fn has_file_parent(name: &str, names: &std::collections::BTreeSet<String>) -> bool {
    let mut parent = name;
    while let Some(cut) = parent.rfind('/') {
        parent = &parent[..cut];
        if names.contains(parent) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use std::io::Write;

    fn zip_of(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut out = Cursor::new(Vec::new());
        {
            let mut writer = zip::ZipWriter::new(&mut out);
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);
            for (name, body) in entries {
                writer.start_file(*name, options).unwrap();
                writer.write_all(body).unwrap();
            }
            writer.finish().unwrap();
        }
        out.into_inner()
    }

    const GOOD: &str = r#"{
        "schemaVersion": 1,
        "id": "org.example.words",
        "name": "Daf words",
        "version": "1.0.0",
        "minAppVersion": "0.1.0",
        "contributes": { "toolTab": { "title": "Words", "entry": "index.js" } }
    }"#;

    #[test]
    fn a_good_package_opens_with_its_files() {
        let bytes = zip_of(&[
            (MANIFEST_FILE, GOOD.as_bytes()),
            ("index.js", b"export function count() { return 1; }"),
        ]);
        let package = Package::open_bytes(&bytes).unwrap();
        assert_eq!(package.manifest.id, "org.example.words");
        assert_eq!(package.files().len(), 1);
        assert_eq!(package.files()[0].0, "index.js");
    }

    #[test]
    fn a_missing_manifest_is_refused() {
        let bytes = zip_of(&[("index.js", b"1")]);
        assert!(matches!(
            Package::open_bytes(&bytes),
            Err(PackageError::Refused(_))
        ));
    }

    #[test]
    fn a_declared_entry_must_be_present() {
        let bytes = zip_of(&[(MANIFEST_FILE, GOOD.as_bytes())]);
        let err = Package::open_bytes(&bytes).unwrap_err();
        assert!(err.to_string().contains("index.js"));
    }

    #[test]
    fn a_path_outside_the_package_is_refused() {
        let bytes = zip_of(&[
            (MANIFEST_FILE, GOOD.as_bytes()),
            ("index.js", b"1"),
            ("../escape.js", b"1"),
        ]);
        assert!(matches!(
            Package::open_bytes(&bytes),
            Err(PackageError::Refused(_))
        ));
    }

    #[test]
    fn an_absolute_path_is_refused() {
        let bytes = zip_of(&[
            (MANIFEST_FILE, GOOD.as_bytes()),
            ("index.js", b"1"),
            ("/tmp/escape.js", b"1"),
        ]);
        assert!(matches!(
            Package::open_bytes(&bytes),
            Err(PackageError::Refused(_))
        ));
    }

    #[test]
    fn an_oversized_file_is_refused() {
        let big = vec![b'a'; MAX_FILE_BYTES as usize + 1];
        let bytes = zip_of(&[(MANIFEST_FILE, GOOD.as_bytes()), ("index.js", &big)]);
        assert!(matches!(
            Package::open_bytes(&bytes),
            Err(PackageError::Refused(_))
        ));
    }

    #[test]
    fn names_that_collide_on_a_case_folding_filesystem_are_refused() {
        let bytes = zip_of(&[
            (MANIFEST_FILE, GOOD.as_bytes()),
            ("index.js", b"1"),
            ("INDEX.JS", b"2"),
        ]);
        assert!(matches!(
            Package::open_bytes(&bytes),
            Err(PackageError::Refused(_))
        ));
    }

    #[test]
    fn a_file_cannot_also_be_a_folder() {
        for entries in [
            vec![
                (MANIFEST_FILE, GOOD.as_bytes()),
                ("index.js", b"1".as_slice()),
                ("index.js/inner", b"2".as_slice()),
            ],
            vec![
                (MANIFEST_FILE, GOOD.as_bytes()),
                ("index.js/inner", b"2".as_slice()),
                ("index.js", b"1".as_slice()),
            ],
        ] {
            let bytes = zip_of(&entries);
            assert!(matches!(
                Package::open_bytes(&bytes),
                Err(PackageError::Refused(_))
            ));
        }
    }

    #[test]
    fn windows_device_names_and_trailing_dots_are_refused() {
        for name in ["CON", "aux.txt", "index.js.", "index.js ", "x/NUL"] {
            let bytes = zip_of(&[
                (MANIFEST_FILE, GOOD.as_bytes()),
                ("index.js", b"1"),
                (name, b"1"),
            ]);
            assert!(
                matches!(Package::open_bytes(&bytes), Err(PackageError::Refused(_))),
                "{name} should be refused"
            );
        }
    }

    #[test]
    fn a_bad_manifest_is_refused_with_its_field() {
        let bad = GOOD.replace("\"1.0.0\"", "\"one\"");
        let bytes = zip_of(&[(MANIFEST_FILE, bad.as_bytes()), ("index.js", b"1")]);
        match Package::open_bytes(&bytes) {
            Err(PackageError::Manifest(refusal)) => assert_eq!(refusal.field, "version"),
            other => panic!("expected a manifest refusal, got {other:?}"),
        }
    }
}
