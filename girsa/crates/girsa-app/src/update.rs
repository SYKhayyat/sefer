//! Installing a newer Girsa from a folder carried by hand — a USB stick, say.
//!
//! # What this is and what it is not
//!
//! [`crate::newer`] answers *is there a newer release* and stops, because
//! downloading and running what the network sent would need a signature
//! checked against a key this build trusts. This is the other half of that
//! promise for a machine with no usable network: a folder somebody prepared
//! from a release, holding an installer, a manifest, and an Ed25519 signature
//! over that manifest, verified against a public key **compiled into this
//! build**.
//!
//! Nothing here opens a socket, fetches a URL, or invents cryptography. The
//! signature is checked by `ring`, already in the tree through `rustls`, and
//! the hash is `ring`'s SHA-256. What this module contributes is the order of
//! the checks, and the refusals.
//!
//! # The order, because the order is the design
//!
//! 1. **The key compiled in.** With no public key configured the answer to
//!    every folder is *refused*, before a byte is read. That is stated in the
//!    refusal itself ([`UpdateError::NoKey`]) rather than looking like a bad
//!    signature, because a build that cannot verify anything must not look
//!    like a build that tried.
//! 2. **The signature**, over the manifest's exact bytes, before the manifest
//!    is parsed. Anything not signed by the compiled-in key is refused whether
//!    or not its JSON looks reasonable — a manifest is untrusted input until
//!    the signature says otherwise.
//! 3. **The manifest**, now trusted: its format, its platform, its version.
//!    The version has to be **strictly newer** than the one running (asked
//!    with [`crate::newer::is_newer`], the same number-by-number comparison the
//!    update check uses) so an older installer — or the one already installed —
//!    is refused, and the platform has to be this one so a stick carrying
//!    another system's files is refused by name.
//! 4. **The file**: a plain name in the same folder (never a path that leaves
//!    it), an installer kind this platform's own installer opens, and bytes
//!    whose SHA-256 is the one the signed manifest names.
//! 5. **The hand-off.** The installer is started the way the platform starts
//!    one: `msiexec /i` for a Windows `.msi`, the `.exe` itself for NSIS, `open`
//!    for a macOS `.dmg`/`.pkg`, `xdg-open` for a Linux `.deb`/`.AppImage`.
//!    Nothing is written to the system by this code; the platform installer
//!    does the installing, which is why this says *hands off* rather than
//!    *installs*.
//!
//! # The files in the folder
//!
//! `girsa-update-<target>.json` is the manifest, `girsa-update-<target>.json.sig`
//! is the signature as 128 hex characters, and the installer the manifest
//! names sits beside them:
//!
//! ```json
//! {
//!   "format": 1,
//!   "version": "0.2.0",
//!   "target": "linux-x86_64",
//!   "file": "Girsa_0.2.0_amd64.AppImage",
//!   "sha256": "…64 lowercase hex characters…"
//! }
//! ```
//!
//! `target` is the release workflow's matrix slug — `windows-x86_64`,
//! `macos-arm64`, `linux-x86_64` — and [`current_target`] is the same spelling
//! for the build that is running. The signature covers the exact manifest
//! bytes, the manifest binds the version, the platform and the installer's
//! hash, and the hash binds the installer. A signature over nothing but a
//! version could be moved from one file to another; this one cannot.
//!
//! # No key, no update
//!
//! [`RELEASE_PUBLIC_KEY_HEX`] is empty in this checkout. The release key is a
//! piece of the release process and not of this repository — the owner creates
//! it, keeps the private half in the CI secret `GIRSA_RELEASE_SIGNING_KEY`,
//! and pastes the 64-character public half here (the steps are in
//! `docs/updating-the-app.md`). Until then every call to [`verify_in`] or
//! [`apply_in`] refuses everything and says why.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ring::digest::{digest, SHA256};
use ring::signature::{UnparsedPublicKey, ED25519};

/// The Ed25519 public key release installers are signed with, as 64 hex
/// characters. Empty until the owner creates the release key and pastes its
/// public half here — see `docs/updating-the-app.md`.
///
/// **An empty value refuses every update.** It is never treated as *trust
/// anything*; it is the one configuration in which nothing can be verified at
/// all, and [`verify_in`] refuses everything with [`UpdateError::NoKey`].
pub const RELEASE_PUBLIC_KEY_HEX: &str = "";

