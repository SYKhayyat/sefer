//! The coverage report against a catalogue from elsewhere (A2).
//!
//! It runs the real binary over the fixture shelf. The point is the difference
//! between *a tool that reported* and *a tool that worked*: every work the
//! other catalogue names is either matched to a sefer on this shelf or listed
//! as absent, and an absent work gets a source and a licence only where the
//! upstream file states both.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::process::Command;

use girsa_corpus::csv;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("girsa-coverage-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a scratch directory");
    dir
}

#[test]
fn the_report_marks_what_is_present_what_is_absent_and_what_has_an_upstream() {
    let fixture = girsa_fixture::shelf();
    let scratch = scratch("report");
    let catalogue = scratch.join("elsewhere.csv");
    let upstream = scratch.join("upstream.csv");
    let list = scratch.join("absent.csv");
    std::fs::write(
        &catalogue,
        "id,title,author,category,kind,licence\n\
         1,ברכות,,Talmud,text,\n\
         2,Some Sefer Nobody Has,פלוני,Responsa,scan,\n\
         3,Same Name,השני,Halakhah,text,\n",
    )
    .unwrap();
    std::fs::write(
        &upstream,
        "title,upstream,licence\n\
         Some Sefer Nobody Has,https://example.org/source.txt,CC-BY-4.0\n\
         Same Name,https://example.org/no-licence,\n",
    )
    .unwrap();

    let out = Command::new(env!("CARGO_BIN_EXE_girsa-shelf"))
        .arg(fixture.root())
        .arg(fixture.personal())
        .arg("coverage")
        .arg(&catalogue)
        .arg("--upstream")
        .arg(&upstream)
        .arg("--list")
        .arg(&list)
        .output()
        .expect("girsa-shelf runs");
    assert!(
        out.status.success(),
        "girsa-shelf coverage: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let report = String::from_utf8(out.stdout).expect("the report is UTF-8");

    assert!(
        report.contains("3 works in the catalogue compared"),
        "{report}"
    );
    assert!(report.contains("**1 present**"), "{report}");
    assert!(report.contains("**2 absent**"), "{report}");
    assert!(
        report.contains("1 of the absent works have an upstream source and a licence recorded"),
        "{report}"
    );
    assert!(report.contains("Some Sefer Nobody Has"), "{report}");
    assert!(
        report.contains("https://example.org/source.txt"),
        "{report}"
    );
    assert!(
        !report.contains("| ברכות |"),
        "a present work is not in the missing list: {report}"
    );

    let listed = std::fs::read_to_string(&list).expect("the ingestion list is written");
    let mut lines = listed.lines();
    assert_eq!(
        csv::fields(lines.next().unwrap()),
        ["title", "author", "category", "kind", "upstream", "licence"]
    );
    let missing: Vec<Vec<String>> = lines.map(csv::fields).collect();
    assert_eq!(missing.len(), 2);
    let resolved = missing
        .iter()
        .find(|row| row[0] == "Some Sefer Nobody Has")
        .unwrap();
    assert_eq!(resolved[4], "https://example.org/source.txt");
    assert_eq!(resolved[5], "CC-BY-4.0");
    let unresolved = missing.iter().find(|row| row[0] == "Same Name").unwrap();
    assert_eq!(unresolved[4], "", "no source was invented");
    assert_eq!(unresolved[5], "", "no licence was invented");

    let _ = std::fs::remove_dir_all(&scratch);
}
