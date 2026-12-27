//! What the shelf says about an update that stopped, and how the window runs
//! the one that refreshes the library (#21).
//!
//! # What this is
//!
//! `tools/build-a-shelf.mjs` is the one program that brings a newer Otzaria
//! library onto a shelf: it asks the release API once (`--refresh-otzaria`),
//! compares the release's provenance sha256 with the library's, downloads the
//! whole archive only when they differ, verifies it before and after it is
//! unpacked, swaps the tree in atomically and runs the five steps. The window
//! had no way to reach any of that, and could not say that a shelf was left
//! between two libraries by a run that stopped (PLAN.md, #21).
//!
//! This module is that missing half on the model side:
//!
//! - [`standing`] reads what the tool wrote under `<corpus>/.shelf-build/` and
//!   the record of the library that stands (`otzaria_latest.done`), and says
//!   whether the shelf is between two libraries — a step that began and did
//!   not finish, or a step done for another library than the one on disk;
//! - [`plan_for`] is the one command the button runs: the Node tool, the corpus
//!   and the three folders beside it, with `--refresh-otzaria` and nothing
//!   else. **Nothing here asks the network by itself** (spec §14): the command
//!   is built when a person presses the button and never before;
//! - [`run`] runs it and answers with what it said.
//!
//! # Why the tool and not a Rust rewrite
//!
//! The whole update — the zip central directory, the CRC32 of every entry, the
//! logical content hash, the delta record, the beside-and-rename swap — is
//! there, has tests, and is one implementation. A second one here would be two
//! programs whose answers about the same archive can disagree, and the archive
//! is the shelf. So the window calls the one that exists; when it cannot find
//! it, it refuses with [`crate::trouble::Code::NoUpdater`] rather than pretending.

use std::path::{Path, PathBuf};
use std::process::Stdio;

use serde::Serialize;

/// The long steps the shelf build marks, in the order it runs them.
///
/// The one list in Rust for the same names `tools/build-a-shelf.mjs` writes as
/// `<corpus>/.shelf-build/<step>.done` and `<step>.started`.
pub const STEPS: [&str; 5] = ["import", "links", "types", "companions", "index"];

/// The folder under the corpus the shelf build writes its step markers in.
const MARKERS: &str = ".shelf-build";

/// The tool a refresh runs, by the name it has in the tree.
pub const TOOL: &str = "build-a-shelf.mjs";

/// The variable a launch can set to name the tool itself, when it is not beside
/// the corpus.
pub const TOOL_VAR: &str = "GIRSA_SHELF_TOOL";

/// The variable a launch can set to name the Node executable.
pub const NODE_VAR: &str = "GIRSA_NODE";

/// How much of the tool's own output travels to the window.
///
/// A shelf build prints a great deal and its last lines are the ones that say
/// how it ended. The window shows a sentence and keeps this in the details
/// affordance (the `title`), so it is a tail rather than a log.
const SAID_LIMIT: usize = 4000;

/// What one step marker says.
///
/// `tools/build-a-shelf.mjs` writes `{ at, library, content }`. A marker from
/// before it named a library holds a bare date; that is kept with the date as
/// `at` and no library, which is exactly what it is — a step done at a time,
/// not for a library.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Marker {
    pub at: String,
    /// Which library the step was done for, as the tool names it
    /// (`sha256 <archive>`, or `content sha256 <content>`).
    pub library: Option<String>,
    /// The logical content hash of the library, when the marker names one.
    pub content: Option<String>,
}

/// One long step: what finished and what began.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StepStanding {
    pub step: String,
    /// The `<step>.done` marker, when there is one.
    pub done: Option<Marker>,
    /// The `<step>.started` marker, when a run began it and did not finish.
    pub begun: Option<Marker>,
}

/// The library that stands, as its record beside the shelf names it.
///
/// `otzaria_latest.done` is `{ sha256, content: { sha256, files, bytes }, … }`.
/// The archive hash is the one the step markers name as `sha256 <hash>`; the
/// content hash is the one they carry as `content`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Library {
    /// The archive's sha256, when the record names one.
    pub archive: Option<String>,
    /// The logical content hash of the tree, when the record names one.
    pub content: Option<String>,
}

