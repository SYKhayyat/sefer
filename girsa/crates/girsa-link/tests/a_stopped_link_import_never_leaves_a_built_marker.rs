//! F19: an import that rewrites the graph must take the derived caches down
//! before it touches the first shard. The incoming half is then unknown from
//! the moment the old graph stops being whole, not after the last flush.
//!
//! A panic in a test is a failure report.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::{Path, PathBuf};

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("girsa-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

#[test]
fn an_import_that_stops_after_its_first_flush_leaves_the_incoming_half_unknown() {
    // A shelf that already has a built inbound cache: the old graph's derived
    // copy, its masks, its built marker, and the beside-suggestion table.
    let dir = scratch("link-import-stopped");
    let corpus = dir.join("corpus");
    copy_tree(girsa_fixture::linked().root(), &corpus);
    let fixture_works = fs::read_dir(corpus.join("works")).unwrap().count();
    assert!(fixture_works > 0, "the fixture has seforim to import");
    let slug = "bavli/berakhot";
    let work = corpus.join("links").join(slug);
    assert!(
        work.join("edges.jsonl").is_file(),
        "fixture links are built"
    );
    let old_edges = fs::read(work.join("edges.jsonl")).unwrap();
    fs::write(work.join("inbound.jsonl"), "{\"old\":true}\n").unwrap();
    fs::write(work.join("inbound.landing"), "old\n").unwrap();
    fs::write(work.join("touching.bits"), "old\n").unwrap();
    fs::write(corpus.join("links/inbound.built"), "GENERATED\n").unwrap();
    fs::write(corpus.join("links/companions.jsonl"), "# old\n").unwrap();

    // Hold the importer before its first flush, after it has invalidated the
    // derived caches and before it reads the input. It has not touched a shard
    // yet; if it waits to invalidate until after the flush, the old built
    // marker is still lying there now. The sentinel file is the portable hold:
    // a POSIX FIFO is not visible to a native process on Windows.
    let hold = dir.join("hold");
    fs::write(&hold, "hold\n").unwrap();
    let library = dir.join("library");
    fs::create_dir_all(&library).unwrap();
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_girsa-link-import"))
        .arg(&corpus)
        .arg(&library)
        .env("GIRSA_LINK_IMPORT_HOLD", &hold)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("starts girsa-link-import");

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    // The cleanup removes the derived files one by one in directory order, so
    // wait for all of them, not only the first one gone.
    let derived = [
        corpus.join("links/inbound.built"),
        corpus.join("links/companions.jsonl"),
        work.join("inbound.jsonl"),
        work.join("inbound.landing"),
        work.join("touching.bits"),
    ];
    while derived.iter().any(|path| path.exists()) {
        if let Some(status) = child.try_wait().unwrap() {
            panic!("girsa-link-import exited ({status}) while still holding the built marker");
        }
        assert!(
            std::time::Instant::now() < deadline,
            "girsa-link-import did not invalidate before waiting for its input"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }

    assert!(
        !work.join("inbound.jsonl").exists(),
        "old inbound half is gone"
    );
    assert!(
        !work.join("inbound.landing").exists(),
        "old landing is gone"
    );
    assert!(!work.join("touching.bits").exists(), "old masks are gone");
    assert!(
        !corpus.join("links/companions.jsonl").exists(),
        "old companions are gone"
    );
    assert_eq!(
        fs::read(work.join("edges.jsonl")).unwrap(),
        old_edges,
        "the old outgoing graph is still whole while the import has not published"
    );

    // Release the hold and let the import finish. The incoming half stays
    // unknown until girsa-link-types rebuilds it; there is never a built marker
    // over a graph it was not built from.
    fs::remove_file(&hold).unwrap();
    let status = child.wait().expect("waits");
    assert!(status.success(), "fixture import succeeds: {status}");
    assert!(!corpus.join("links/inbound.built").exists());
    assert!(!corpus.join("links/inbound.jsonl").exists());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_run_that_spilled_and_stopped_leaves_the_old_shards_and_no_built_marker() {
    // The other half of F19: a run that has already spilled a batch beside the
    // tree and then stops leaves every old `edges.jsonl` byte-for-byte whole,
    // and the incoming cache unpublished rather than marked built.
    let dir = scratch("link-import-spilled");
    let corpus = dir.join("corpus");
    copy_tree(girsa_fixture::linked().root(), &corpus);
    let slug = "bavli/berakhot";
    let shard = girsa_link::store::edges_path(&corpus, slug);
    let before = fs::read(&shard).unwrap();
    assert!(
        !before.is_empty(),
        "the fixture has an old shard to preserve"
    );

    let edge = girsa_link::Edge {
        from: girsa_link::Anchor::point("girsa:bavli/berakhot/2a:1#1".parse().unwrap()),
        to: girsa_link::Anchor::point("girsa:bavli/berakhot/2a:2#2".parse().unwrap()),
        edge_type: girsa_link::EdgeType::CommentsOn,
        method: girsa_link::Method::SefariaSeed,
        direction: girsa_link::Direction::NotRecorded,
        source_label: "commentary".into(),
    };

    let mut outgoing = girsa_link::store::Writer::default();
    outgoing.push(&edge);
    outgoing.spill(&corpus).expect("spills beside the shard");
    // Stopped before the final flush: forget the writer so its Drop does not
    // even clean up, as a killed process would not.
    std::mem::forget(outgoing);
    assert_eq!(
        fs::read(&shard).unwrap(),
        before,
        "the old outgoing shard is whole after a spill that was never published"
    );

    // The fixture ships a built cache; the state a spill must not invent a
    // marker over is the unbuilt one `girsa-link-import` leaves behind.
    fs::remove_file(corpus.join("links/inbound.built")).unwrap();
    let mut incoming = girsa_link::inbound::Writer::default();
    incoming.push(&edge);
    incoming.spill(&corpus).expect("spills the incoming cache");
    std::mem::forget(incoming);
    assert!(
        !girsa_link::inbound::built(&corpus),
        "a cache spilled and not published is never marked built"
    );
    let _ = fs::remove_dir_all(&dir);
}
