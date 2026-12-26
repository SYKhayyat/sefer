//! A correction's offsets are into `counting`, and an offset past the line is
//! refused rather than quietly folded down to the end of it.
//!
//! `girsa_app::display::Shown::base_span` clamps `to_char` to the drawn length,
//! which is right for a mouse selection that cannot run off the page and wrong
//! for offsets a program computed: `from_char: 0, to_char: 900` on a 41-letter
//! line succeeded and corrected **the whole line** — a stretch the caller never
//! named, which is the failure the correction machinery says it exists to make
//! impossible.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use serde_json::{json, Value};

use girsa_mcp::Server;

fn shelf() -> &'static girsa_fixture::Shelf {
    girsa_fixture::indexed()
}

fn layer(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("girsa-mcp-correct-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a personal layer");
    dir
}

fn server(personal: &std::path::Path) -> Server {
    let shelf = shelf();
    Server::open(shelf.root(), personal, shelf.index())
        .unwrap_or_else(|e| panic!("the fixture server will not open: {e}"))
        .writable()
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
fn a_correction_whose_offsets_run_past_the_counting_text_is_refused() {
    let personal = layer("past-the-end");
    let mut server = server(&personal);
    handshake(&mut server);
    let place = at("bavli/berakhot", &["2a", "1"]);

    let read = call(&mut server, "read", json!({"id": place}));
    let counting = read["structuredContent"]["segments"][0]["counting"]
        .as_str()
        .expect("read hands out `counting`")
        .to_string();
    let drawn = counting.chars().count();
    assert!(
        drawn > 4,
        "the fixture line is too short to test: {counting:?}"
    );

    // Past the end by a wide margin: the engine used to clamp this to the
    // whole line and report success.
    let answered = call(
        &mut server,
        "correct",
        json!({"at": place, "from_char": 0, "to_char": drawn + 100, "says": "אבג"}),
    );
    assert_eq!(
        answered["isError"],
        json!(true),
        "an offset past the line was applied to a stretch nobody named: {answered}"
    );
    let why = answered["structuredContent"]["refused"]
        .as_str()
        .unwrap_or_default();
    assert!(
        why.contains("counting") || why.contains("characters"),
        "the refusal does not say what was wrong: {why}"
    );

    // And nothing was written: the line reads with no correction on it.
    let again = call(&mut server, "read", json!({"id": place}));
    assert!(
        again["structuredContent"]["segments"][0]
            .get("corrections")
            .is_none(),
        "a refused correction was applied anyway: {again}"
    );

    // The same correction inside the line still works, so the refusal is the
    // bound and not a closed door.
    let allowed = call(
        &mut server,
        "correct",
        json!({"at": place, "from_char": 0, "to_char": drawn, "says": "אבג"}),
    );
    assert_eq!(
        allowed["isError"],
        json!(false),
        "a correction of the whole line was refused: {allowed}"
    );
}
