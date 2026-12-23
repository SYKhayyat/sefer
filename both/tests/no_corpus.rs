//! The combined build runs with no corpus installed, and says so.
//!
//! This is the last fence of step 2 in the merge plan:
//!
//! > the combined app runs with no corpus and says so.
//!
//! Both halves are asserted here, because either alone passes while the other
//! is broken. The library is asked about an empty directory and must answer
//! with Girsa's own sentence — the one that tells the reader how to get a
//! library (`girsa-fetch`, `girsa-import`, `GIRSA_CORPUS`) rather than a bare
//! "failed". The pen is asked to compile a document in the same process and
//! must print it: a writer with no library installed still has a pen.
//!
//! No window is involved. Step 4 gives the combined build its window; this test
//! pins the behaviour that window will have to show.

use std::path::PathBuf;

/// A scratch directory that exists for the length of one test.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("ksav-both-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a scratch directory");
        Self(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_combined_build_runs_with_no_corpus_and_says_so() {
    let scratch = Scratch::new("no-corpus");
    let corpus = scratch.0.join("corpus");
    let personal = scratch.0.join("personal");
    std::fs::create_dir_all(&corpus).expect("an empty corpus directory");

    // 1 · The library has no shelf and names the absence.
    let opened = both::library::open(&corpus, &personal);
    match opened {
        Err(both::library::ShelfError::NoShelf(at)) => {
            assert!(
                at.contains("corpus"),
                "the refusal names the directory it looked in: {at}"
            );
        }
        Err(other) => panic!("a missing shelf is NoShelf, not {other}"),
        Ok(_) => panic!("an empty directory is not a corpus, and Shelf::open said it was"),
    }

    // 2 · And the sentence a reader gets says what to do about it, through the
    //     same `look` the window uses — not just a refusal word.
    let said = both::library::shelf_sentence(std::slice::from_ref(&corpus));
    for claim in [
        "no shelf found",
        "girsa-fetch",
        "girsa-import",
        "GIRSA_CORPUS",
        corpus.to_str().expect("a UTF-8 scratch path"),
    ] {
        assert!(
            said.contains(claim),
            "the no-corpus sentence no longer says `{claim}`:\n  {said}"
        );
    }
    assert_eq!(
        both::library::shelf_at(std::slice::from_ref(&corpus)).is_err(),
        true,
        "an empty directory is not a shelf"
    );
    assert_eq!(
        both::library::no_shelf_code(),
        "no-shelf",
        "the window matches on this code, so its spelling is load-bearing"
    );

    // 3 · The pen works anyway: no corpus, no index, no library — and Typst
    //     still lays the document out.
    let compiled = both::pen::compile_document("שלום עולם\n");
    assert!(
        compiled.ok,
        "the pen does not need a library to compile:\n{:#?}",
        compiled.diagnostics
    );
    assert!(
        !compiled.pages_svg.is_empty(),
        "a compiled document has at least one page"
    );
    assert!(
        compiled.pdf.is_some(),
        "an export compile carries the PDF bytes"
    );
    assert!(
        both::pen::bundled_font_names()
            .iter()
            .any(|name| name.contains("FrankRuhl")),
        "the pen carries its bundled fonts in the combined build"
    );

    // 4 · The combined build really holds both engines: the library crates the
    //     `library` feature names are all in one list, and the pen compiled
    //     above from the other.
    let linked = both::library::linked_library_crates();
    for need in ["girsa-corpus", "girsa-search", "girsa-lane", "girsa-link"] {
        assert!(
            linked.contains(&need),
            "the combined build names `{need}` among its library crates"
        );
    }
}