/// The product's version, read from the one file that names it for the
/// installer. The three places that state it are held equal by
/// `manifests.rs::the_version_is_the_same_number_everywhere`; this reads the
/// same number the shell binary reports, so the offline updater and the window
/// compare against the same version.
const APP_CONF: &str = include_str!("../../../app/src-tauri/tauri.conf.json");

/// The only manifest format this reads. A newer format is refused by number
/// rather than guessed at.
const FORMAT: u32 = 1;

/// A signed release manifest: what the signature in `.json.sig` covers.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Release {
    /// Always [`FORMAT`] for a manifest this build reads.
    pub format: u32,
    /// The version the installer carries, e.g. `0.2.0`.
    pub version: String,
    /// The platform slug the installer is for, e.g. `linux-x86_64`.
    pub target: String,
    /// The installer's file name, in the manifest's own folder.
    pub file: String,
    /// The installer's SHA-256, hex.
    pub sha256: String,
}

/// A bundle that passed every check in [`verify_in`]: the manifest, and the
/// installer on disk whose bytes match the hash the manifest signed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verified {
    /// What was signed and verified.
    pub release: Release,
    /// Where the verified installer is.
    pub installer: PathBuf,
}

/// What [`apply_in`] did: the verified release, and the command it handed the
/// installer to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Applied {
    /// What was signed and verified.
    pub release: Release,
    /// Where the verified installer is.
    pub installer: PathBuf,
    /// The platform installer command that was started, as a line a person can
    /// read or run by hand.
    pub handed_to: String,
}

/// Why an update folder was refused, or could not be handed off.
#[derive(Debug, thiserror::Error)]
pub enum UpdateError {
    #[error(
        "this build has no release signing key compiled in \
         (RELEASE_PUBLIC_KEY_HEX is empty), so every update is refused and \
         nothing was installed"
    )]
    NoKey,
    #[error(
        "the release signing key compiled into this build is not a 32-byte \
         Ed25519 public key in hex: {0}"
    )]
    BadKey(String),
    #[error("{path} could not be read: {why}")]
    Unreadable { path: String, why: String },
    #[error(
        "there is no update for {target} in {folder}: expected {manifest} and \
         its .sig beside it"
    )]
    NoManifest {
        folder: String,
        target: String,
        manifest: String,
    },
    #[error(
        "the update manifest for {target} is not signed by the key compiled \
         into this build"
    )]
    BadSignature { target: String },
    #[error("the update manifest is not the JSON this updater reads: {0}")]
    UnreadableManifest(String),
    #[error("the update manifest is format {found}, and this build reads format {expected}")]
    UnknownFormat { found: u32, expected: u32 },
    #[error("the update is for {offered}, and this is {here}: refusing another platform's file")]
    WrongTarget { offered: String, here: String },
    #[error(
        "the update is version {offered}, which is not newer than the running \
         {running}: refusing"
    )]
    NotNewer { offered: String, running: String },
    #[error("the manifest names {0:?}, which is not a plain file name in its folder: refusing")]
    UnsafeFile(String),
    #[error("{file} is not an installer this platform opens (expected one of {expected})")]
    WrongKind { file: String, expected: String },
    #[error("the manifest names {file}, and it is not in {folder}")]
    MissingInstaller { file: String, folder: String },
    #[error(
        "{file} is not the file the signed manifest names: expected sha256 \
         {expected}, got {got}"
    )]
    HashMismatch {
        file: String,
        expected: String,
        got: String,
    },
    #[error("this updater does not know how to hand an installer to {0}")]
    UnsupportedTarget(String),
    #[error("could not start the installer {installer}: {why}. Run it by hand: {program}")]
    Handoff {
        installer: String,
        program: String,
        why: String,
    },
}

/// The version this product reports, read out of `app/src-tauri/tauri.conf.json`
/// at compile time so it cannot drift from the shell's own version.
#[must_use]
pub fn app_version() -> Option<String> {
    let conf: serde_json::Value = serde_json::from_str(APP_CONF).ok()?;
    conf.get("version")
        .and_then(serde_json::Value::as_str)
        .map(str::to_string)
}

