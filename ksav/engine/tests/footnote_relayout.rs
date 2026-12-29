//! Issue #387: a relayout moves a multi-note line to the next page and keeps
//! the first note's entry on the page before.
//!
//! This is an upstream typst-layout fault, reproduced here with a plain Typst
//! document and no Ksav prelude so that the test says plainly whether the
//! engine we build on has been fixed. The invariant is the one #370 states:
//! a note's entry starts on its anchor's page or the next page, never earlier.

use ksav_engine::probe;

/// The page a phrase landed on, or a panic naming the text that was searched.
fn page_of(runs: &[probe::TextRun], needle: &str) -> usize {
    runs.iter()
        .find(|r| r.text.contains(needle))
        .unwrap_or_else(|| panic!("{needle:?} was not drawn anywhere"))
        .page
}

/// A plain Typst reproduction of #387: the paragraph sits just above the page
/// break, carries four notes, and a relayout pushes the line to page 2 after
/// the first note's entry has already been placed on page 1. The issue's
/// failing heights are 584, 616, 648 and 656pt; the scan also covers the
/// heights in between because the exact boundary depends on text metrics.
#[test]
fn a_relayout_moves_a_multi_note_line_and_leaves_its_first_note_behind() {
    let words = "word ".repeat(45);
    for height in (560..=700).step_by(4) {
        let source = format!(
            "#set page(height: 842pt, width: 595pt, margin: 72pt)\n\
             #v({height}pt)\n\
             Anchorword#footnote[Firstnote {words}] then#footnote[Second {words}] \
             more#footnote[Third {words}] and#footnote[Fourth {words}] \
             text text text text text text text text text text text text text text text text text text text text\n"
        );
        let doc = probe::layout_plain(&source).expect("plain Typst document compiles");
        let runs = probe::text_runs(&doc);
        let anchor = page_of(&runs, "Anchorword");
        let first = page_of(&runs, "Firstnote");
        assert!(
            first >= anchor,
            "v({height}pt): Firstnote is on p{first}, its anchor on p{anchor} (issue #387)",
        );
    }
}

/// #158: the corpus document the issue named, imported through the engine's
/// own Org reader and laid out as it is. It used to report five warnings that
/// a note was printed on the page before its marker; the layout fixes for
/// #386 and #387 leave none, so this pins the corpus document itself rather
/// than only the smaller reproductions beside it.
#[test]
fn the_avodah_zarah_corpus_prints_no_note_before_its_marker() {
    let org = include_str!("../../app/test/rules/corpus/avodah-zarah-mishnayos.org");
    let request = serde_json::json!({"from": "org", "to": "ksav", "text": org}).to_string();
    let reply = ksav_engine::docformat::format_request(&request).json();
    let value: serde_json::Value = serde_json::from_str(&reply)
        .unwrap_or_else(|e| panic!("the format service answered non-JSON: {e}\n{reply}"));
    assert_eq!(value["ok"], true, "the Org import refused: {reply}");
    let body = value["body"]
        .as_str()
        .unwrap_or_else(|| panic!("the import answered no body: {reply}"));

    let out = ksav_engine::compile(body, &ksav_engine::DocConfig::default());
    assert!(out.ok, "the corpus document laid out: {:?}", out.diagnostics);
    let misplaced: Vec<(String, Option<usize>)> = out
        .diagnostics
        .into_iter()
        .filter(|d| d.severity == "warning" && d.message.contains("a note marked on page"))
        .map(|d| (d.message, d.line))
        .collect();
    assert!(
        misplaced.is_empty(),
        "{} note(s) still printed on the page before their marker: {misplaced:#?}",
        misplaced.len()
    );
}
