//! The manifests, checked the way the code is.
//!
//! Two facts about this repository are true, load-bearing, and asserted by
//! nothing unless this file does:
//!
//! 1. **A clone of it builds.** The shared crates used to be reached by a
//!    sibling path or, later, a git pin. In the one source tree they live at
//!    `sefer-crates/`, inside this repository, and every `girsa-*` dependency is
//!    a path dependency that resolves there. A path that leaves the repository
//!    is a clone that fails in `cargo metadata`, before a compiler runs.
//!
//! 2. **One product compiles one sefer-crates.** The desktop binary links the
//!    engine and the Tauri shell together, so both manifests must point at the
//!    same `sefer-crates/crates/…` paths. Two copies would give it two
//!    `girsa-post`s — the engine's loopback desk and the shell's deep-link
//!    parser disagreeing about the wire between them.
//!
//! So: every `girsa-*` dependency in Ksav's tree is a path dependency inside
//! this repository, every path exists, the lock files record no git pin for
//! sefer-crates, and the documentation says so. A path restored to a sibling
//! checkout, a git `rev` left behind, or a stale lock file each turn this file
//! red by name.
//!
//! # What this reads and what it does not
//!
//! Line scanning with comments stripped, not a TOML parse — the engine has no
//! toml dependency and adding one to assert five lines would be a worse trade
//! than the parse is worth. The cost is that a dependency written as a
//! multi-line `[dependencies.girsa-post]` table would be invisible here. That is
//! why `every_girsa_dependency_is_accounted_for` counts them: six is the number
//! this tree has, and a fifth own line written in a shape this file cannot read
//! fails the count rather than passing silently.

mod common;

use common::repo::{field, named, normalise, root, uncommented};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Every `Cargo.toml` and `Cargo.lock` under `root`.
///
/// The floor is here rather than in each caller because the callers are loops:
/// an empty list meant a check passed by examining no files at all. `named` is
/// deliberately tolerant of a directory it cannot read; the caller who knows
/// what "none" would mean is the one who gets to say so.
fn manifests(root: &Path, name: &str) -> Vec<PathBuf> {
    let found = named(root, name);
    assert!(
        !found.is_empty(),
        "no {name} anywhere under {} — the walk found nothing, so every rule in \
         this file is about to pass by examining no files at all.",
        root.display(),
    );
    found
}

/// `girsa-source = { … }` — the dependency lines this file is about, as
/// (manifest, crate name, the rest of the line), restricted to Ksav's tree.
fn girsa_lines(root: &Path) -> Vec<(PathBuf, String, String)> {
    let mut out = Vec::new();
    for manifest in manifests(&root.join("ksav"), "Cargo.toml") {
        for line in uncommented(&manifest).lines() {
            let line = line.trim();
            let Some((name, rest)) = line.split_once('=') else {
                continue;
            };
            let name = name.trim();
            if name.starts_with("girsa-") {
                out.push((manifest.clone(), name.to_string(), rest.trim().to_string()));
            }
        }
    }
    out
}

/// The six shared-crate dependency lines Ksav owns, and the five crates they
/// name (girsa-post is named by both the engine and the Tauri shell).
const SHARED: [&str; 5] = [
    "girsa-hebrew",
    "girsa-ksav",
    "girsa-post",
    "girsa-ref",
    "girsa-source",
];

#[test]
fn no_path_dependency_escapes_the_repository() {
    let root = root();
    for manifest in manifests(&root, "Cargo.toml") {
        let dir = manifest.parent().expect("a manifest has a directory");
        for line in uncommented(&manifest).lines() {
            let line = line.trim();
            // `path = "src/lib.rs"` under `[lib]`/`[[bin]]` is a target, not a
            // dependency. Dependency lines are inline tables.
            if !line.contains("path = \"") || !line.contains('{') {
                continue;
            }
            let value = field(line, "path").expect("the path field parses");
            let resolved = normalise(&dir.join(&value));
            assert!(
                resolved.starts_with(&root),
                "{}: `path = \"{value}\"` resolves to {}, outside the repository.\n\
                 A clone would fail in `cargo metadata`, before a compiler runs, naming a\n\
                 directory the reader has never heard of. Depend on a crate inside this\n\
                 repository by path; see the note above the girsa dependencies in\n\
                 ksav/engine/Cargo.toml.",
                manifest.strip_prefix(&root).unwrap_or(&manifest).display(),
                resolved.display(),
            );
        }
    }
}

#[test]
fn every_girsa_dependency_is_accounted_for() {
    let root = root();
    let found = girsa_lines(&root);
    let names: BTreeSet<_> = found.iter().map(|(_, n, _)| n.clone()).collect();

    // engine: hebrew, source, ksav, post, ref. src-tauri: post. Six lines,
    // five crates.
    //
    // `girsa-ref` is the newest, and it was named for the reason its `redirect`
    // module was written: refs travel between the two applications and get
    // stored in Ksav documents, so when upstream re-segments a text the pen is
    // the one holding the old name. Like `girsa-hebrew` before it, it was
    // already in the binary through `girsa-source` and reachable from nothing
    // here.
    assert_eq!(
        found.len(),
        6,
        "expected six girsa dependency lines, found {}: {:?}.\n\
         If a shared crate was added, removed, or rewritten as a \n\
         `[dependencies.girsa-…]` table (which the scan in this file cannot see), \n\
         update this count deliberately — silence here is what let the last one \n\
         through.",
        found.len(),
        found
            .iter()
            .map(|(m, n, _)| format!("{}: {n}", m.strip_prefix(&root).unwrap_or(m).display()))
            .collect::<Vec<_>>(),
    );
    assert_eq!(
        names,
        SHARED
            .iter()
            .map(|s| s.to_string())
            .collect::<BTreeSet<_>>(),
    );
}

