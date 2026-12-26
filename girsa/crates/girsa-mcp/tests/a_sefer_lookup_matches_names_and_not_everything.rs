//! `seforim` matches a name, and a word with no name in it matches nothing.
//!
//! The lookup is `girsa_hebrew::normalize(query)` against the normalized title and
//! `contains`. The normalizer drops niqqud and punctuation, so a query that is
//! only niqqud (`ְ`) or only punctuation (`...`, `-`) normalizes to the empty
//! string — and the empty string is a substring of every title. The tool
//! answered `total: 7200` for it, a list of the whole shelf dressed up as a
//! match.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use serde_json::{json, Value};

use girsa_mcp::Server;

fn shelf() -> &'static girsa_fixture::Shelf {
    girsa_fixture::indexed()
}

fn ask(server: &mut Server, method: &str, params: Value) -> Value {
    let line = json!({"jsonrpc": "2.0", "id": 7, "method": method, "params": params});
    let answer = server
        .serve(&line.to_string())
        .expect("a call with an id is answered");
    serde_json::from_str(&answer).expect("the answer is json")
}

fn tool(server: &mut Server, name: &str, arguments: Value) -> Value {
    ask(
        server,
        "tools/call",
        json!({"name": name, "arguments": arguments}),
    )["result"]["structuredContent"]
        .clone()
}

#[test]
fn a_title_query_with_no_letters_in_it_matches_no_sefer() {
    let mut server = Server::open(shelf().root(), shelf().personal(), shelf().index())
        .unwrap_or_else(|e| panic!("the fixture server will not open: {e}"));
    ask(
        &mut server,
        "initialize",
        json!({"protocolVersion": "2025-06-18", "capabilities": {}}),
    );

    for query in ["\u{05B0}", "\u{05B0}\u{05B4}", "...", "-"] {
        let answered = tool(&mut server, "seforim", json!({"title": query}));
        assert_eq!(
            answered["total"],
            json!(0),
            "{query:?} matched the whole shelf: {}",
            &answered.to_string().chars().take(300).collect::<String>()
        );
        assert_eq!(
            answered["seforim"].as_array().map(Vec::len),
            Some(0),
            "{query:?}"
        );
    }

    // And an ordinary name still finds its sefer.
    let named = tool(&mut server, "seforim", json!({"title": "ברכות"}));
    assert!(
        named["total"].as_u64().unwrap_or(0) > 0,
        "a real title found nothing: {named}"
    );
}
