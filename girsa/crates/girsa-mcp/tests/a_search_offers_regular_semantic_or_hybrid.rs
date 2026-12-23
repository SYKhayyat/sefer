//! #19 on the program's side: every search offers regular, semantic or hybrid,
//! and the two groups are never one list.
//!
//! The owner's decision, as a caller sees it:
//!
//! 1. `search` defaults to **regular** — the literal engine, unchanged.
//! 2. `pick: "semantic"` runs the lane **only**: no `hits` key at all, the
//!    lane's rows under `semantic`, under the lane's label, with its coverage
//!    and its refusal.
//! 3. `pick: "hybrid"` keeps the **regular** group where it always was (the
//!    top-level fields: `hits`, `total`, …) and puts the **semantic** group in
//!    its own `semantic` object. No row crosses between them.
//! 4. A lane that cannot answer does not vanish and does not silently become
//!    the regular group: the semantic group carries its `refused` sentence and
//!    `unavailable.kind`; a hybrid answer also says `fell_back` with the kind
//!    and the sentence, and `did_not_search` carries the lane clause beside the
//!    literal one.
//! 5. A word that is not one of the three is refused by name, never defaulted.
//!
//! The fixture's personal layer has no lane setting, so the lane is **off** —
//! which is the default a fresh install has, and the state in which a program
//! must be told the lane's absence in words rather than handed an empty list.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use serde_json::{json, Value};

use girsa_mcp::Server;

fn shelf() -> &'static girsa_fixture::Shelf {
    girsa_fixture::indexed()
}

macro_rules! server_or_skip {
    () => {{
        let shelf = shelf();
        match Server::open(shelf.root(), shelf.personal(), shelf.index()) {
            Ok(server) => server,
            Err(e) => panic!("the fixture server will not open: {e}"),
        }
    }};
}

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
    assert!(
        answered.get("error").is_none(),
        "a tool refusal is a result, not a transport error: {answered}"
    );
    answered["result"]["structuredContent"].clone()
}

fn handshake(server: &mut Server) {
    let hello = ask(
        server,
        1,
        "initialize",
        json!({"protocolVersion": "2025-06-18", "capabilities": {}}),
    );
    assert_eq!(hello["result"]["protocolVersion"], json!("2025-06-18"));
}

/// A query the fixture's corpus answers lexically.
const FOUND: &str = "מאימתי קורין";

#[test]
fn the_catalogue_offers_the_three_picks_and_nothing_else() {
    let mut server = server_or_skip!();
    handshake(&mut server);
    let listed = ask(&mut server, 2, "tools/list", json!({}));
    let tools = listed["result"]["tools"].as_array().expect("tools");
    let search = tools
        .iter()
        .find(|tool| tool["name"] == json!("search"))
        .expect("search");
    let picks = search["inputSchema"]["properties"]["pick"]["enum"]
        .as_array()
        .expect("the three picks");
    let words: Vec<&str> = picks.iter().filter_map(Value::as_str).collect();
    assert_eq!(words, ["regular", "semantic", "hybrid"]);
    let told = search["description"].as_str().unwrap_or_default();
    assert!(told.contains("pick='semantic'"), "{told}");
    assert!(told.contains("never blended"), "{told}");
}

#[test]
fn the_default_search_is_regular_and_there_is_no_semantic_group_to_confuse_it() {
    let mut server = server_or_skip!();
    handshake(&mut server);
    let found = tool(&mut server, "search", json!({"query": FOUND, "limit": 3}));
    assert_eq!(found["picked"], json!("regular"), "{found}");
    assert!(
        found["total"].as_u64().unwrap_or(0) > 0,
        "the fixture answers these words: {found}"
    );
    assert!(found["hits"].is_array(), "{found}");
    assert!(
        found.get("semantic").is_none(),
        "a regular search never asked the lane and must not carry a semantic group: {found}"
    );
    assert_eq!(found["fell_back"], json!(null), "{found}");
    // An explicit `pick: "regular"` is the same search.
    let explicit = tool(
        &mut server,
        "search",
        json!({"query": FOUND, "limit": 3, "pick": "regular"}),
    );
    assert_eq!(explicit["picked"], json!("regular"));
    assert_eq!(explicit["total"], found["total"]);
}

