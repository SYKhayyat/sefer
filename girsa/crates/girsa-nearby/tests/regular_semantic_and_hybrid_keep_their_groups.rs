//! Regular, semantic, or hybrid — and the two groups are never one list.
//!
//! The owner's decision for #19, as assertions:
//!
//! 1. **Regular runs the literal engine and touches no lane.** No semantic
//!    group, no lane coverage sentence, no vector read.
//! 2. **Semantic returns no lexical hits at all.** A semantic-only answer has
//!    an empty `regular` field, and its rows are the lane's `Near`s with the
//!    adjacent label.
//! 3. **Hybrid keeps the two groups in two fields.** A row found by meaning
//!    and not by these words is in `semantic`, not in `regular`; the regular
//!    group is the same answer the regular choice gives.
//! 4. **A refusal is stated, with its coverage and its kind.** A hybrid answer
//!    with the lane off is the regular group plus `fell_back() == Some(Off)`,
//!    the lane's own refusal sentence, and the coverage sentence — never an
//!    empty list and never a silent fallback.
//!
//! The embedder is the same tiny topic stub the adjacent acceptance test uses:
//! it knows meaning and nothing about spelling, so a semantic hit that shares
//! no word with the query is really semantic. It is not BEREL and does not
//! pretend to be — see `adjacent_is_never_the_answer.rs` for the same note.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::sync::Arc;

use girsa_app::reading::Gap;
use girsa_app::Names;
use girsa_app::Shelf;
use girsa_corpus::import::{self, ImportedWork, RawSegment, SegmentKind};
use girsa_corpus::work::{Source, Work};
use girsa_lane::model::{Embedded, Embedder, ModelError};
use girsa_lane::{Chosen, Lane};
use girsa_nearby::adjacent::Unavailable;
use girsa_nearby::{Adjacency, Pick, Request, Searcher};
use girsa_ref::resolve::Context;
use girsa_search::bar::{Answer as Lexical, Bar};
use girsa_search::chips::Chips;
use girsa_search::facets::Catalogue;
use girsa_search::index::{Paging, SearchIndex};
use girsa_search::scope::Scope;

// ---------------------------------------------------------------------------
// A model that knows three topics and no spelling
// ---------------------------------------------------------------------------

const TOPICS: [&[&str]; 3] = [
    &[
        "שמע",
        "קריאת",
        "מאימתי",
        "ערבית",
        "לילה",
        "בין",
        "השמשות",
        "צאת",
        "הכוכבים",
    ],
    &["סוכה", "לולב", "אתרוג", "הדס", "ערבה", "סכך"],
    &["נזק", "שור", "בור", "מבעה", "הבער", "תשלומין"],
];

struct Topics;

impl Embedder for Topics {
    fn fingerprint(&self) -> &str {
        "topics-stub-1"
    }

    fn dims(&self) -> usize {
        TOPICS.len() + 1
    }

    fn embed(&self, texts: &[&str]) -> Result<Vec<Embedded>, ModelError> {
        Ok(texts
            .iter()
            .map(|text| {
                let mut vector = vec![0.0f32; TOPICS.len() + 1];
                let words: Vec<&str> = text.split_whitespace().collect();
                let mut hits = 0;
                for (at, topic) in TOPICS.iter().enumerate() {
                    let n = words.iter().filter(|w| topic.contains(w)).count();
                    if n > 0 {
                        #[allow(clippy::cast_precision_loss)]
                        let weight = n as f32;
                        vector[at] = weight;
                        hits += n;
                    }
                }
                if hits == 0 {
                    vector[TOPICS.len()] = 1.0;
                }
                let norm = vector.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-12);
                for value in &mut vector {
                    *value /= norm;
                }
                Embedded {
                    vector,
                    truncated: false,
                }
            })
            .collect())
    }
}

// ---------------------------------------------------------------------------
// A shelf, an index over it, and a lane over that
// ---------------------------------------------------------------------------

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("girsa-pick-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn work(slug: &str, title: &str, lines: &[&str]) -> ImportedWork {
    let raw = lines
        .iter()
        .enumerate()
        .map(|(at, text)| RawSegment {
            path: vec![(at + 1).to_string()],
            kind: SegmentKind::Text,
            text: (*text).to_string(),
        })
        .collect();
    ImportedWork::assemble(
        Work {
            slug: slug.to_string(),
            he_title: title.to_string(),
            en_title: slug.to_string(),
            categories: vec!["Halakhah".into()],
            order: Vec::new(),
            source: Source::Sefaria,
            origin: PathBuf::new(),
            schema: None,
            he_sections: Vec::new(),
            author: None,
            era: None,
            comp_date: None,
            version: None,
            commentary_on: Vec::new(),
            representations: Vec::new(),
        },
        raw,
    )
}

