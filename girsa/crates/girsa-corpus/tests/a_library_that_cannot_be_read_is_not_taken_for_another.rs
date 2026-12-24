//! A `library.json` that exists and cannot be read is not a tree that says
//! nothing.
//!
//! `Library::at` treated every read failure as the file being absent and fell
//! through to `the_otzaria_library`, which recognises Sivan22's tree by its
//! `metadata.json` and stamps every work in it with edition `Otzaria` and that
//! project's provenance. A declaration torn mid-character — a crash, a bad
//! download — was therefore less honest than a declaration that parsed and
//! named the wrong thing: it was silently replaced by a different sefer's
//! provenance, with `trouble()` returning nothing for the importer to be loud
//! about.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::path::PathBuf;

use girsa_corpus::work::Library;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("girsa-library-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("אוצריא")).unwrap();
    dir
}

#[test]
fn an_unreadable_declaration_is_trouble_and_not_otzarias_library() {
    let root = scratch("unreadable");
    // Everything that would make this tree look like Sivan22's own.
    std::fs::write(root.join("metadata.json"), "[]").unwrap();
    // A torn multi-byte character: the declaration is there, and could not be
    // read.
    std::fs::write(root.join("library.json"), b"{\"edition\":\"\xd7").unwrap();

    let library = Library::at(&root);
    assert!(
        library.trouble().is_some(),
        "a declaration that could not be read was treated as no declaration at all"
    );
    assert!(
        library.version().is_none(),
        "the tree was recognised as somebody else's library: {:?}",
        library.version()
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn an_unreadable_versions_sidecar_is_trouble_rather_than_no_versions() {
    let root = scratch("versions-unreadable");
    std::fs::write(
        root.join("library.json"),
        r#"{"edition":"OtzarLib","provenance":"https://example.invalid"}"#,
    )
    .unwrap();
    std::fs::write(root.join("versions.json"), b"{\"\xd7").unwrap();

    let library = Library::at(&root);
    assert!(
        library.trouble().is_some(),
        "a sidecar that could not be read was treated as no sidecar at all"
    );
    let _ = std::fs::remove_dir_all(&root);
}