impl Library {
    /// Whether a step marker was written for this library.
    ///
    /// The same two ways `tools/build-a-shelf.mjs`'s `isForThis` accepts a
    /// marker: the same logical content whatever archive it arrived in, or the
    /// same archive named as `sha256 <hash>`.
    #[must_use]
    pub fn holds(&self, marker: &Marker) -> bool {
        let by_content = matches!(
            (&marker.content, &self.content),
            (Some(mine), Some(theirs)) if mine == theirs
        );
        let by_archive = matches!(
            (&marker.library, &self.archive),
            (Some(named), Some(sha)) if *named == format!("sha256 {sha}")
        );
        by_content || by_archive
    }
}

/// Where the shelf stands between two libraries.
///
/// `between` is the sentence the window needs: a run began a step and did not
/// finish it, or a step is done for a different library than the one that
/// stands. The per-step rows are there so the window can say which step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Standing {
    /// Whether the shelf is between two libraries.
    pub between: bool,
    /// One row per long step, in the order the build runs them.
    pub steps: Vec<StepStanding>,
    /// The library that stands, when a record beside the shelf names it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub library: Option<Library>,
}

/// Two markers name the same library when their content agrees and is known,
/// or else when their library name agrees.
///
/// The same rule `sameLibrary` holds in `tools/build-a-shelf.mjs`.
fn same_library(one: &Marker, other: &Marker) -> bool {
    match (&one.content, &other.content) {
        (Some(mine), Some(theirs)) if mine == theirs => true,
        _ => one.library == other.library,
    }
}

/// What a marker file says, or nothing when it is not there.
fn marker(path: &Path) -> Option<Marker> {
    let text = std::fs::read_to_string(path).ok()?;
    let text = text.trim();
    let bare = |at: &str| Marker {
        at: at.to_string(),
        library: None,
        content: None,
    };
    let Ok(said) = serde_json::from_str::<serde_json::Value>(text) else {
        // A bare date, from before a marker named a library.
        return Some(bare(text));
    };
    let Some(library) = said.get("library").and_then(serde_json::Value::as_str) else {
        return Some(bare(text));
    };
    Some(Marker {
        at: said
            .get("at")
            .and_then(serde_json::Value::as_str)
            .unwrap_or(text)
            .to_string(),
        library: Some(library.to_string()),
        content: said
            .get("content")
            .and_then(serde_json::Value::as_str)
            .map(str::to_string),
    })
}

/// The record of the library that stands beside the corpus, if one does.
///
/// The shelf build keeps its libraries in a `libraries/` folder beside the
/// corpus (`<corpus>/../libraries`, its own default) and writes the record of
/// the unpacked tree to `otzaria_latest.done` there.
fn library_record(corpus: &Path) -> Option<Library> {
    let libraries = corpus.parent()?.join("libraries");
    let text = std::fs::read_to_string(libraries.join("otzaria_latest.done")).ok()?;
    let said: serde_json::Value = serde_json::from_str(&text).ok()?;
    let archive = said
        .get("sha256")
        .and_then(serde_json::Value::as_str)
        .map(str::to_string);
    let content = said
        .pointer("/content/sha256")
        .and_then(serde_json::Value::as_str)
        .map(str::to_string);
    if archive.is_none() && content.is_none() {
        return None;
    }
    Some(Library { archive, content })
}

/// Where the shelf under `corpus` stands, read off what the shelf build wrote.
///
/// Reads three kinds of small file and nothing else: `<corpus>/.shelf-build/
/// <step>.done`, `<step>.started`, and `otzaria_latest.done` beside the corpus.
/// It never touches the network and never runs anything.
#[must_use]
pub fn standing(corpus: &Path) -> Standing {
    let markers = corpus.join(MARKERS);
    let steps: Vec<StepStanding> = STEPS
        .iter()
        .map(|step| StepStanding {
            step: (*step).to_string(),
            done: marker(&markers.join(format!("{step}.done"))),
            begun: marker(&markers.join(format!("{step}.started"))),
        })
        .collect();
    let library = library_record(corpus);
    let between = is_between(&steps, library.as_ref());
    Standing {
        between,
        steps,
        library,
    }
}

