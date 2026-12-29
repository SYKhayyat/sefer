//! A bare `2a` asks *which masechet?*, and a resolved ref gives its words (#66).
//!
//! # What the pen needs and the search bar does not
//!
//! Ksav's smart navigation types a reference and inserts the text it names. The
//! search bar's Citation mode answers the same question for a reader who is
//! looking at the window — one place, many places, or nothing — and for the pen
//! it is one thing short: a line that names **a daf and no sefer**. `2a` is a
//! real address in every masechet, and the resolver refuses to guess which one,
//! which is right and is why the answer has to be the choice itself.
//!
//! [`Citations::bare_daf`] is that choice, and [`Citations::passage`] is the
//! words of the place it leads to — one segment, a whole daf, a whole masechet,
//! or a range. The pieces are asserted here, against a hand-written catalogue:
//! the lexicon and the segment files are the only things the resolver reads, so
//! a test that wrote them out says exactly what it is checking.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use girsa_corpus::import;
use girsa_corpus::segment::{Ordinal, SegmentId};
use girsa_corpus::work::{Source, Work};
use girsa_ref::resolve::Context;
use girsa_search::citation::Citations;

fn work(slug: &str, he: &str, en: &str, sections: &[&str]) -> Work {
    Work {
        slug: slug.to_string(),
        he_title: he.to_string(),
        en_title: en.to_string(),
        categories: Vec::new(),
        order: Vec::new(),
        source: Source::Sefaria,
        origin: PathBuf::new(),
        schema: None,
        he_sections: sections.iter().map(|s| (*s).to_string()).collect(),
        author: None,
        era: None,
        comp_date: None,
        version: None,
        commentary_on: Vec::new(),
        representations: Vec::new(),
    }
}

/// One segment per line of `body`, addressed the way `addresses` says.
fn write_segments(root: &Path, slug: &str, addresses: &[&[&str]]) {
    let mut body = String::new();
    for (n, address) in (1u32..).zip(addresses) {
        let id = SegmentId::new(
            slug,
            address.iter().map(|a| (*a).to_string()).collect::<Vec<_>>(),
            Ordinal::root(n),
        );
        body.push_str(&format!(
            "{{\"id\":\"{id}\",\"kind\":\"text\",\"text\":\"line {n}\"}}\n"
        ));
    }
    let dir = import::work_dir(root, slug);
    std::fs::create_dir_all(&dir).expect("a work directory");
    std::fs::write(dir.join("segments.jsonl"), body).expect("segments");
}

/// Two masechtos addressed by daf, one sefer addressed by siman, and one
/// commentary on the first.
///
/// The commentary is on the shelf and is addressed by daf too — it is the case
/// that says *which masechet* is a question about masechtos.
fn shelf(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(name);
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("works")).expect("a works directory");

    let berakhot = work("bavli/berakhot", "ברכות", "Berakhot", &["דף", "שורה"]);
    let shabbat = work("bavli/shabbat", "שבת", "Shabbat", &["דף", "שורה"]);
    let orach_chayim = work(
        "shulchan-arukh/orach-chayim",
        "שולחן ערוך, אורח חיים",
        "Shulchan Arukh, Orach Chayim",
        &["סימן", "סעיף"],
    );
    let mut rashi = work(
        "bavli/rashi-on-berakhot",
        "רש\"י על ברכות",
        "Rashi on Berakhot",
        &["דף", "שורה"],
    );
    rashi.commentary_on = vec![girsa_corpus::work::BaseText {
        slug: "bavli/berakhot".to_string(),
        mapping: girsa_corpus::work::Mapping::ManyToOne,
    }];

    let works = [berakhot, shabbat, orach_chayim, rashi];
    let index: String = works
        .iter()
        .map(|work| format!("{}\n", serde_json::to_string(work).expect("a work")))
        .collect();
    std::fs::write(root.join("works/index.jsonl"), index).expect("the catalogue");
    for work in &works {
        let dir = import::work_dir(&root, &work.slug);
        std::fs::create_dir_all(&dir).expect("a work directory");
        std::fs::write(
            dir.join("work.json"),
            serde_json::to_string(work).expect("a work"),
        )
        .expect("the work record");
    }

    let lexicon = "ברכות\tbavli/berakhot\tברכות\tBerakhot\n\
                   שבת\tbavli/shabbat\tשבת\tShabbat\n\
                   שולחן ערוך, אורח חיים\tshulchan-arukh/orach-chayim\t\
                   שולחן ערוך, אורח חיים\tShulchan Arukh, Orach Chayim\n";
    std::fs::write(root.join("lexicon.tsv"), lexicon).expect("a lexicon");

    write_segments(
        &root,
        "bavli/berakhot",
        &[&["2a", "1"], &["2a", "2"], &["2b", "1"], &["3a", "1"]],
    );
    write_segments(&root, "bavli/shabbat", &[&["2a", "1"], &["3b", "1"]]);
    write_segments(
        &root,
        "shulchan-arukh/orach-chayim",
        &[&["1", "1"], &["1", "2"]],
    );
    write_segments(&root, "bavli/rashi-on-berakhot", &[&["2a", "1"]]);
    root
}