/// The platform slug of the build that is running, in the release workflow's
/// spelling. A platform with no published installer today (`macos-x86_64`,
/// `linux-aarch64`) still has a slug of its own and will be refused a bundle
/// built for another one.
#[must_use]
pub fn current_target() -> &'static str {
    if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        "windows-x86_64"
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        "macos-arm64"
    } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        "macos-x86_64"
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        "linux-x86_64"
    } else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
        "linux-aarch64"
    } else {
        "unknown"
    }
}

/// The manifest's file name for a platform slug.
#[must_use]
pub fn manifest_name(target: &str) -> String {
    format!("girsa-update-{target}.json")
}

/// Verify the update in `folder` against the key compiled into this build and
/// the version this product reports.
///
/// # Errors
///
/// Every refusal in [`UpdateError`], in the order the module comment gives.
pub fn verify_in(folder: &Path, running: &str) -> Result<Verified, UpdateError> {
    verify_from(folder, running, current_target(), RELEASE_PUBLIC_KEY_HEX)
}

/// Verify the update in `folder`, then hand the installer to the platform's
/// own installer. Nothing is written to the system by this function; the
/// installer it starts does that.
///
/// # Errors
///
/// Every refusal [`verify_in`] can make, and [`UpdateError::Handoff`] if the
/// platform installer cannot be started — in which case the refusal names the
/// command so it can be run by hand.
pub fn apply_in(folder: &Path, running: &str) -> Result<Applied, UpdateError> {
    let verified = verify_in(folder, running)?;
    let (mut command, said) = launch_command(current_target(), &verified.installer)?;
    command.spawn().map_err(|e| UpdateError::Handoff {
        installer: verified.installer.display().to_string(),
        program: said.clone(),
        why: e.to_string(),
    })?;
    Ok(Applied {
        release: verified.release,
        installer: verified.installer,
        handed_to: said,
    })
}

/// The whole check, with the key and platform passed in so the tests can give
/// a throwaway key and a platform this machine is not. Private on purpose:
/// every caller outside this module goes through [`verify_in`], which can only
/// use the key compiled in.
fn verify_from(
    folder: &Path,
    running: &str,
    target: &str,
    public_key_hex: &str,
) -> Result<Verified, UpdateError> {
    let key = decode_key(public_key_hex)?;
    let manifest_path = folder.join(manifest_name(target));
    let signature_path = folder.join(format!("{}.sig", manifest_name(target)));
    if !manifest_path.is_file() || !signature_path.is_file() {
        return Err(UpdateError::NoManifest {
            folder: folder.display().to_string(),
            target: target.to_string(),
            manifest: manifest_name(target),
        });
    }

    let manifest_bytes = read_file(&manifest_path)?;
    let signature_bytes = read_file(&signature_path)?;
    let signature_text =
        std::str::from_utf8(&signature_bytes).map_err(|_| UpdateError::BadSignature {
            target: target.to_string(),
        })?;
    let signature = unhex(signature_text)
        .filter(|bytes| bytes.len() == 64)
        .ok_or_else(|| UpdateError::BadSignature {
            target: target.to_string(),
        })?;
    UnparsedPublicKey::new(&ED25519, key.as_slice())
        .verify(&manifest_bytes, &signature)
        .map_err(|_| UpdateError::BadSignature {
            target: target.to_string(),
        })?;

    let release: Release = serde_json::from_slice(&manifest_bytes)
        .map_err(|e| UpdateError::UnreadableManifest(e.to_string()))?;
    if release.format != FORMAT {
        return Err(UpdateError::UnknownFormat {
            found: release.format,
            expected: FORMAT,
        });
    }
    if release.target != target {
        return Err(UpdateError::WrongTarget {
            offered: release.target,
            here: target.to_string(),
        });
    }
    if !crate::newer::is_newer(&release.version, running) {
        return Err(UpdateError::NotNewer {
            offered: release.version,
            running: running.to_string(),
        });
    }
    if !is_plain_file_name(&release.file) {
        return Err(UpdateError::UnsafeFile(release.file));
    }
    let extensions = installer_extensions(target)?;
    let dotted = format!(".{}", release.file.to_ascii_lowercase());
    if !extensions.iter().any(|ext| dotted.ends_with(*ext)) {
        return Err(UpdateError::WrongKind {
            file: release.file,
            expected: extensions.join(", "),
        });
    }

    let installer = folder.join(&release.file);
    let bytes = match fs::read(&installer) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(UpdateError::MissingInstaller {
                file: release.file,
                folder: folder.display().to_string(),
            });
        }
        Err(e) => {
            return Err(UpdateError::Unreadable {
                path: installer.display().to_string(),
                why: e.to_string(),
            });
        }
    };
    let found = digest(&SHA256, &bytes);
    let got = as_hex(found.as_ref());
    if !got.eq_ignore_ascii_case(release.sha256.trim()) {
        return Err(UpdateError::HashMismatch {
            file: release.file,
            expected: release.sha256,
            got,
        });
    }
    Ok(Verified { release, installer })
}