/// Whether these rows are a shelf between two libraries.
///
/// A step that began and did not finish is the plain case. Otherwise, a step
/// done for another library than the one that stands — as the record beside
/// the shelf names it — is the other. Without a record to hold them to, the
/// markers are compared with each other: a shelf whose steps were done for two
/// different libraries is between them whatever the standing library is called.
fn is_between(steps: &[StepStanding], library: Option<&Library>) -> bool {
    if steps.iter().any(|step| step.begun.is_some()) {
        return true;
    }
    let done: Vec<&Marker> = steps.iter().filter_map(|step| step.done.as_ref()).collect();
    match library {
        Some(library) => done.iter().any(|marker| !library.holds(marker)),
        None => done
            .first()
            .is_some_and(|first| done.iter().skip(1).any(|other| !same_library(first, other))),
    }
}

/// What it takes to run one refresh: the program and its arguments.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Plan {
    pub program: PathBuf,
    pub args: Vec<String>,
}

impl Plan {
    /// The command as a person would type it, for a refusal or a log.
    #[must_use]
    pub fn line(&self) -> String {
        let mut out = self.program.display().to_string();
        for arg in &self.args {
            out.push(' ');
            if arg.contains(' ') {
                out.push('\u{2018}');
                out.push_str(arg);
                out.push('\u{2019}');
            } else {
                out.push_str(arg);
            }
        }
        out
    }
}

/// Where `tools/build-a-shelf.mjs` is, given where the shelf is.
///
/// `GIRSA_SHELF_TOOL` first — a launch that says exactly which tool it means
/// outranks any search. Then the two shapes a checkout has it in, looked for
/// from the corpus, the working directory and this executable outwards:
/// `<somewhere>/tools/build-a-shelf.mjs` and `<somewhere>/girsa/tools/…`.
#[must_use]
pub fn tool_near(corpus: &Path) -> Option<PathBuf> {
    if let Some(named) = std::env::var_os(TOOL_VAR) {
        let path = PathBuf::from(named);
        if path.is_file() {
            return Some(path);
        }
    }
    let mut bases: Vec<PathBuf> = corpus.ancestors().map(Path::to_path_buf).collect();
    if let Ok(cwd) = std::env::current_dir() {
        bases.extend(cwd.ancestors().map(Path::to_path_buf));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            bases.extend(dir.ancestors().map(Path::to_path_buf));
        }
    }
    let shapes: [&[&str]; 2] = [&["tools", TOOL], &["girsa", "tools", TOOL]];
    for base in bases {
        for shape in shapes {
            // One `join` per component, so the path has this platform's own
            // separators all the way down — a `join("tools/…")` leaves a
            // forward slash inside a Windows path and then the same file has
            // two spellings.
            let path = shape.iter().fold(base.clone(), |at, part| at.join(part));
            if path.is_file() {
                return Some(path);
            }
        }
    }
    None
}

/// The command a pressed button runs: the tool, the corpus, and the three
/// folders beside it the shelf build takes as flags.
///
/// `--refresh-otzaria` and nothing else: the tool asks the release API once and
/// downloads only while the release's provenance differs from the library's.
/// The flags are passed rather than left to the tool's working-directory
/// defaults because the window is not started from the folder a shelf was built
/// in.
#[must_use]
pub fn plan_with(
    node: &Path,
    tool: &Path,
    corpus: &Path,
    personal: &Path,
    libraries: &Path,
    index: &Path,
) -> Plan {
    let args = vec![
        tool.display().to_string(),
        corpus.display().to_string(),
        "--refresh-otzaria".to_string(),
        "--libraries".to_string(),
        libraries.display().to_string(),
        "--personal".to_string(),
        personal.display().to_string(),
        "--index".to_string(),
        index.display().to_string(),
    ];
    Plan {
        program: node.to_path_buf(),
        args,
    }
}