/// The shelf, its index, and a lane that has embedded every line.
struct Built {
    shelf: Shelf,
    root: PathBuf,
    bar: Bar,
    lane: Adjacency,
}

fn built(name: &str) -> Built {
    let dir = scratch(name);
    let root = dir.join("corpus");
    let personal = dir.join("personal");
    let works = [
        work(
            "rishon-alef",
            "ראשון א",
            &[
                "מאימתי קורין את שמע בערבית",
                "משעה שהכהנים נכנסים לאכול בתרומתן",
                "ולא עוד אלא שכל מה שאמרו חכמים עד חצות",
            ],
        ),
        work(
            "rishon-beis",
            "ראשון ב",
            &[
                "צאת הכוכבים הוא בין השמשות ולא קודם",
                "ומצות לולב כל שבעה במקדש",
            ],
        ),
        work(
            "acharon-gimmel",
            "אחרון ג",
            &[
                "שור שנגח את הפרה ונמצא עוברה בצדה",
                "אין העדים חותמין על השטר אלא אם כן",
            ],
        ),
    ];
    let mut index_json = String::new();
    for imported in &works {
        import::write(&root, imported).expect("writes");
        index_json.push_str(&serde_json::to_string(&imported.work).expect("writes"));
        index_json.push('\n');
    }
    std::fs::create_dir_all(root.join("works")).expect("a corpus root");
    std::fs::write(root.join("works/index.jsonl"), index_json).expect("a catalogue");
    let shelf = Shelf::open(&root, &personal).expect("a shelf");

    let index = SearchIndex::in_memory().expect("an index in memory");
    let mut writer = index.writer().expect("a writer");
    for imported in &works {
        for segment in &imported.segments {
            writer.add(segment, &[]).expect("adding a segment");
        }
    }
    writer.commit().expect("committing");
    index.reload().expect("reloading");
    let catalogue: Vec<Work> = works.iter().map(|imported| imported.work.clone()).collect();
    let bar = Bar::new(index, Catalogue::of(&catalogue), &root, Some(&personal));

    let mut lane = Lane::with(&personal, Arc::new(Topics));
    lane.choose(Chosen::everything()).expect("saves");
    let mut adjacency = Adjacency::with(&root, lane, &shelf);
    let (wrote, trouble) = adjacency
        .embed(&shelf, &mut |_, _, _| true)
        .expect("it embeds");
    assert!(trouble.is_empty(), "{trouble:?}");
    assert_eq!(wrote, 7, "every line with words in it");

    Built {
        shelf,
        root,
        bar,
        lane: adjacency,
    }
}

fn request<'a>(pick: Pick, text: &'a str, chips: &'a Chips, context: &'a Context) -> Request<'a> {
    Request {
        pick,
        text,
        chips,
        paging: Paging::of(5),
        context,
        most: 5,
    }
}

fn lexical_texts(answer: &girsa_search::bar::Answer) -> Vec<String> {
    let Lexical::Segments { results, .. } = answer else {
        panic!("the literal engine did not return segments: {answer:?}");
    };
    results.hits.iter().map(|hit| hit.text.clone()).collect()
}

// ---------------------------------------------------------------------------
// 1 · Regular is the literal engine alone
// ---------------------------------------------------------------------------

#[test]
fn regular_runs_the_literal_engine_and_does_not_consult_the_lane() {
    let built = built("regular");
    let searcher = Searcher::new(&built.bar, &built.lane, Names::on(&built.shelf));
    let chips = Chips::default();
    let context = Context::default();
    let answer = searcher.ask(&request(Pick::Regular, "שמע", &chips, &context));

    assert_eq!(answer.picked, Pick::Regular);
    let regular = answer.regular.as_ref().expect("the regular group");
    assert!(
        lexical_texts(regular)
            .iter()
            .any(|text| text.contains("שמע")),
        "the literal word is found"
    );
    assert!(
        answer.semantic.is_none(),
        "no semantic group on a regular search"
    );
    assert!(
        answer.lane_coverage.is_none(),
        "the lane was not part of the answer"
    );
    assert!(answer.coverage().is_none());
    assert!(answer.unavailable.is_none());
    assert!(answer.fell_back().is_none());
    assert_eq!(
        answer.unseen(Gap::none()).said(),
        None,
        "a regular answer with no gap has no lane clause to wear"
    );
}

// ---------------------------------------------------------------------------
// 2 · Semantic alone returns no lexical hits
// ---------------------------------------------------------------------------

