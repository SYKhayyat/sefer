//! #22 items 1–2 — a program asking the Aramaic or rashei-tevot dictionary is
//! told what the shelf's file says, where that came from, and which edition of
//! the file it was read out of; and when nothing is told, which of the three
//! nothings it is.
//!
//! Every word in these files is invented. No dictionary ships in this tree, so
//! the fixture words say they are not a real gloss or expansion.

// A panic in a test is a failure report.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use serde_json::{json, Value};

use girsa_corpus::dictionary::{acronyms, aramaic};
use girsa_mcp::Server;

fn ask(server: &mut Server, id: u32, method: &str, params: Value) -> Value {
    let line = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
    let answer = server
        .serve(&line.to_string())
        .expect("a call with an id is answered");
    serde_json::from_str(&answer).expect("the answer is json")
}

fn tool(server: &mut Server, name: &str, arguments: Value) -> Value {
    let answered = ask(
        server,
        9,
        "tools/call",
        json!({"name": name, "arguments": arguments}),
    );
    assert!(answered.get("error").is_none(), "{answered}");
    answered["result"]["structuredContent"].clone()
}

#[test]
fn a_lexicon_with_no_file_says_so_and_a_file_says_what_it_holds() {
    let shelf = girsa_fixture::indexed();
    let mut server = Server::open(shelf.root(), shelf.personal(), shelf.index())
        .unwrap_or_else(|e| panic!("the fixture server will not open: {e}"));
    let hello = ask(
        &mut server,
        1,
        "initialize",
        json!({"protocolVersion": "2025-06-18", "capabilities": {}}),
    );
    assert_eq!(hello["result"]["protocolVersion"], json!("2025-06-18"));

    // Before either file exists, each tool says there is no file and still
    // reports the key it would have looked up.
    let absent = tool(&mut server, "aramaic", json!({"word": "קקקך"}));
    assert_eq!(absent["aramaic"], json!({"state": "no_file"}), "{absent}");
    assert_eq!(absent["word"], json!("קקקך"));
    let absent_acronym = tool(&mut server, "rashei_tevot", json!({"acronym": "קק\"ק"}));
    assert_eq!(
        absent_acronym["rashei_tevot"],
        json!({"state": "no_file"}),
        "{absent_acronym}"
    );

    // A made-up Aramaic file, with the headword written with a medial kaf and
    // the question asked with a final one.
    let aramaic_file = shelf.root().join(aramaic::FILE);
    girsa_fixture::put(
        &aramaic_file,
        &json!({
            "version": "fixture-edition-1",
            "source": "the fixture collection — invented for this test",
            "entries": [
                {"headword": "קקקכ", "meaning": "an invented gloss, not a translation"},
                {"headword": "צצצ", "meaning": "a second made-up headword", "source": "a second invented source"}
            ]
        })
        .to_string(),
    );
    let told = tool(&mut server, "aramaic", json!({"word": "קקקך"}));
    assert_eq!(told["aramaic"]["state"], json!("told"), "{told}");
    assert_eq!(told["aramaic"]["version"], json!("fixture-edition-1"));
    let entries = told["aramaic"]["entries"]
        .as_array()
        .expect("one entry under the made-up headword");
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["headword"], json!("קקקכ"));
    assert_eq!(
        entries[0]["meaning"],
        json!("an invented gloss, not a translation")
    );
    assert_eq!(
        entries[0]["source"],
        json!("the fixture collection — invented for this test")
    );

    // The other entry carries its own source.
    let other = tool(&mut server, "aramaic", json!({"word": "צצצ"}));
    assert_eq!(
        other["aramaic"]["entries"][0]["source"],
        json!("a second invented source"),
        "{other}"
    );

    // A word the file does not hold says so, and says how much the file holds.
    let silent = tool(&mut server, "aramaic", json!({"word": "זזזז"}));
    assert_eq!(
        silent["aramaic"],
        json!({
            "state": "silent",
            "version": "fixture-edition-1",
            "entries": 2,
            "headwords": 2,
        }),
        "{silent}"
    );

    // The Aramaic file did not stand in for the acronym dictionary.
    let still_absent = tool(&mut server, "rashei_tevot", json!({"acronym": "קק״ק"}));
    assert_eq!(
        still_absent["rashei_tevot"],
        json!({"state": "no_file"}),
        "{still_absent}"
    );

    let acronym_file = shelf.root().join(acronyms::FILE);
    girsa_fixture::put(
        &acronym_file,
        &json!({
            "version": "fixture-edition-2",
            "source": "the acronym fixture — invented for this test",
            "entries": [
                {"headword": "קק״ק", "meaning": "an invented expansion, not a real acronym"},
                {"headword": "קק\"ק", "meaning": "a second invented expansion of the same made-up acronym", "source": "another invented source"}
            ]
        })
        .to_string(),
    );
    let acronym = tool(&mut server, "rashei_tevot", json!({"acronym": "קק\"ק"}));
    assert_eq!(acronym["rashei_tevot"]["state"], json!("told"), "{acronym}");
    assert_eq!(
        acronym["rashei_tevot"]["version"],
        json!("fixture-edition-2")
    );
    let expansions = acronym["rashei_tevot"]["entries"]
        .as_array()
        .expect("both expansions are kept");
    assert_eq!(expansions.len(), 2);
    assert_eq!(
        expansions[0]["meaning"],
        json!("an invented expansion, not a real acronym")
    );
    assert_eq!(expansions[1]["source"], json!("another invented source"));

    // The same words with their edition taken off are not answered from.
    girsa_fixture::put(
        &aramaic_file,
        &json!({
            "source": "the fixture collection — invented for this test",
            "entries": [{"headword": "קקקכ", "meaning": "an invented gloss"}]
        })
        .to_string(),
    );
    let unread = tool(&mut server, "aramaic", json!({"word": "קקקכ"}));
    assert_eq!(unread["aramaic"]["state"], json!("unread"), "{unread}");
    assert!(
        unread["aramaic"]["why"]
            .as_str()
            .unwrap_or_default()
            .contains("aramaic.json"),
        "{unread}"
    );
    assert!(unread["aramaic"].get("entries").is_none(), "{unread}");

    // Both tools are in the list a program plans against.
    let listed = ask(&mut server, 2, "tools/list", json!({}));
    let names: Vec<&str> = listed["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .filter_map(|entry| entry["name"].as_str())
        .collect();
    assert!(names.contains(&"aramaic"), "{names:?}");
    assert!(names.contains(&"rashei_tevot"), "{names:?}");

    std::fs::remove_file(&aramaic_file).expect("the aramaic file this test wrote");
    std::fs::remove_file(&acronym_file).expect("the acronym file this test wrote");
}