/// The plan for the shelf at `corpus` and the reader's own folder `personal`.
///
/// # Errors
///
/// When the tool is not beside the corpus, the working directory or the
/// executable and `GIRSA_SHELF_TOOL` names nothing that is there.
pub fn plan_for(corpus: &Path, personal: &Path) -> Result<Plan, String> {
    let tool = tool_near(corpus).ok_or_else(|| {
        format!(
            "no {TOOL} was found near {} (or in {TOOL_VAR}). The library is refreshed by that \
             tool, and nothing was started.",
            corpus.display()
        )
    })?;
    let beside = corpus.parent().unwrap_or(corpus);
    let node = std::env::var_os(NODE_VAR)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("node"));
    Ok(plan_with(
        &node,
        &tool,
        corpus,
        personal,
        &beside.join("libraries"),
        &beside.join("index"),
    ))
}

/// What a refresh did, as the window is told.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Refreshed {
    /// Whether the tool exited zero.
    pub ok: bool,
    /// The exit code, when it had one.
    pub code: Option<i32>,
    /// Whether the tool found the library already the newest release and
    /// fetched nothing.
    pub current: bool,
    /// The last lines the tool printed, for the details hover.
    pub said: String,
}

/// The phrase `tools/build-a-shelf.mjs` prints when the library is already the
/// newest release (`${tree} is already the newest release`).
const CURRENT: &str = "is already the newest release";

/// Keep the last [`SAID_LIMIT`] characters of what the tool said.
fn tail(text: &str) -> String {
    let trimmed = text.trim_end();
    let count = trimmed.chars().count();
    if count <= SAID_LIMIT {
        return trimmed.to_string();
    }
    let kept: String = trimmed.chars().skip(count - SAID_LIMIT).collect();
    format!("…{kept}")
}