/// The 32-byte public key, or the refusal that says there is none to check
/// against.
fn decode_key(public_key_hex: &str) -> Result<Vec<u8>, UpdateError> {
    let text = public_key_hex.trim();
    if text.is_empty() {
        return Err(UpdateError::NoKey);
    }
    let bytes = unhex(text).ok_or_else(|| UpdateError::BadKey("not hex".to_string()))?;
    if bytes.len() != 32 {
        return Err(UpdateError::BadKey(format!(
            "{} bytes, not 32",
            bytes.len()
        )));
    }
    Ok(bytes)
}

/// The installer extensions the platform's own installer opens, lowercased.
fn installer_extensions(target: &str) -> Result<&'static [&'static str], UpdateError> {
    if target.starts_with("windows") {
        Ok(&[".exe", ".msi"])
    } else if target.starts_with("macos") {
        Ok(&[".dmg", ".pkg"])
    } else if target.starts_with("linux") {
        Ok(&[".deb", ".appimage"])
    } else {
        Err(UpdateError::UnsupportedTarget(target.to_string()))
    }
}

/// The command that hands an installer to the platform. A pure decision so the
/// test can check each platform's command without starting one.
fn launch_command(target: &str, installer: &Path) -> Result<(Command, String), UpdateError> {
    let extension = installer
        .extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    let expected = installer_extensions(target)?;
    let dotted = format!(".{extension}");
    if !expected.contains(&dotted.as_str()) {
        return Err(UpdateError::WrongKind {
            file: installer.display().to_string(),
            expected: expected.join(", "),
        });
    }
    let command = match extension.as_str() {
        "msi" => {
            let mut command = Command::new("msiexec");
            command.arg("/i").arg(installer);
            command
        }
        "exe" => Command::new(installer),
        "dmg" | "pkg" => {
            let mut command = Command::new("open");
            command.arg(installer);
            command
        }
        "deb" | "appimage" => {
            let mut command = Command::new("xdg-open");
            command.arg(installer);
            command
        }
        _ => {
            return Err(UpdateError::WrongKind {
                file: installer.display().to_string(),
                expected: expected.join(", "),
            });
        }
    };
    let said = describe(&command);
    Ok((command, said))
}

/// A command as the line a person could run by hand.
///
/// Each part is quoted when it holds whitespace or a character a shell would
/// read as syntax. The installer is on a USB stick the reader labelled, often
/// in a folder with spaces in its name — `C:\\My USB\\Girsa Setup.exe` on
/// Windows — and an unquoted line naming it is not a line that can be run.
fn describe(command: &Command) -> String {
    let mut parts = vec![quoted(&command.get_program().to_string_lossy())];
    for arg in command.get_args() {
        parts.push(quoted(&arg.to_string_lossy()));
    }
    parts.join(" ")
}

/// One part of a command line, quoted when it would otherwise split or be read
/// as syntax.
fn quoted(part: &str) -> String {
    let needs = part.is_empty()
        || part.chars().any(|c| {
            c.is_whitespace()
                || matches!(
                    c,
                    '"' | '\''
                        | '&'
                        | '|'
                        | '<'
                        | '>'
                        | '^'
                        | '('
                        | ')'
                        | '%'
                        | '!'
                        | ';'
                        | '$'
                        | '`'
                )
        });
    if needs {
        format!("\"{}\"", part.replace('"', "\\\""))
    } else {
        part.to_string()
    }
}

