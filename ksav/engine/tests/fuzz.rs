//! A generated corpus, for the shapes nobody thinks to write down.
//!
//! `tests/hostile.rs` is a hand-written list of the hostile inputs somebody
//! thought of. This is the other half: a deterministic generator over the
//! vocabulary a document actually reaches for — commands, brackets, strings,
//! markup, Hebrew, ASCII, control characters — assembled into documents nobody
//! would type, and every one of them required to come back as a **verdict**.
//!
//! The generator itself lives in `tests/common/fuzz_corpus.rs`, shared with
//! `tests/fuzz_budget.rs`: the generated-corpus budget test runs in a process
//! of its own so its CPU-time budget counts only that test's work (#99).
//!
//! It is **not** a coverage-guided fuzzer, and it does not pretend to be one:
//! `cargo fuzz` would be a dependency and a corpus directory, and this is a
//! zero-dependency generator that runs in the gate.
//!
//! # Two families, because one number hides the other
//!
//! A single random mix washes both halves out: a corpus that is mostly
//! unbalanced fragments never reaches layout (the parser refuses first), and one
//! that is mostly well-formed prose never reaches the parser's error recovery.
//! So the generator takes a `Family`, and the test asserts something different
//! about each:
//!
//! * `Family::Document` — pairs that close what they open, and text a writer
//!   would type. **Most of these must compile**, which is the anti-vacuity
//!   assertion: if they stopped compiling, the corpus would be exercising only
//!   the error path and would still pass 800 times.
//! * `Family::Fragment` — unclosed structures, closers with nothing to close, a
//!   name cut off mid-word, control characters, a runaway paste. None has to
//!   compile; all must be a verdict.
//!
//! Each generated document is bounded in CPU time by the test in
//! `tests/fuzz_budget.rs`; this file remains the wire and generator checks.

use crate::common::fuzz_corpus::{document, Family, Rng};
use ksav_engine::services;

// ------------------------------------------------------------ the wire

/// A request any service might be handed, that no writer ever handed it.
///
/// The documents in the two families (tests/common/fuzz_corpus.rs) arrive as a JSON request, so the
/// boundary a stranger reaches is `services::call`, not the parser: a wrong
/// JSON type, a key that means something in one service and nothing in another,
/// an object where a string belongs. Each of these must come back as JSON that
/// says `ok`, and a `false` must be said out loud with an error or a diagnostic
/// — never a panic and never a shape the client cannot parse.
#[test]
fn every_service_answers_garbage_with_json_rather_than_a_panic() {
    // The service list is the registry's own, so a service added later is fuzzed
    // by this test without an edit here. (Fuzzed lightly — see `tests/fuzz_budget.rs`.)
    let names: Vec<String> =
        serde_json::from_str::<Vec<serde_json::Value>>(&services::services_json())
            .expect("the registry describes itself as JSON")
            .into_iter()
            .map(|s| s["name"].as_str().unwrap_or("").to_string())
            .filter(|n| !n.is_empty())
            .collect();
    assert!(names.len() >= 8, "the registry has shrunk: {names:?}");

    // Hand-written shapes: the ones a mutation of a real request is most likely
    // to produce, plus the boundary cases JSON itself has.
    let manual: &[&str] = &[
        "",
        " ",
        "null",
        "true",
        "0",
        "1e999",
        "\"str\"",
        "[]",
        "{}",
        "{\"text\": null}",
        "{\"text\": 7}",
        "{\"text\": []}",
        "{\"text\": {}}",
        "{\"body\": \"שלום\"}",
        "{\"text\": \"שלום\"}",
        "{\"have_pages\": \"not an array\"}",
        "{\"cfg\": {\"dir\": 7}}",
    ];

    let mut compiled_ok = 0;
    for name in &names {
        let mut calls = Vec::new();
        calls.extend(manual.iter().map(|s| s.to_string()));
        // And a generated set, so the boundary is not only the shapes somebody
        // wrote down. Random objects, values, and depth, over the same LCG.
        calls.extend((1..=60u64).map(generated_json));
        for input in calls {
            let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                services::call(name, &input)
            }));
            let text = match out {
                Ok(t) => t,
                Err(_) => {
                    panic!("service {name} panicked on request {input:?}. It must answer JSON.")
                }
            };
            let value: serde_json::Value = match serde_json::from_str(&text) {
                Ok(v) => v,
                Err(e) => panic!("service {name} answered non-JSON for {input:?}: {e}\n{text:?}"),
            };
            // What is asserted here is what holds for **every** service, which is
            // less than a single envelope would be: the answer parses as JSON, it
            // is not empty, and if it claims failure it says why. The wire is not
            // uniform — `jump`/`reveal`/`places` answer a bare coordinate object,
            // `spell` answers `{error}` with no `ok`, the rest answer
            // `{ok, error, diagnostics}` — and that inconsistency is filed rather
            // than enforced here (#215), because changing a shape a client reads
            // is not a test's decision.
            assert!(
                value.is_object() || value.is_array() || value.is_boolean(),
                "service {name} answered a bare scalar for {input:?}: {text}"
            );
            if let Some(v) = value.get("ok") {
                assert!(
                    v.is_boolean(),
                    "service {name} answered `ok` as {v} for {input:?}: {text}"
                );
            }
            if value["ok"].as_bool() == Some(false) || value.get("error").is_some() {
                let has_error = value["error"]
                    .as_str()
                    .map(|s| !s.is_empty())
                    .unwrap_or(false);
                let has_diag = value["diagnostics"]
                    .as_array()
                    .map(|a| a.iter().any(|d| d["severity"] == "error"))
                    .unwrap_or(false);
                assert!(
                    has_error || has_diag,
                    "service {name} said it failed for {input:?} but gave no error and no                      diagnostic: {text}"
                );
            }
            if value["ok"].as_bool() == Some(true)
                && name == "compile"
                && input == "{\"body\": \"שלום\"}"
            {
                compiled_ok += 1;
            }
        }
    }
    // The anti-vacuity assertion: `compile` with a real document must succeed,
    // or this test would pass on every service answering `false` forever.
    assert_eq!(
        compiled_ok, 1,
        "the well-formed request must actually compile"
    );
}