#[test]
fn semantic_returns_no_lexical_hits_and_states_its_coverage() {
    let built = built("semantic");
    let searcher = Searcher::new(&built.bar, &built.lane, Names::on(&built.shelf));
    let chips = Chips::default();
    let context = Context::default();

    // Not one of these words is in the line this should find.
    let asked = "זמן צאת הכוכבים";
    let target = "מאימתי קורין את שמע בערבית";
    for word in asked.split_whitespace() {
        assert!(
            !target.contains(word),
            "{word:?} is in the target, so this proves nothing"
        );
    }

    let answer = searcher.ask(&request(Pick::Semantic, asked, &chips, &context));
    assert_eq!(answer.picked, Pick::Semantic);
    assert!(
        answer.regular.is_none(),
        "a semantic search must not return lexical hits"
    );
    let semantic = answer.semantic.as_ref().expect("the semantic group");
    assert!(semantic.refused.is_none(), "{:?}", semantic.refused);
    assert_eq!(semantic.label, girsa_lane::ADJACENT);
    assert!(
        semantic.near.iter().any(|near| near.text == target),
        "the line the query means is in {:?}",
        semantic
            .near
            .iter()
            .map(|near| &near.text)
            .collect::<Vec<_>>()
    );
    assert!(answer.unavailable.is_none());
    assert!(answer.fell_back().is_none());

    let coverage = answer.coverage().expect("the lane was consulted");
    assert!(!coverage.is_empty());
    assert_eq!(semantic.coverage, coverage);
    let unseen = answer.unseen(Gap::none());
    assert!(
        unseen
            .said()
            .as_deref()
            .unwrap_or_default()
            .contains("this lane covers"),
        "{:?}",
        unseen.said()
    );
}

// ---------------------------------------------------------------------------
// 3 · Hybrid keeps two groups and never blends them
// ---------------------------------------------------------------------------

#[test]
fn hybrid_shows_two_groups_and_a_meaning_only_row_is_not_in_the_lexical_one() {
    let built = built("hybrid");
    let searcher = Searcher::new(&built.bar, &built.lane, Names::on(&built.shelf));
    let chips = Chips::default();
    let context = Context::default();

    // `שמע` is a literal word in one line; meaning puts another line of the
    // same topic in the semantic group, and that line does not contain the
    // word at all.
    let regular_only = searcher.ask(&request(Pick::Regular, "שמע", &chips, &context));
    let hybrid = searcher.ask(&request(Pick::Hybrid, "שמע", &chips, &context));

    assert_eq!(hybrid.picked, Pick::Hybrid);
    let regular = hybrid.regular.as_ref().expect("the regular group");
    let semantic = hybrid.semantic.as_ref().expect("the semantic group");
    assert!(semantic.refused.is_none(), "{:?}", semantic.refused);

    let lexical = lexical_texts(regular);
    let meaning: Vec<&str> = semantic
        .near
        .iter()
        .map(|near| near.text.as_str())
        .collect();
    let meaning_only = "צאת הכוכבים הוא בין השמשות ולא קודם";
    assert!(
        meaning.contains(&meaning_only),
        "the semantic group found the same-topic line: {meaning:?}"
    );
    assert!(
        !meaning_only.contains("שמע"),
        "the meaning-only line must not share the literal word"
    );
    assert!(
        !lexical.iter().any(|text| text == meaning_only),
        "the meaning-only line leaked into the lexical group: {lexical:?}"
    );

    // And the regular group is exactly what the regular choice gave: hybrid
    // does not re-rank or narrow the lexical answer.
    let regular_alone = regular_only.regular.as_ref().expect("the regular group");
    assert_eq!(
        lexical_texts(regular),
        lexical_texts(regular_alone),
        "hybrid changed the regular group"
    );
}

// ---------------------------------------------------------------------------
// 4 · Fallback is explicit, with coverage and a reason
// ---------------------------------------------------------------------------

#[test]
fn a_hybrid_answer_with_the_lane_off_falls_back_and_says_why() {
    let built = built("fallback");
    // A fresh personal layer: the lane is off, the default.
    let off_personal = scratch("fallback-off").join("personal");
    let (off, trouble) = Adjacency::open(&built.root, &off_personal, &built.shelf);
    assert!(trouble.is_empty(), "{trouble:?}");

    let searcher = Searcher::new(&built.bar, &off, Names::on(&built.shelf));
    let chips = Chips::default();
    let context = Context::default();
    let answer = searcher.ask(&request(Pick::Hybrid, "שמע", &chips, &context));

    assert!(answer.regular.is_some(), "the regular group still answers");
    let semantic = answer
        .semantic
        .as_ref()
        .expect("the semantic group says no");
    assert!(semantic.near.is_empty());
    let refused = semantic.refused.as_deref().expect("a refusal, not silence");
    assert!(refused.contains("off"), "{refused}");
    assert_eq!(answer.unavailable, Some(Unavailable::Off));
    assert_eq!(answer.fell_back(), Some(&Unavailable::Off));
    assert_eq!(
        answer.coverage().expect("coverage is still stated"),
        "nothing is in the semantic lane yet"
    );
    let unseen = answer.unseen(Gap::none());
    assert_eq!(
        unseen.said().as_deref(),
        Some("nothing is in the semantic lane yet"),
        "the coverage sentence travels with the fallback"
    );
}