/// Run a plan and say what it did.
///
/// Nothing here decides whether the refresh should happen; that was decided
/// when a person pressed the button. The output is collected rather than
/// streamed: it is a tail, not a progress bar, and what matters is which line
/// it ended on.
///
/// # Errors
///
/// When the program could not be started at all — Node is not on the machine,
/// or `GIRSA_NODE` names nothing there. A tool that ran and exited non-zero is
/// an answer ([`Refreshed`] with `ok: false`), not an error.
pub fn run(plan: &Plan) -> Result<Refreshed, String> {
    let output = std::process::Command::new(&plan.program)
        .args(&plan.args)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("could not start {}: {error}", plan.program.display()))?;
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    let errors = String::from_utf8_lossy(&output.stderr);
    if !errors.trim().is_empty() {
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(&errors);
    }
    Ok(Refreshed {
        ok: output.status.success(),
        code: output.status.code(),
        current: text.contains(CURRENT),
        said: tail(&text),
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("girsa-library-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(path: &Path, text: &str) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(path, text).unwrap();
    }

    const ARCHIVE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const CONTENT: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    /// A fresh corpus folder under its own root, so the `libraries/` folder the
    /// record lives in is beside it and not the temp directory itself.
    fn corpus_named(name: &str) -> PathBuf {
        let corpus = scratch(name).join("corpus");
        std::fs::create_dir_all(&corpus).unwrap();
        corpus
    }

    fn library_tree(corpus: &Path) {
        write(
            &corpus
                .parent()
                .unwrap()
                .join("libraries/otzaria_latest.done"),
            &format!(
                r#"{{"sha256":"{ARCHIVE}","content":{{"sha256":"{CONTENT}","files":3,"bytes":9}}}}"#
            ),
        );
    }

    fn marker_json(library: &str, content: Option<&str>) -> String {
        match content {
            Some(content) => format!(
                r#"{{"at":"2026-12-23T00:00:00.000Z","library":"{library}","content":"{content}"}}"#
            ),
            None => format!(r#"{{"at":"2026-12-23T00:00:00.000Z","library":"{library}"}}"#),
        }
    }

    #[test]
    fn a_shelf_with_every_step_done_for_the_library_that_stands_is_not_between() {
        let corpus = corpus_named("settled");
        library_tree(&corpus);
        for step in STEPS {
            write(
                &corpus.join(".shelf-build").join(format!("{step}.done")),
                &marker_json(&format!("sha256 {ARCHIVE}"), Some(CONTENT)),
            );
        }
        let standing = standing(&corpus);
        assert!(!standing.between, "{standing:?}");
        assert_eq!(standing.steps.len(), STEPS.len());
        assert!(standing
            .steps
            .iter()
            .all(|s| s.done.is_some() && s.begun.is_none()));
        let library = standing.library.expect("the record names the library");
        assert_eq!(library.archive.as_deref(), Some(ARCHIVE));
        assert_eq!(library.content.as_deref(), Some(CONTENT));
    }

    #[test]
    fn a_step_that_began_and_did_not_finish_leaves_the_shelf_between_two_libraries() {
        let corpus = corpus_named("unfinished");
        library_tree(&corpus);
        write(
            &corpus.join(".shelf-build/import.done"),
            &marker_json(&format!("sha256 {ARCHIVE}"), Some(CONTENT)),
        );
        write(
            &corpus.join(".shelf-build/links.started"),
            &marker_json(&format!("sha256 {ARCHIVE}"), Some(CONTENT)),
        );
        let standing = standing(&corpus);
        assert!(standing.between, "{standing:?}");
        let links = standing
            .steps
            .iter()
            .find(|s| s.step == "links")
            .expect("links is a step");
        assert!(links.begun.is_some());
        assert!(links.done.is_none());
    }

    #[test]
    fn a_step_done_for_another_library_than_the_one_that_stands_is_between() {
        let corpus = corpus_named("other-library");
        library_tree(&corpus);
        write(
            &corpus.join(".shelf-build/import.done"),
            &marker_json(&format!("sha256 {}", "c".repeat(64)), Some(&"d".repeat(64))),
        );
        let standing = standing(&corpus);
        assert!(standing.between, "{standing:?}");
    }

    #[test]
    fn a_marker_that_names_the_content_is_held_to_the_library_whatever_the_archive() {
        // A release that republishes the same seforim under another tag is the
        // same library: the content agrees even though the archive named does
        // not.
        let corpus = corpus_named("repackaged");
        library_tree(&corpus);
        write(
            &corpus.join(".shelf-build/import.done"),
            &marker_json(&format!("sha256 {}", "e".repeat(64)), Some(CONTENT)),
        );
        assert!(!standing(&corpus).between);
    }

    #[test]
    fn a_date_only_marker_is_not_taken_for_a_library() {
        let corpus = corpus_named("dated");
        library_tree(&corpus);
        write(&corpus.join(".shelf-build/import.done"), "2026-12-01");
        let standing = standing(&corpus);
        let import = standing.steps.first().expect("import is a step");
        let marker = import.done.as_ref().expect("the date is read");
        assert_eq!(marker.at, "2026-12-01");
        assert!(marker.library.is_none());
        assert!(
            standing.between,
            "a step done for no named library is not done for this one"
        );
    }

    #[test]
    fn without_a_record_a_disagreement_between_the_markers_is_between() {
        let corpus = corpus_named("no-record");
        write(
            &corpus.join(".shelf-build/import.done"),
            &marker_json(&format!("sha256 {}", "a".repeat(64)), None),
        );
        write(
            &corpus.join(".shelf-build/links.done"),
            &marker_json(&format!("sha256 {}", "b".repeat(64)), None),
        );
        assert!(standing(&corpus).between);
        // And no record with agreeing markers is not.
        write(
            &corpus.join(".shelf-build/links.done"),
            &marker_json(&format!("sha256 {}", "a".repeat(64)), None),
        );
        assert!(!standing(&corpus).between);
    }

    #[test]
    fn an_empty_shelf_is_not_between_anything() {
        let corpus = corpus_named("empty");
        let standing = standing(&corpus);
        assert!(!standing.between);
        assert!(standing.library.is_none());
        assert!(standing
            .steps
            .iter()
            .all(|s| s.done.is_none() && s.begun.is_none()));
    }

    #[test]
    fn the_plan_is_the_tool_the_corpus_and_the_three_folders_beside_it() {
        let root = scratch("plan");
        let corpus = root.join("corpus");
        let personal = root.join("personal");
        let libraries = root.join("libraries");
        let index = root.join("index");
        let tool = root.join("tools");
        let plan = plan_with(
            Path::new("node"),
            &tool.join(TOOL),
            &corpus,
            &personal,
            &libraries,
            &index,
        );
        assert_eq!(plan.program, PathBuf::from("node"));
        let args = plan.args.clone();
        assert_eq!(args[0], tool.join(TOOL).display().to_string());
        assert_eq!(args[1], corpus.display().to_string());
        assert_eq!(args[2], "--refresh-otzaria");
        // Every path flag the tool needs is given, so it does not have to be
        // run from the folder the shelf was built in.
        for (flag, value) in [
            ("--libraries", &libraries),
            ("--personal", &personal),
            ("--index", &index),
        ] {
            let at = args
                .iter()
                .position(|a| a == flag)
                .unwrap_or_else(|| panic!("{flag} is passed: {args:?}"));
            assert_eq!(args[at + 1], value.display().to_string());
        }
    }

    #[test]
    fn the_tool_is_found_in_a_checkout_where_both_shapes_of_it_live() {
        // The tree's own shape: corpus inside the project, tools one level up.
        let root = scratch("find-tool");
        let corpus = root.join("girsa").join("corpus");
        let tool = root.join("girsa").join("tools").join(TOOL);
        write(&tool, "// the tool");
        assert_eq!(tool_near(&corpus), Some(tool));
        // And once more from the outer root, where it is `girsa/tools/…`.
        let outer = root.join("corpus");
        std::fs::create_dir_all(&outer).unwrap();
        let found = tool_near(&outer).expect("the outer shape is found");
        assert!(
            found.ends_with(Path::new("girsa").join("tools").join(TOOL)),
            "{}",
            found.display()
        );
    }

    #[test]
    fn a_shelf_far_from_any_tool_has_none_and_planning_says_so() {
        let root = scratch("no-tool");
        let corpus = root.join("corpus");
        std::fs::create_dir_all(&corpus).unwrap();
        // `tool_near` also looks from the working directory and the test
        // executable outwards, and a checkout's target directory is inside one.
        // What is asserted here is the answer when nothing is there, which is
        // only reachable where this repository is not: so the test does the
        // question `plan_for` asks with a corpus whose tool it cannot find —
        // and skips the application when the checkout is one.
        if tool_near(&corpus).is_none() {
            let said = plan_for(&corpus, &root.join("personal")).unwrap_err();
            assert!(said.contains(TOOL), "{said}");
        }
    }

    #[test]
    fn run_answers_with_what_the_tool_said_and_whether_it_found_the_library_current() {
        let plan = Plan {
            program: PathBuf::from("node"),
            args: vec![
                "-e".to_string(),
                "console.log('   /libraries/otzaria_latest is already the newest release'); console.error('   (sha256 abc), skipping')".to_string(),
            ],
        };
        let answer = run(&plan).expect("node runs");
        assert!(answer.ok);
        assert_eq!(answer.code, Some(0));
        assert!(answer.current, "{}", answer.said);
        assert!(answer.said.contains("already the newest release"));
        assert!(answer.said.contains("skipping"), "{}", answer.said);
    }

    #[test]
    fn a_tool_that_fails_is_an_answer_and_not_an_error() {
        let plan = Plan {
            program: PathBuf::from("node"),
            args: vec![
                "-e".to_string(),
                "console.error('   refused: the archive is not its provenance'); process.exit(3)"
                    .to_string(),
            ],
        };
        let answer = run(&plan).expect("the tool ran");
        assert!(!answer.ok);
        assert_eq!(answer.code, Some(3));
        assert!(!answer.current);
        assert!(
            answer.said.contains("not its provenance"),
            "{}",
            answer.said
        );
    }

    #[test]
    fn a_program_that_is_not_there_is_refused_by_name() {
        let plan = Plan {
            program: PathBuf::from("girsa-no-node-here-at-all"),
            args: Vec::new(),
        };
        let said = run(&plan).unwrap_err();
        assert!(said.contains("girsa-no-node-here-at-all"), "{said}");
    }

    #[test]
    fn a_long_output_is_kept_to_its_tail() {
        let long = "x".repeat(SAID_LIMIT + 100);
        let kept = tail(&format!("{long}THE END"));
        assert!(kept.starts_with('…'));
        assert!(kept.ends_with("THE END"));
        assert!(kept.chars().count() <= SAID_LIMIT + 1);
    }
}