/// A small random JSON document, on the same LCG as the document families.
///
/// Valid JSON with the *wrong shapes* rather than invalid JSON, because the
/// hand-written list above already covers "this is not a request at all" and the
/// interesting failure is a request that parses and then means something
/// unexpected: a number where a string belongs, an object where an array does.
fn generated_json(seed: u64) -> String {
    fn value(rng: &mut Rng, depth: usize, out: &mut String) {
        match rng.upto(8) {
            0..=1 => out.push_str(rng.pick(&["\"a\"", "\"שלום\"", "\"\"", "\"not an array\""])),
            2 => out.push_str(rng.pick(&[
                "7",
                "-1.5",
                "0",
                "1e999",
                "true",
                "null",
                "123456789012345678901234567890",
            ])),
            3..=4 if depth < 3 => {
                out.push('{');
                for i in 0..=rng.upto(3) {
                    if i > 0 {
                        out.push(',');
                    }
                    out.push_str(rng.pick(&[
                        "\"text\"",
                        "\"cfg\"",
                        "\"dir\"",
                        "\"have_pages\"",
                        "\"want_pdf\"",
                        "\"format\"",
                        "\"version\"",
                    ]));
                    out.push(':');
                    value(rng, depth + 1, out);
                }
                out.push('}');
            }
            5..=6 if depth < 3 => {
                out.push('[');
                for i in 0..=rng.upto(3) {
                    if i > 0 {
                        out.push(',');
                    }
                    value(rng, depth + 1, out);
                }
                out.push(']');
            }
            _ => {
                // A well-formed request, so that some of the generated calls are
                // ones the service is supposed to answer rather than refuse.
                out.push_str("{\"body\":\"שלום\",\"cfg\":{\"dir\":\"rtl\"}}");
            }
        }
    }
    let mut rng = Rng(seed.wrapping_mul(7919).wrapping_add(13));
    let mut out = String::new();
    value(&mut rng, 0, &mut out);
    out
}

#[test]
fn the_generator_produces_documents_rather_than_blank_ones() {
    // A generator that produced empty strings would pass the test above 800
    // times and fuzz nothing, which is the vacuous-fence shape this repository
    // keeps having to fix.
    let all: Vec<String> = (1..=400)
        .map(|s| document(s, Family::Document))
        .chain((1..=400).map(|s| document(s, Family::Fragment)))
        .collect();
    let empty = all.iter().filter(|d| d.is_empty()).count();
    assert_eq!(empty, 0, "the generator produced empty documents");
    let distinct = {
        let mut seen: Vec<&str> = all.iter().map(|s| s.as_str()).collect();
        seen.sort_unstable();
        seen.dedup();
        seen.len()
    };
    assert!(
        distinct > 750,
        "only {distinct} distinct documents out of 800 — the seed is not reaching the \
         fragment choices"
    );
    let total: usize = all.iter().map(|d| d.len()).sum();
    assert!(
        total / all.len() > 40,
        "the average document is {} bytes, which is too short to be exercising anything",
        total / all.len()
    );
    // And the generator is reproducible, which is the whole reason it is a seed
    // turning into a document rather than a `rand` call. Two families from one
    // seed are different documents, so the family really is reaching the choice.
    assert_eq!(
        document(17, Family::Document),
        document(17, Family::Document)
    );
    assert_ne!(
        document(17, Family::Document),
        document(18, Family::Document)
    );
    assert_ne!(
        document(17, Family::Document),
        document(17, Family::Fragment)
    );
}
