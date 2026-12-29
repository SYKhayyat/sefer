//! A gershayim typed as a geresh still reaches the word.
//!
//! `שו"ע` is printed with a gershayim; a reader at a keyboard types the mark
//! nearest the little finger, `שו'ע`, all the time. Under Smart the
//! gershayim-dropped rung takes the word back to its bare letters and offers
//! the spelling with the marks written in — but the "other direction" form
//! (`Form::punctuated`) was skipped whenever the typed word carried a mark of
//! its own, for either mark. So `שו'ע` reached `שוע` and never `שו"ע`, and the
//! search answered zero with the rung applied.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

use girsa_corpus::import;
use girsa_corpus::work::{Source, Work};
use girsa_ref::resolve::Context;
use girsa_search::bar::{Answer, Bar};
use girsa_search::chips::Chips;
use girsa_search::facets::Catalogue;
use girsa_search::index::{BuildReport, Paging, SearchIndex};
use girsa_search::Mode;

const SLUG: &str = "mishnah-berurah";
const LINES: [&str; 2] = ["שו\"ע או\"ח סימן א' וכן הלכה", "וכן פסק השו\"ע בסעיף ב'"];

fn shelf(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(name);
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("works")).unwrap();
    let work = Work {
        slug: SLUG.into(),
        he_title: "משנה ברורה".into(),
        en_title: "Mishnah Berurah".into(),
        categories: vec!["Halakhah".into()],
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
    };
    std::fs::write(
        root.join("works/index.jsonl"),
        serde_json::to_string(&work).unwrap() + "\n",
    )
    .unwrap();
    let dir = import::work_dir(&root, SLUG);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("work.json"), serde_json::to_string(&work).unwrap()).unwrap();
    let mut body = String::new();
    for (i, text) in LINES.iter().enumerate() {
        let n = i + 1;
        let id = girsa_corpus::segment::SegmentId::new(
            SLUG,
            vec![format!("{n}")],
            girsa_corpus::segment::Ordinal::root(n as u32),
        );
        body.push_str(&format!(
            "{}\n",
            serde_json::json!({"id": id.to_string(), "kind": "text", "text": text})
        ));
    }
    std::fs::write(dir.join("segments.jsonl"), body).unwrap();
    root
}

fn bar(root: &Path) -> Bar {
    let mut index = SearchIndex::in_memory().unwrap();
    let mut writer = index.writer().unwrap();
    let mut segments = 0;
    for segment in import::read_back(root, SLUG).unwrap().segments {
        writer.add(&segment, &[]).unwrap();
        segments += 1;
    }
    writer.commit().unwrap();
    index.reload().unwrap();
    index
        .declare(BuildReport {
            works: 1,
            segments,
            link_types: false,
        })
        .unwrap();
    let works = vec![import::read_back(root, SLUG).unwrap().work];
    Bar::new(index, Catalogue::of(&works), root, None)
}

fn total(bar: &Bar, typed: &str, mode: Mode) -> usize {
    let chips = Chips {
        mode,
        ..Chips::default()
    };
    match bar.ask(typed, &chips, Paging::first(), &Context::default()) {
        Answer::Segments { results, .. } => results.total,
        other => panic!("expected segments for {typed:?}, got {other:?}"),
    }
}

#[test]
fn a_geresh_typed_for_a_gershayim_still_reaches_the_word() {
    let root = shelf("girsa-geresh-for-gershayim");
    let bar = bar(&root);
    // As printed, in the literal mode: the baseline.
    assert_eq!(total(&bar, "שו\"ע", Mode::ToratEmet), 1);
    // The mark typed as a geresh: the literal mode is literal and finds
    // nothing, which is its contract.
    assert_eq!(total(&bar, "שו'ע", Mode::ToratEmet), 0);
    // Under Smart, the gershayim-dropped rung is applied and the spelling
    // with gershayim written in is one of the forms it adds.
    assert_eq!(total(&bar, "שו'ע", Mode::Smart), 1);
    // The Hebrew geresh and the curly quote fold to the ASCII one, so those
    // spellings reach the same word.
    assert_eq!(total(&bar, "שו׳ע", Mode::Smart), 1);
    assert_eq!(total(&bar, "שו’ע", Mode::Smart), 1);
    // And a bare word still reaches the punctuated spelling.
    assert_eq!(total(&bar, "שוע", Mode::Smart), 1);
}

#[test]
fn a_gershayim_typed_as_two_gereshes_is_a_gershayim() {
    let root = shelf("girsa-two-gereshes");
    let bar = bar(&root);
    assert_eq!(total(&bar, "שו''ע", Mode::ToratEmet), 1);
    assert_eq!(total(&bar, "שו׳׳ע", Mode::ToratEmet), 1);
}