#[test]
fn a_semantic_search_returns_the_lane_group_and_no_lexical_hits_at_all() {
    let mut server = server_or_skip!();
    handshake(&mut server);
    let found = tool(
        &mut server,
        "search",
        json!({"query": FOUND, "limit": 3, "pick": "semantic"}),
    );
    assert_eq!(found["picked"], json!("semantic"), "{found}");
    // Semantic-only: the lexical engine did not run, so there is no hits list
    // that a caller could read as *the places these words appear*.
    assert!(
        found.get("hits").is_none(),
        "a semantic search returned a lexical hits field: {found}"
    );
    assert!(found.get("total").is_none(), "{found}");
    let semantic = &found["semantic"];
    assert_eq!(semantic["showing"], json!(0), "{semantic}");
    assert_eq!(semantic["adjacent"], json!([]), "{semantic}");
    assert!(
        semantic["these_are"]
            .as_str()
            .unwrap_or_default()
            .contains("rather than by these words"),
        "the lane's rows are drawn under the lane's label: {semantic}"
    );
    assert!(
        semantic["coverage"].is_string()
            && !semantic["coverage"].as_str().unwrap_or_default().is_empty(),
        "coverage is said in every semantic answer: {semantic}"
    );
    assert!(
        semantic["refused"]
            .as_str()
            .unwrap_or_default()
            .contains("off"),
        "an off lane is a refusal with a reason, never an empty list: {semantic}"
    );
    assert_eq!(
        semantic["unavailable"]["kind"],
        json!("off"),
        "the typed half of the refusal is on the group: {semantic}"
    );
    // A semantic refusal is not a fallback: there is no regular group to fall
    // back to, and fell_back is for hybrid only.
    assert_eq!(found["fell_back"], json!(null), "{found}");
}

#[test]
fn a_hybrid_search_keeps_its_two_groups_apart_and_says_why_the_lane_did_not_run() {
    let mut server = server_or_skip!();
    handshake(&mut server);
    let regular = tool(&mut server, "search", json!({"query": FOUND, "limit": 3}));
    let hybrid = tool(
        &mut server,
        "search",
        json!({"query": FOUND, "limit": 3, "pick": "hybrid"}),
    );
    assert_eq!(hybrid["picked"], json!("hybrid"), "{hybrid}");
    // The regular group is where it always was, and it is the same answer the
    // regular pick gives — not one row more, not one row fewer.
    assert_eq!(hybrid["total"], regular["total"], "{hybrid}");
    assert_eq!(hybrid["hits"], regular["hits"], "{hybrid}");
    // The semantic group is its own object, with the lane's label, coverage and
    // refusal — and no lexical hit is in it.
    let semantic = &hybrid["semantic"];
    assert!(semantic.is_object(), "{hybrid}");
    assert!(
        semantic["these_are"]
            .as_str()
            .unwrap_or_default()
            .contains("rather than by these words"),
        "{semantic}"
    );
    assert!(semantic["coverage"].is_string(), "{semantic}");
    assert!(
        semantic["refused"]
            .as_str()
            .unwrap_or_default()
            .contains("off"),
        "{semantic}"
    );
    assert_eq!(semantic["showing"], json!(0), "{semantic}");
    // And the answer says in one place why the semantic half is not there.
    assert_eq!(hybrid["fell_back"]["kind"], json!("off"), "{hybrid}");
    assert!(
        hybrid["fell_back"]["said"]
            .as_str()
            .unwrap_or_default()
            .contains("off"),
        "{hybrid}"
    );
    // What the answer did not see carries both clauses: the literal one
    // (`Unseen`) and the lane's *nothing is in the semantic lane yet*.
    let unseen = hybrid["did_not_search"].as_str().unwrap_or_default();
    assert!(
        unseen.contains("semantic lane"),
        "the hybrid answer did not carry the lane clause: {unseen}"
    );
}

#[test]
fn a_pick_that_is_not_one_of_the_three_is_refused_by_name() {
    let mut server = server_or_skip!();
    handshake(&mut server);
    let refused = tool(
        &mut server,
        "search",
        json!({"query": FOUND, "pick": "hybred"}),
    );
    let why = refused["refused"].as_str().unwrap_or_default();
    assert!(
        why.contains("hybred")
            && why.contains("regular")
            && why.contains("semantic")
            && why.contains("hybrid"),
        "a typo is refused naming the three, not defaulted: {why}"
    );
}

#[test]
fn the_status_says_enabled_and_available_and_does_not_claim_vectors_it_did_not_count() {
    let mut server = server_or_skip!();
    handshake(&mut server);
    let status = tool(&mut server, "lane_status", json!({}));
    assert_eq!(status["enabled"], json!(false), "{status}");
    assert_eq!(status["available"], json!(false), "{status}");
    assert_eq!(status["lane"], json!("off"), "{status}");
    assert_eq!(
        status["vectors_persisted"],
        json!(null),
        "with no model nothing was counted, and false would be a claim nobody checked: {status}"
    );
    assert!(
        status["needs_full_reindex"]
            .as_array()
            .is_some_and(Vec::is_empty),
        "{status}"
    );
    assert!(
        status["coverage"]
            .as_str()
            .unwrap_or_default()
            .contains("semantic lane"),
        "{status}"
    );
}