#[test]
fn one_product_compiles_one_sefer_crates() {
    let root = root();
    let expected_root = root.join("sefer-crates").join("crates");
    let mut versions = BTreeSet::new();

    for (manifest, name, rest) in girsa_lines(&root) {
        let shown = manifest.strip_prefix(&root).unwrap_or(&manifest).display();
        assert!(
            field(&rest, "git").is_none() && field(&rest, "rev").is_none(),
            "{shown}: {name} is still a git/rev dependency — see the note in \
             ksav/engine/Cargo.toml. The shared crates live at sefer-crates/ \
             in this repository and are reached by path."
        );
        let path = field(&rest, "path").unwrap_or_else(|| {
            panic!("{shown}: {name} has no path — it must point inside this repository")
        });
        let manifest_dir = manifest.parent().expect("a manifest has a directory");
        let resolved = normalise(&manifest_dir.join(&path));
        let expected = expected_root.join(&name);
        assert_eq!(
            resolved,
            expected,
            "{shown}: {name} points at {}, not {} — both manifests must reach \
             the one sefer-crates tree in this repository",
            resolved.display(),
            expected.display(),
        );
        assert!(
            resolved.join("Cargo.toml").is_file(),
            "{shown}: {name} points at {}, which is not a crate directory",
            resolved.display()
        );
        let version = field(&rest, "version")
            .unwrap_or_else(|| panic!("{shown}: {name} has no version requirement"));
        assert!(
            version.starts_with('='),
            "{shown}: {name} requires `{version}`, which is a range, not a pin",
        );
        versions.insert(version);
    }
    assert_eq!(versions.len(), 1, "one version, not {versions:?}");
}

#[test]
fn the_lock_files_record_the_path_dependencies() {
    let root = root();
    let locks = manifests(&root.join("ksav"), "Cargo.lock");
    assert!(!locks.is_empty(), "the lock files are committed");
    let mut seen = 0;
    for lock in locks {
        let body = fs::read_to_string(&lock).expect("a lock file is readable");
        for line in body.lines() {
            let line = line.trim();
            assert!(
                !line.contains("sefer-crates"),
                "{}: a lock file still records a git source for the shared \
                 crates.\nLocked: {line}\nThe manifests reach them by path now, \
                 so run `cargo metadata` (or any build) here to refresh the lock.",
                lock.strip_prefix(&root).unwrap_or(&lock).display(),
            );
            if let Some(name) = line
                .strip_prefix("name = \"")
                .and_then(|rest| rest.strip_suffix('"'))
            {
                if SHARED.contains(&name) {
                    seen += 1;
                }
            }
        }
    }
    // Cargo.lock is target-independent, so the wasm tree records the shared
    // crates too even though `cfg(not(target_arch = "wasm32"))` keeps them out
    // of the build. Three trees, and each records at least one: a lock file
    // that recorded none would mean a stale checkout.
    assert!(
        seen >= SHARED.len(),
        "only {seen} locked shared-crate entries across the Ksav lock files — \
         expected every Ksav tree to record the path dependencies"
    );
}

#[test]
fn the_dependency_is_documented() {
    let root = root();
    let readme = root.join("ksav").join("README.md");
    let text = fs::read_to_string(&readme).expect("ksav/README.md exists");
    let design_text =
        fs::read_to_string(root.join("ksav").join("DESIGN.md")).expect("ksav/DESIGN.md exists");

    // The README must say there is a shared crate tree, and say where the rest
    // of the story is. The detail moved to `DESIGN.md` when the README was
    // split (903 lines, two to one against the reader who came to use the
    // thing), and this assertion followed it rather than being relaxed.
    for claim in ["## The shared crates", "sefer-crates", "DESIGN.md"] {
        assert!(
            text.contains(claim),
            "ksav/README.md no longer mentions `{claim}`. The shared crates are \
             part of this source tree; a reader who does not know that finds out \
             from a cargo error message.",
        );
    }
    // And the page it sends them to carries what they have to do about it.
    for claim in [
        "## The shared crates",
        ".cargo/config.toml.example",
        "path = \"../../sefer-crates/crates/",
    ] {
        assert!(
            design_text.contains(claim),
            "ksav/DESIGN.md no longer mentions `{claim}`. The README sends the \n\
             reader here for exactly that.",
        );
    }

    let example = root.join(".cargo").join("config.toml.example");
    assert!(
        example.exists(),
        ".cargo/config.toml.example is the note the README/DESIGN point at",
    );
    // And it must not have been committed as the live file, which would put a
    // machine-local path override back in front of the path dependencies.
    assert!(
        !root.join(".cargo").join("config.toml").exists() || is_ignored(&root),
        ".cargo/config.toml exists and is not ignored — it could change the \
         dependency graph for a checkout that only meant to restore the shared crates",
    );
}

/// Whether git is ignoring the local override. If git is not available (a
/// tarball, a vendored build), the question cannot be answered and the check
/// above passes on the file's absence alone.
fn is_ignored(root: &Path) -> bool {
    std::process::Command::new("git")
        .args(["check-ignore", "-q", ".cargo/config.toml"])
        .current_dir(root)
        .status()
        .map(|s| s.success())
        .unwrap_or(true)
}