/// Whether a manifest's `file` is one name in the folder — no separator, no
/// drive letter, not the directory itself.
fn is_plain_file_name(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\', ':'])
}

fn read_file(path: &Path) -> Result<Vec<u8>, UpdateError> {
    fs::read(path).map_err(|e| UpdateError::Unreadable {
        path: path.display().to_string(),
        why: e.to_string(),
    })
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    let trimmed = text.trim();
    if trimmed.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(trimmed.len() / 2);
    for pair in trimmed.as_bytes().chunks_exact(2) {
        out.push((digit(pair[0])? << 4) | digit(pair[1])?);
    }
    Some(out)
}

fn digit(c: u8) -> Option<u8> {
    if c.is_ascii_digit() {
        Some(c - b'0')
    } else if (b'a'..=b'f').contains(&c) {
        Some(c - b'a' + 10)
    } else if (b'A'..=b'F').contains(&c) {
        Some(c - b'A' + 10)
    } else {
        None
    }
}

fn as_hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        out.push(char::from(DIGITS[usize::from(byte >> 4)]));
        out.push(char::from(DIGITS[usize::from(byte & 0x0f)]));
    }
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use ring::signature::KeyPair;

    /// A throwaway key made inside the test and never stored anywhere. The
    /// release key is the owner's and is never generated by this suite.
    fn throwaway_key() -> (ring::signature::Ed25519KeyPair, String) {
        let rng = ring::rand::SystemRandom::new();
        let pkcs8 = ring::signature::Ed25519KeyPair::generate_pkcs8(&rng)
            .expect("a throwaway Ed25519 key is generated");
        let pair = ring::signature::Ed25519KeyPair::from_pkcs8(pkcs8.as_ref())
            .expect("the throwaway key reads back");
        let public = as_hex(pair.public_key().as_ref());
        (pair, public)
    }

    fn manifest_for(target: &str, version: &str, file: &str, bytes: &[u8]) -> serde_json::Value {
        let found = digest(&SHA256, bytes);
        serde_json::json!({
            "format": FORMAT,
            "version": version,
            "target": target,
            "file": file,
            "sha256": as_hex(found.as_ref()),
        })
    }

    /// Write a manifest named for `named_for` and its signature, signed by a
    /// throwaway key. Returns the folder and the public key's hex.
    fn signed_folder(
        name: &str,
        named_for: &str,
        manifest: &serde_json::Value,
    ) -> (PathBuf, String) {
        let (pair, public) = throwaway_key();
        let folder = crate::shelf::tests::scratch(name);
        fs::create_dir_all(&folder).expect("the scratch folder is made");
        let manifest_bytes = serde_json::to_vec(manifest).expect("the manifest serializes");
        fs::write(folder.join(manifest_name(named_for)), &manifest_bytes)
            .expect("the manifest is written");
        let signature = pair.sign(&manifest_bytes);
        fs::write(
            folder.join(format!("{}.sig", manifest_name(named_for))),
            format!("{}\n", as_hex(signature.as_ref())),
        )
        .expect("the signature is written");
        (folder, public)
    }

    fn put_installer(folder: &Path, file_name: &str, bytes: &[u8]) {
        let path = folder.join(file_name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("the installer's folder is made");
        }
        fs::write(path, bytes).expect("the installer is written");
    }

    #[test]
    fn a_signed_update_for_a_newer_version_verifies_and_names_its_installer() {
        let bytes = b"an installer nobody runs";
        let manifest = manifest_for("linux-x86_64", "0.2.0", "Girsa_0.2.0_amd64.AppImage", bytes);
        let (folder, public) = signed_folder("girsa-update-newer", "linux-x86_64", &manifest);
        put_installer(&folder, "Girsa_0.2.0_amd64.AppImage", bytes);

        let verified = verify_from(&folder, "0.1.2", "linux-x86_64", &public)
            .expect("the signed update verifies");
        assert_eq!(verified.release.version, "0.2.0");
        assert_eq!(verified.release.target, "linux-x86_64");
        assert_eq!(
            verified.installer,
            folder.join("Girsa_0.2.0_amd64.AppImage")
        );
        assert_eq!(
            manifest_name("linux-x86_64"),
            "girsa-update-linux-x86_64.json"
        );
        assert!(app_version().is_some());
    }

    #[test]
    fn with_no_key_compiled_in_every_update_is_refused_and_the_refusal_says_so() {
        let bytes = b"an installer nobody runs";
        let manifest = manifest_for("linux-x86_64", "0.2.0", "Girsa_0.2.0_amd64.AppImage", bytes);
        let (folder, _public) = signed_folder("girsa-update-no-key", "linux-x86_64", &manifest);
        put_installer(&folder, "Girsa_0.2.0_amd64.AppImage", bytes);

        let refused = verify_from(&folder, "0.1.2", "linux-x86_64", "")
            .expect_err("with no key nothing verifies");
        assert!(matches!(&refused, UpdateError::NoKey));
        let said = refused.to_string();
        assert!(
            said.contains("no release signing key compiled in"),
            "the refusal has to say there is no key: {said}"
        );

        let malformed = verify_from(&folder, "0.1.2", "linux-x86_64", "not-a-key")
            .expect_err("a key that is not a key refuses everything");
        assert!(matches!(malformed, UpdateError::BadKey(_)));
    }

    #[test]
    fn the_key_compiled_in_is_either_empty_or_thirty_two_bytes_of_hex() {
        let configured = RELEASE_PUBLIC_KEY_HEX.trim();
        if !configured.is_empty() {
            let bytes = unhex(configured).expect("RELEASE_PUBLIC_KEY_HEX is hex");
            assert_eq!(
                bytes.len(),
                32,
                "RELEASE_PUBLIC_KEY_HEX has to be the 32-byte Ed25519 public key"
            );
        }
    }

    #[test]
    fn a_manifest_changed_after_signing_is_refused() {
        let bytes = b"an installer nobody runs";
        let manifest = manifest_for("linux-x86_64", "0.2.0", "Girsa_0.2.0_amd64.AppImage", bytes);
        let (folder, public) = signed_folder("girsa-update-tampered", "linux-x86_64", &manifest);
        put_installer(&folder, "Girsa_0.2.0_amd64.AppImage", bytes);

        let changed = manifest_for("linux-x86_64", "9.9.9", "Girsa_0.2.0_amd64.AppImage", bytes);
        fs::write(
            folder.join(manifest_name("linux-x86_64")),
            serde_json::to_vec(&changed).expect("the changed manifest serializes"),
        )
        .expect("the changed manifest is written");

        let refused = verify_from(&folder, "0.1.2", "linux-x86_64", &public)
            .expect_err("a changed manifest is a bad signature");
        assert!(matches!(refused, UpdateError::BadSignature { .. }));
    }

    #[test]
    fn a_signature_from_another_key_is_refused() {
        let bytes = b"an installer nobody runs";
        let manifest = manifest_for("linux-x86_64", "0.2.0", "Girsa_0.2.0_amd64.AppImage", bytes);
        let (folder, _signed_by) =
            signed_folder("girsa-update-other-key", "linux-x86_64", &manifest);
        put_installer(&folder, "Girsa_0.2.0_amd64.AppImage", bytes);
        let (_pair, another_key) = throwaway_key();

        let refused = verify_from(&folder, "0.1.2", "linux-x86_64", &another_key)
            .expect_err("a signature from another key is not ours");
        assert!(matches!(refused, UpdateError::BadSignature { .. }));
    }

    #[test]
    fn a_version_that_is_not_newer_is_refused() {
        let bytes = b"an installer nobody runs";
        let same = manifest_for("linux-x86_64", "0.1.2", "Girsa_0.1.2_amd64.AppImage", bytes);
        let (folder, public) = signed_folder("girsa-update-same", "linux-x86_64", &same);
        put_installer(&folder, "Girsa_0.1.2_amd64.AppImage", bytes);

        let refused = verify_from(&folder, "0.1.2", "linux-x86_64", &public)
            .expect_err("the version already running is not newer");
        assert!(matches!(
            &refused,
            UpdateError::NotNewer { offered, running }
                if offered.as_str() == "0.1.2" && running.as_str() == "0.1.2"
        ));

        let older = manifest_for("linux-x86_64", "0.1.1", "Girsa_0.1.1_amd64.AppImage", bytes);
        let (folder, public) = signed_folder("girsa-update-older", "linux-x86_64", &older);
        put_installer(&folder, "Girsa_0.1.1_amd64.AppImage", bytes);
        let refused = verify_from(&folder, "0.1.2", "linux-x86_64", &public)
            .expect_err("an older version is refused");
        assert!(matches!(
            &refused,
            UpdateError::NotNewer { offered, running }
                if offered.as_str() == "0.1.1" && running.as_str() == "0.1.2"
        ));
    }

    #[test]
    fn another_platforms_manifest_is_refused() {
        let bytes = b"an installer nobody runs";
        let manifest = manifest_for(
            "windows-x86_64",
            "0.2.0",
            "Girsa_0.2.0_x64-setup.exe",
            bytes,
        );
        // Named for Linux so the Linux build finds it and has to refuse what
        // the signed content says it is.
        let (folder, public) =
            signed_folder("girsa-update-wrong-target", "linux-x86_64", &manifest);
        put_installer(&folder, "Girsa_0.2.0_x64-setup.exe", bytes);

        let refused = verify_from(&folder, "0.1.2", "linux-x86_64", &public)
            .expect_err("another platform's manifest is refused");
        assert!(matches!(
            &refused,
            UpdateError::WrongTarget { offered, here }
                if offered.as_str() == "windows-x86_64" && here.as_str() == "linux-x86_64"
        ));
    }

    #[test]
    fn a_folder_with_no_manifest_for_this_platform_is_refused() {
        let folder = crate::shelf::tests::scratch("girsa-update-empty");
        fs::create_dir_all(&folder).expect("the scratch folder is made");
        let (_pair, public) = throwaway_key();
        let refused = verify_from(&folder, "0.1.2", "linux-x86_64", &public)
            .expect_err("an empty folder has no update");
        assert!(matches!(&refused, UpdateError::NoManifest { .. }));
        assert!(refused
            .to_string()
            .contains("girsa-update-linux-x86_64.json"));
    }

    #[test]
    fn an_installer_whose_bytes_are_not_the_signed_ones_is_refused() {
        let signed = b"the installer we signed";
        let manifest = manifest_for(
            "linux-x86_64",
            "0.2.0",
            "Girsa_0.2.0_amd64.AppImage",
            signed,
        );
        let (folder, public) = signed_folder("girsa-update-hash", "linux-x86_64", &manifest);
        put_installer(
            &folder,
            "Girsa_0.2.0_amd64.AppImage",
            b"something else entirely",
        );

        let refused = verify_from(&folder, "0.1.2", "linux-x86_64", &public)
            .expect_err("bytes that are not the signed ones are refused");
        assert!(matches!(&refused, UpdateError::HashMismatch { .. }));
        let said = refused.to_string();
        assert!(
            said.contains("sha256"),
            "the refusal names the hashes: {said}"
        );
    }

    #[test]
    fn a_manifest_cannot_name_a_file_out_of_its_folder() {
        let bytes = b"an installer nobody runs";
        let manifest = manifest_for("windows-x86_64", "0.2.0", "../escape.exe", bytes);
        let (folder, public) = signed_folder("girsa-update-escape", "windows-x86_64", &manifest);

        let refused = verify_from(&folder, "0.1.2", "windows-x86_64", &public)
            .expect_err("a path that leaves the folder is refused");
        assert!(matches!(refused, UpdateError::UnsafeFile(_)));
    }

    #[test]
    fn a_manifest_without_its_installer_is_refused() {
        let bytes = b"an installer nobody runs";
        let manifest = manifest_for("linux-x86_64", "0.2.0", "Girsa_0.2.0_amd64.AppImage", bytes);
        let (folder, public) = signed_folder("girsa-update-missing", "linux-x86_64", &manifest);

        let refused = verify_from(&folder, "0.1.2", "linux-x86_64", &public)
            .expect_err("the installer named by the manifest has to be there");
        assert!(matches!(refused, UpdateError::MissingInstaller { .. }));
    }

    #[test]
    fn an_installer_of_a_kind_this_platform_does_not_open_is_refused() {
        let bytes = b"an installer nobody runs";
        let manifest = manifest_for("linux-x86_64", "0.2.0", "Girsa_0.2.0_x64-setup.exe", bytes);
        let (folder, public) = signed_folder("girsa-update-kind", "linux-x86_64", &manifest);
        put_installer(&folder, "Girsa_0.2.0_x64-setup.exe", bytes);

        let refused = verify_from(&folder, "0.1.2", "linux-x86_64", &public)
            .expect_err("a Windows installer on Linux is refused");
        assert!(matches!(refused, UpdateError::WrongKind { .. }));
    }

    #[test]
    fn the_handoff_is_the_platforms_own_installer() {
        let appimage = Path::new("/media/usb/Girsa_0.2.0_amd64.AppImage");
        let (linux, said) = launch_command("linux-x86_64", appimage).expect("Linux hands off");
        assert_eq!(linux.get_program().to_string_lossy(), "xdg-open");
        assert_eq!(
            linux
                .get_args()
                .map(|arg| arg.to_string_lossy().into_owned())
                .collect::<Vec<_>>(),
            vec![appimage.to_string_lossy().into_owned()]
        );
        assert!(said.contains("xdg-open"));

        let deb = Path::new("/media/usb/Girsa_0.2.0_amd64.deb");
        let (linux, _) = launch_command("linux-x86_64", deb).expect("a .deb hands off");
        assert_eq!(linux.get_program().to_string_lossy(), "xdg-open");

        let msi = Path::new("/media/usb/Girsa_0.2.0_x64_en-US.msi");
        let (windows, _) = launch_command("windows-x86_64", msi).expect("Windows msi runs");
        assert_eq!(windows.get_program().to_string_lossy(), "msiexec");
        assert_eq!(
            windows
                .get_args()
                .map(|arg| arg.to_string_lossy().into_owned())
                .collect::<Vec<_>>(),
            vec!["/i".to_string(), msi.to_string_lossy().into_owned()]
        );

        let exe = Path::new("/media/usb/Girsa_0.2.0_x64-setup.exe");
        let (windows, _) = launch_command("windows-x86_64", exe).expect("Windows exe runs");
        assert_eq!(
            windows.get_program().to_string_lossy(),
            exe.to_string_lossy()
        );
        assert_eq!(windows.get_args().count(), 0);

        let dmg = Path::new("/media/usb/Girsa_0.2.0_aarch64.dmg");
        let (macos, _) = launch_command("macos-arm64", dmg).expect("macOS opens the dmg");
        assert_eq!(macos.get_program().to_string_lossy(), "open");
        assert_eq!(
            macos
                .get_args()
                .map(|arg| arg.to_string_lossy().into_owned())
                .collect::<Vec<_>>(),
            vec![dmg.to_string_lossy().into_owned()]
        );

        let wrong = Path::new("/media/usb/Girsa_0.2.0_x64-setup.exe");
        assert!(matches!(
            launch_command("macos-arm64", wrong),
            Err(UpdateError::WrongKind { .. })
        ));
        assert!(matches!(
            launch_command("plan9", appimage),
            Err(UpdateError::UnsupportedTarget(_))
        ));
    }

    #[test]
    fn a_hand_over_in_a_folder_with_spaces_is_quoted_and_the_failure_names_it_once() {
        let installer = Path::new("C:\\כונן נייד\\My USB\\Girsa_0.2.0_x64-setup.exe");
        let (_command, said) =
            launch_command("windows-x86_64", installer).expect("Windows runs the exe");
        let quoted = said.contains(&format!("\"{}\"", installer.display()));

        let refused = UpdateError::Handoff {
            installer: installer.display().to_string(),
            program: said.clone(),
            why: "The system cannot find the file specified.".to_string(),
        };
        let message = refused.to_string();
        let runs = message.ends_with(&format!("Run it by hand: {said}"));
        assert!(
            quoted && runs,
            "the hand-over line is not a line that can be run by hand (quoted={quoted}, \
             installer named once={runs}): said={said:?}; message={message:?}"
        );

        let msi = Path::new("C:\\כונן נייד\\My USB\\Girsa_0.2.0_x64_en-US.msi");
        let (_command, said_msi) =
            launch_command("windows-x86_64", msi).expect("Windows runs the msi");
        assert!(
            said_msi.contains(&format!("\"{}\"", msi.display())),
            "the installer argument of msiexec is not quoted: {said_msi}"
        );
    }
}
