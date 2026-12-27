//! A text-scan instrument returns the page that was asked for, not all of it.
//!
//! Notarikon and dilug read a sefer's text instead of the index, but they are
//! still results a reader pages through. Ignoring `Paging` returned every hit
//! for every page, so the second page repeated the first and a large scan put
//! the whole list in one response.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

use girsa_corpus::import;
use girsa_corpus::work::{Source, Work};
use girsa_ref::resolve::Context;
use girsa_search::bar::{Answer, Bar};
use girsa_search::chips::{Chips, Sounding};
use girsa_search::facets::Catalogue;
use girsa_search::index::{Paging, SearchIndex};
use girsa_search::scope::Scope;
use girsa_search::Mode;

fn work(slug: &str, title: &str) -> Work {
    Work {
        slug: slug.to_string(),
        he_title: title.to_string(),
        en_title: slug.to_string(),
        categories: Vec::new(),
        order: Vec::new(),
        source: Source::Sefaria,
        origin: PathBuf::new(),
        schema: None,
        author: None,
        era: None,
        comp_date: None,
        version: None,
        he_sections: Vec::new(),
        commentary_on: Vec::new(),
        representations: Vec::new(),
    }
}

fn write_work(root: &Path, work: &Work, lines: &[&str]) {
    let slug = work.slug.as_str();
    let dir = import::work_dir(root, slug);
    std::fs::create_dir_all(&dir).expect("a work dir");
    std::fs::write(
        dir.join("work.json"),
        serde_json::to_string(work).expect("a work"),
    )
    .expect("work.json");
    let mut body = String::new();
    for (i, text) in lines.iter().enumerate() {
        let n = i + 1;
        let id = girsa_corpus::segment::SegmentId::new(
            slug,
            vec!["1".to_string(), n.to_string()],
            #[allow(clippy::cast_possible_truncation)]
            girsa_corpus::segment::Ordinal::root(n as u32),
        );
        body.push_str(&format!(
            "{}\n",
            serde_json::json!({"id": id.to_string(), "kind": "text", "text": text})
        ));
    }
    std::fs::write(dir.join("segments.jsonl"), body).expect("segments");
}

#[test]
fn a_notarikon_scan_pages_like_any_other_search() {
    let root = std::env::temp_dir().join("girsa-instrument-paging");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("a root");
    let work = work("bavli/berakhot", "ברכות");
    write_work(&root, &work, &["מאימתי קורין", "משה קטן"]);

    let index = SearchIndex::in_memory().expect("an index in memory");
    let bar = Bar::new(
        index,
        Catalogue::of(std::slice::from_ref(&work)),
        &root,
        None,
    );
    let chips = Chips {
        mode: Mode::Instruments,
        sounding: Sounding::Rashei,
        scope: Scope::everything().only(["bavli/berakhot".to_string()], "ברכות"),
        ..Chips::default()
    };
    let answer = bar.ask(
        "מק",
        &chips,
        Paging { from: 1, size: 1 },
        &Context::default(),
    );
    let Answer::Segments { results, .. } = answer else {
        panic!("expected segments, got {answer:?}");
    };
    assert_eq!(results.total, 2, "the count is over the whole scan");
    assert_eq!(
        results.hits.len(),
        1,
        "the page asked for one row, from the second: {:?}",
        results.hits
    );
    assert!(
        results.hits[0].text.contains("משה"),
        "the second place is the one on the page: {:?}",
        results.hits
    );
    // And the facet column is counted over the whole scan, not over the one
    // row this page happens to hold: the sefer's row says 2, as the header
    // does, on every page.
    assert_eq!(results.facets.total, 2, "the count is over the whole scan");
    assert_eq!(
        results.facets.sefer[0].count, 2,
        "a facet row counts the whole result set, not the page: {:?}",
        results.facets.sefer
    );
    let row = results
        .facets
        .sefer
        .iter()
        .find(|row| row.key == "bavli/berakhot")
        .expect("the sefer's facet row");
    assert_eq!(
        row.count, 2,
        "the facet counts the whole scan, not just the page on screen"
    );
    let _ = std::fs::remove_dir_all(&root);
}