fn refs(refs: Vec<girsa_ref::Ref>) -> Vec<String> {
    refs.into_iter().map(|r| r.to_string()).collect()
}

/// A daf with no sefer named lists the masechtos — and not the commentary on
/// one of them, and not the sefer that is addressed by siman.
#[test]
fn a_bare_daf_lists_the_works_that_are_addressed_by_daf() {
    let root = shelf("girsa-bare-daf");
    let bar = Citations::open(&root, None).expect("a lexicon");
    let found = refs(bar.bare_daf("2a"));
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(
        found,
        vec!["girsa:bavli/berakhot/2a", "girsa:bavli/shabbat/2a"],
        "the candidates for a bare daf"
    );
}

/// The same daf, in Hebrew, and the things that are not a bare daf at all.
#[test]
fn only_an_address_and_nothing_else_is_a_bare_daf() {
    let root = shelf("girsa-bare-daf-shape");
    let bar = Citations::open(&root, None).expect("a lexicon");
    assert_eq!(bar.bare_daf("ב.").len(), 2, "a Hebrew daf too");
    assert_eq!(
        bar.bare_daf("\u{200F}ב.\u{200F}").len(),
        2,
        "and one pasted with direction marks round it"
    );
    // A line that names a sefer is resolved, not answered with a choice.
    assert!(bar.bare_daf("ברכות ב א").is_empty());
    // A word is a word: `Address::parse` reads it as a named level, and a named
    // level is not a daf.
    assert!(bar.bare_daf("ברכות").is_empty());
    // And a bare siman is a real ambiguity of its own, too wide to list.
    assert!(bar.bare_daf("1:2").is_empty());
    let _ = std::fs::remove_dir_all(&root);
}

/// What the pen inserts: the words of every segment the ref names — one
/// segment, a whole daf, a whole masechet, and a range.
#[test]
fn the_text_of_a_resolved_ref_is_the_words_of_every_segment_it_names() {
    let root = shelf("girsa-ref-text");
    let bar = Citations::open(&root, None).expect("a lexicon");

    let text_of = |typed: &str| -> Vec<String> {
        let landing = bar.look_up(typed, &Context::default());
        let place = landing.only().unwrap_or_else(|| {
            panic!(
                "{typed} is not one place: {:?}, {} places, near {:?}",
                landing.resolution,
                landing.places.len(),
                landing.near
            )
        });
        bar.passage(place, usize::MAX)
            .expect("the sefer reads")
            .into_iter()
            .map(|segment| segment.text)
            .collect()
    };

    // One segment.
    assert_eq!(
        text_of("ברכות 2a:1"),
        vec!["line 1"],
        "one amud's first line"
    );
    // The whole daf — every line under `2a`, so both of them.
    assert_eq!(text_of("ברכות 2a"), vec!["line 1", "line 2"]);
    // A range: from the second line of 2a to the first of 2b.
    assert_eq!(
        text_of("ברכות 2a:2-2b:1"),
        vec!["line 2", "line 3"],
        "a span names both ends"
    );
    // The whole masechet, which is what `berachos` alone inserts.
    assert_eq!(
        text_of("שבת"),
        vec!["line 1", "line 2"],
        "a sefer with no address is every segment it has"
    );

    let _ = std::fs::remove_dir_all(&root);
}
