//! A narrowing a program names is applied or refused — never quietly dropped.
//!
//! `search` takes `sefer` and `tag` as caller-supplied words and narrows the
//! scope through `facets::narrow`, the rule a facet click goes through. A facet
//! row nobody could click narrows to nothing and `Scope::add` rightly ignores
//! it; a slug or a tag a caller typed that names nothing is a different thing:
//! the step vanished, the search ran over the whole shelf, and `scope` came back
//! empty. *Search only inside this sefer* answered with every sefer in the
//! library and said nothing about it.
//!
//! Tags are checked against the notes as they are **now**, not the catalogue as
//! it was when the server opened: a note written and tagged over the wire has to
//! be a tag a search can narrow to.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use serde_json::{json, Value};

use girsa_mcp::Server;

fn shelf() -> &'static girsa_fixture::Shelf {
    girsa_fixture::indexed()
}

/// A personal layer of its own for tests that write.
fn layer(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("girsa-mcp-narrow-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a personal layer");
    dir
}

fn server(personal: &std::path::Path, writable: bool) -> Server {
    let shelf = shelf();
    let opened = Server::open(shelf.root(), personal, shelf.index())
        .unwrap_or_else(|e| panic!("the fixture server will not open: {e}"));
    if writable {
        opened.writable()
    } else {
        opened
    }
}

fn ask(server: &mut Server, method: &str, params: Value) -> Value {
    let line = json!({"jsonrpc": "2.0", "id": 7, "method": method, "params": params});
    let answer = server
        .serve(&line.to_string())
        .expect("a call with an id is answered");
    serde_json::from_str(&answer).expect("the answer is json")
}

fn handshake(server: &mut Server) {
    ask(
        server,
        "initialize",
        json!({"protocolVersion": "2025-06-18", "capabilities": {}}),
    );
}

fn call(server: &mut Server, name: &str, arguments: Value) -> Value {
    ask(
        server,
        "tools/call",
        json!({"name": name, "arguments": arguments}),
    )["result"]
        .clone()
}

/// A place on the fixture shelf, by its address.
fn at(slug: &str, address: &[&str]) -> String {
    let work = girsa_corpus::import::read_back(shelf().root(), slug)
        .unwrap_or_else(|e| panic!("{slug}: {e}"));
    assert!(
        !work.segments.is_empty(),
        "{slug} is empty on the fixture shelf"
    );
    work.segments
        .iter()
        .find(|s| s.id.path() == address)
        .map(|s| s.id.to_string())
        .unwrap_or_else(|| panic!("{slug} has nothing at {address:?}"))
}

#[test]
fn a_search_inside_a_sefer_not_on_the_shelf_is_refused_rather_than_widened() {
    let personal = layer("sefer");
    let mut server = server(&personal, false);
    handshake(&mut server);

    let answered = call(
        &mut server,
        "search",
        json!({"query": "מאימתי", "sefer": "does/not/exist"}),
    );
    assert_eq!(
        answered["isError"],
        json!(true),
        "a sefer that is not on the shelf was answered as though it were: {answered}"
    );
    let why = answered["structuredContent"]["refused"]
        .as_str()
        .unwrap_or_default();
    assert!(
        why.contains("does/not/exist"),
        "the refusal does not name the slug: {why}"
    );
    assert!(
        answered["structuredContent"].get("hits").is_none(),
        "a refused narrowing came back with hits: {answered}"
    );
}

#[test]
fn a_search_narrowed_to_a_tag_no_note_carries_is_refused_rather_than_widened() {
    let personal = layer("unknown-tag");
    let mut server = server(&personal, false);
    handshake(&mut server);

    let answered = call(
        &mut server,
        "search",
        json!({"query": "מאימתי", "tag": "no-such-tag"}),
    );
    assert_eq!(
        answered["isError"],
        json!(true),
        "a tag nobody carries was answered as though it narrowed nothing: {answered}"
    );
    let why = answered["structuredContent"]["refused"]
        .as_str()
        .unwrap_or_default();
    assert!(
        why.contains("no-such-tag"),
        "the refusal does not name the tag: {why}"
    );
    assert!(
        answered["structuredContent"].get("hits").is_none(),
        "a refused narrowing came back with hits: {answered}"
    );
}

#[test]
fn a_tag_on_a_note_written_over_the_wire_narrows_the_search_to_that_note() {
    let personal = layer("own-tag");
    let mut server = server(&personal, true);
    handshake(&mut server);
    let place = at("bavli/berakhot", &["2a", "1"]);

    let wrote = call(
        &mut server,
        "write_note",
        json!({"at": place, "text": "הערה שלי על הדף", "tags": ["הדף שלי"]}),
    );
    assert_eq!(wrote["isError"], json!(false), "{wrote}");

    // The tag is on the note just written. Without checking the notes as they
    // are now, the catalogue built at open knows no note carries it, the step
    // is dropped and this returns every sefer in the library instead of none.
    let answered = call(
        &mut server,
        "search",
        json!({"query": "מאימתי", "tag": "הדף שלי"}),
    );
    assert_eq!(answered["isError"], json!(false), "{answered}");
    assert_eq!(
        answered["structuredContent"]["total"],
        json!(0),
        "the tag did not narrow the search to the (unindexed) note: {answered}"
    );
    assert_eq!(
        answered["structuredContent"]["scope"],
        json!("הדף שלי"),
        "the answer does not say the search was narrowed by the tag: {answered}"
    );
}