#[test]
fn a_semantic_search_that_cannot_run_refuses_and_does_not_show_regular_hits() {
    let built = built("semantic-off");
    let off_personal = scratch("semantic-off-personal").join("personal");
    let (off, _) = Adjacency::open(&built.root, &off_personal, &built.shelf);
    let searcher = Searcher::new(&built.bar, &off, Names::on(&built.shelf));
    let chips = Chips::default();
    let context = Context::default();
    let answer = searcher.ask(&request(Pick::Semantic, "שמע", &chips, &context));

    assert_eq!(answer.picked, Pick::Semantic);
    assert!(
        answer.regular.is_none(),
        "a semantic choice must not fall back to lexical hits"
    );
    assert!(answer
        .semantic
        .as_ref()
        .expect("the semantic group")
        .near
        .is_empty());
    assert_eq!(answer.unavailable, Some(Unavailable::Off));
    assert!(
        answer.fell_back().is_none(),
        "a semantic refusal is not a hybrid fallback"
    );
    assert!(answer.coverage().is_some());
}

// ---------------------------------------------------------------------------
// 5 · A scope the lane cannot see in refuses with its own reason
// ---------------------------------------------------------------------------

#[test]
fn a_semantic_scope_that_names_no_sefer_in_the_lane_is_not_a_lexical_fallback() {
    let built = built("scope");
    let searcher = Searcher::new(&built.bar, &built.lane, Names::on(&built.shelf));
    let context = Context::default();
    let chips = Chips {
        scope: Scope::everything().only(vec!["no-such-sefer".to_string()], "no such sefer"),
        ..Chips::default()
    };
    let answer = searcher.ask(&request(Pick::Semantic, "שמע", &chips, &context));

    assert!(answer.regular.is_none());
    assert_eq!(answer.unavailable, Some(Unavailable::NothingInScope));
    let semantic = answer.semantic.as_ref().expect("a semantic group");
    assert!(semantic.near.is_empty());
    assert!(
        semantic
            .refused
            .as_deref()
            .unwrap_or_default()
            .contains("scope"),
        "{:?}",
        semantic.refused
    );
    assert!(answer.coverage().is_some());
}

// ---------------------------------------------------------------------------
// 6 · The sigil comes off before either engine sees the text
// ---------------------------------------------------------------------------

#[test]
fn a_hybrid_search_reads_the_sigil_once_for_both_halves() {
    let built = built("sigil");
    let searcher = Searcher::new(&built.bar, &built.lane, Names::on(&built.shelf));
    let context = Context::default();
    let chips = Chips::default();
    // A phrase sigil: the chip becomes `one after the other`, the quotes come
    // off the text, and both halves search for the words without them.
    let answer = searcher.ask(&request(Pick::Hybrid, "\"קורין את שמע\"", &chips, &context));
    assert!(
        answer.regular.is_some() && answer.semantic.is_some(),
        "both groups answer"
    );
    let semantic = answer.semantic.as_ref().expect("the semantic group");
    assert!(
        semantic
            .near
            .iter()
            .any(|near| near.text.contains("קורין את שמע")),
        "the quotes were not embedded: {:?}",
        semantic
            .near
            .iter()
            .map(|near| &near.text)
            .collect::<Vec<_>>()
    );
}

#[test]
fn an_unclosed_quote_is_a_phrase_for_the_lane_too() {
    // #62's ruling reaches the lane because the sigil is read once, before
    // either half searches. The quote is not embedded and the words are.
    let built = built("unclosed");
    let searcher = Searcher::new(&built.bar, &built.lane, Names::on(&built.shelf));
    let context = Context::default();
    let chips = Chips::default();
    let answer = searcher.ask(&request(Pick::Hybrid, "\"קורין את שמע", &chips, &context));
    let semantic = answer.semantic.as_ref().expect("the semantic group");
    assert!(
        semantic
            .near
            .iter()
            .any(|near| near.text.contains("קורין את שמע")),
        "the unclosed quote was embedded: {:?}",
        semantic
            .near
            .iter()
            .map(|near| &near.text)
            .collect::<Vec<_>>()
    );
    for near in &semantic.near {
        assert!(
            !near.text.contains('"'),
            "a quote reached the lane: {}",
            near.text
        );
    }
}

#[test]
fn a_scope_excluding_one_sefer_is_honoured_by_the_semantic_half() {
    let built = built("exclude");
    let searcher = Searcher::new(&built.bar, &built.lane, Names::on(&built.shelf));
    let context = Context::default();
    let chips = Chips {
        scope: Scope::everything().without(vec!["rishon-alef".to_string()], "ראשון א"),
        ..Chips::default()
    };
    let answer = searcher.ask(&request(Pick::Semantic, "שמע", &chips, &context));
    let semantic = answer.semantic.as_ref().expect("a semantic group");
    assert!(semantic.refused.is_none(), "{:?}", semantic.refused);
    for near in &semantic.near {
        assert_ne!(
            near.at.work, "rishon-alef",
            "a sefer excluded by the scope came back from the lane"
        );
    }
}

// ---------------------------------------------------------------------------
// 7 · The status contract: enabled vs available, persisted vs needs reindex
// ---------------------------------------------------------------------------

/// A second model, same width, different fingerprint: every store the first
/// one wrote was made by another model.
struct OtherModel;

impl Embedder for OtherModel {
    fn fingerprint(&self) -> &str {
        "topics-stub-2"
    }

    fn dims(&self) -> usize {
        TOPICS.len() + 1
    }

    fn embed(&self, texts: &[&str]) -> Result<Vec<Embedded>, ModelError> {
        Ok(texts
            .iter()
            .map(|_| {
                let mut vector = vec![0.0f32; TOPICS.len() + 1];
                vector[0] = 1.0;
                Embedded {
                    vector,
                    truncated: false,
                }
            })
            .collect())
    }
}

#[test]
fn the_status_separates_enabled_from_available_and_names_what_needs_a_reindex() {
    let built = built("status");
    let status = built.lane.status();
    assert!(status.enabled, "the lane is on");
    assert!(status.available, "and the model is loaded");
    assert!(status.why_not.is_none());
    assert_eq!(status.vectors_persisted, Some(true));
    assert_eq!(status.segments_embedded, 7);
    assert_eq!(status.segments_wanted, 7);
    assert!(status.needs_full_reindex.is_empty());

    // Off: neither enabled nor available, and the stores were not counted at
    // all — `None`, not `false`, because nothing was read.
    let off_dir = scratch("status-off");
    let (lane, _) = Lane::open(&off_dir.join("personal"));
    let off = Adjacency::with(&built.root, lane, &built.shelf);
    let status = off.status();
    assert!(!status.enabled);
    assert!(!status.available);
    assert!(status.why_not.is_none());
    assert!(status.vectors_persisted.is_none());
    assert_eq!(status.segments_wanted, 0);
    assert_eq!(status.segments_embedded, 0);
    assert!(status.needs_full_reindex.is_empty());

    // Enabled, and the model will not load: `enabled` stays true, `available`
    // is false, and the reason is said.
    let adrift_dir = scratch("status-adrift");
    let personal = adrift_dir.join("personal");
    std::fs::create_dir_all(personal.join("lane")).expect("the lane's directory");
    std::fs::write(
        personal.join("lane/settings.json"),
        r#"{"on":true,"model":"/no/such/model/here"}"#,
    )
    .expect("the setting");
    let (lane, _) = Lane::open(&personal);
    let adrift = Adjacency::with(&built.root, lane, &built.shelf);
    let status = adrift.status();
    assert!(status.enabled, "the setting is on");
    assert!(!status.available, "the model will not load");
    assert!(status.why_not.is_some(), "and the reason is said");
    assert!(status.vectors_persisted.is_none());
    assert!(status.needs_full_reindex.is_empty());

    // The same stores under another model's fingerprint: vectors are on disk
    // and none of them is readable, and each sefer is named as needing a full
    // reindex.
    let other = Lane::with(built.shelf.personal(), Arc::new(OtherModel));
    let under_other = Adjacency::with(&built.root, other, &built.shelf);
    let status = under_other.status();
    assert!(status.enabled && status.available, "{status:?}");
    assert_eq!(status.vectors_persisted, Some(false));
    assert_eq!(status.segments_embedded, 0);
    let mut reindex = status.needs_full_reindex.clone();
    reindex.sort();
    assert_eq!(reindex, ["acharon-gimmel", "rishon-alef", "rishon-beis"]);
}
