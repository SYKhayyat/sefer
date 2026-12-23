//! Find parallel passages by their words, and optionally write them as
//! `parallel-to` edges of method `machine-found` (#47).
//!
//! ```sh
//! cargo run --release -p girsa-link --bin girsa-link-parallels -- \
//!     corpus --works-file works.txt --shingle 2 --min-matched 4 --coverage 0.3
//! ```
//!
//! The default prints findings as TSV to stdout (`from`, `to`, `matched`,
//! `coverage`, `longest_run`, `shared_shingles`) and a summary to stderr. With
//! `--write` it also rewrites the `edges.jsonl` shards of the selected works:
//! shipped/drawn rows are preserved byte-for-byte and any machine-found row
//! the reader touched in the personal layer is kept, so re-running the
//! detector never erases a rejection, retype, reanchor or pin. With `--truth
//! <file>` it also scores the run against pairs a person judged parallel and
//! prints the recall and the pairs it missed.

// A tool that prints a report. The library it calls does not print.
#![allow(clippy::print_stderr, clippy::print_stdout)]

use std::path::PathBuf;
use std::process::ExitCode;
use std::str::FromStr;
use std::time::Instant;

use girsa_corpus::segment::SegmentId;
use girsa_link::parallels::{self, Options};
use girsa_plain::argv::{self, Argv};

const USAGE: &str = "usage: girsa-link-parallels <corpus>
       (--all | --work <slug>... | --works-file <path>)
       [--write] [--personal <dir>] [--truth <file>]
       [--shingle N] [--min-shingles N] [--min-matched N] [--coverage F]
       [--min-words N] [--max-words N] [--max-df N] [--neighbours N]
       [--cross-work-only]

  Finds passages that share enough words to be offered as machine-found
  parallels. Text is normalized (nikud, te'amim and markup stripped; final
  letters folded; ktiv and attached prefixes tolerated where cheap).

  --all             scan every work under <corpus>/works
  --work <slug>     scan one work (repeatable)
  --works-file      newline-separated slugs to scan
  --write           write findings into <corpus>/links/<slug>/edges.jsonl as
                    method machine-found, preserving shipped rows and any
                    machine row the reader repaired
  --personal <dir>  the reader's layer, read to find repaired machine rows
  --truth <file>    score the run against pairs a person judged parallel, one
                    `from<TAB>to` of girsa segment ids per line, and print how
                    many were found and which were missed";

fn number<T: FromStr + Copy>(args: &Argv, name: &str, default: T) -> Result<T, ExitCode> {
    match args.number::<T>(name) {
        Ok(Some(value)) => Ok(value),
        Ok(None) => Ok(default),
        Err(error) => {
            eprintln!("{error}");
            Err(argv::refuse(USAGE))
        }
    }
}

/// Read the pairs a person judged parallel, one `from<TAB>to` per line.
///
/// Blank lines and lines opening with `#` are skipped. Each side is a girsa
/// segment id; a line that is not two of them names the line it is on.
fn read_truth(path: &str) -> Result<Vec<(SegmentId, SegmentId)>, String> {
    let body = std::fs::read_to_string(path).map_err(|error| format!("reading {path}: {error}"))?;
    let mut pairs = Vec::new();
    for (at, line) in body.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cells: Vec<&str> = line.split('\t').map(str::trim).collect();
        if cells.len() != 2 {
            return Err(format!(
                "{path}:{}: expected `from<TAB>to`, got {} columns",
                at + 1,
                cells.len()
            ));
        }
        let from: SegmentId = cells[0]
            .parse()
            .map_err(|error| format!("{path}:{}: {error}", at + 1))?;
        let to: SegmentId = cells[1]
            .parse()
            .map_err(|error| format!("{path}:{}: {error}", at + 1))?;
        pairs.push((from, to));
    }
    Ok(pairs)
}

fn main() -> ExitCode {
    let typed: Vec<String> = std::env::args().skip(1).collect();
    if Argv::wants_help(&typed) {
        return argv::asked(USAGE);
    }
    let args = match Argv::of(
        typed,
        &["--write", "--all", "--cross-work-only"],
        &[
            "--work",
            "--works-file",
            "--personal",
            "--truth",
            "--shingle",
            "--min-shingles",
            "--min-matched",
            "--coverage",
            "--min-words",
            "--max-words",
            "--max-df",
            "--neighbours",
        ],
    ) {
        Ok(args) => args,
        Err(error) => {
            eprintln!("{error}");
            return argv::refuse(USAGE);
        }
    };
    let Some(root) = args.word(0).map(PathBuf::from) else {
        return argv::refuse(USAGE);
    };
    if !root.join("works").is_dir() {
        eprintln!("no works tree at {}", root.join("works").display());
        return ExitCode::FAILURE;
    }

    let truth: Option<Vec<(SegmentId, SegmentId)>> = match args.value("--truth") {
        Some(path) => match read_truth(path) {
            Ok(pairs) => Some(pairs),
            Err(error) => {
                eprintln!("{error}");
                return ExitCode::FAILURE;
            }
        },
        None => None,
    };

    let defaults = Options::default();
    let options = Options {
        shingle: match number(&args, "--shingle", defaults.shingle) {
            Ok(value) => value,
            Err(code) => return code,
        },
        min_shingles: match number(&args, "--min-shingles", defaults.min_shingles) {
            Ok(value) => value,
            Err(code) => return code,
        },
        min_matched: match number(&args, "--min-matched", defaults.min_matched) {
            Ok(value) => value,
            Err(code) => return code,
        },
        min_coverage: match number(&args, "--coverage", defaults.min_coverage) {
            Ok(value) => value,
            Err(code) => return code,
        },
        min_words: match number(&args, "--min-words", defaults.min_words) {
            Ok(value) => value,
            Err(code) => return code,
        },
        max_words: match number(&args, "--max-words", defaults.max_words) {
            Ok(value) => value,
            Err(code) => return code,
        },
        max_df: match number(&args, "--max-df", defaults.max_df) {
            Ok(value) => value,
            Err(code) => return code,
        },
        neighbours: match number(&args, "--neighbours", defaults.neighbours) {
            Ok(value) => value,
            Err(code) => return code,
        },
        same_work: !args.switch("--cross-work-only"),
    };

    let mut works: Vec<String> = args
        .every("--work")
        .into_iter()
        .map(str::to_string)
        .collect();
    if let Some(path) = args.value("--works-file") {
        match std::fs::read_to_string(path) {
            Ok(body) => works.extend(
                body.lines()
                    .map(str::trim)
                    .filter(|line| !line.is_empty() && !line.starts_with('#'))
                    .map(str::to_string),
            ),
            Err(error) => {
                eprintln!("reading {path}: {error}");
                return ExitCode::FAILURE;
            }
        }
    }
    if args.switch("--all") {
        match parallels::all_works(&root) {
            Ok(all) => works.extend(all),
            Err(error) => {
                eprintln!("{error}");
                return ExitCode::FAILURE;
            }
        }
    }
    works.sort();
    works.dedup();
    if works.is_empty() {
        eprintln!("no works selected; say --all, --work <slug> or --works-file <path>");
        return argv::refuse(USAGE);
    }

    let started = Instant::now();
    let passages = match parallels::load_works(&root, &works) {
        Ok(passages) => passages,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    let loaded = started.elapsed();
    let found = parallels::find(&passages, &options);
    let found_in = started.elapsed();
    for finding in &found {
        println!(
            "{}\t{}\t{}\t{:.3}\t{}\t{}",
            finding.from,
            finding.to,
            finding.matched,
            finding.coverage,
            finding.longest_run,
            finding.shared_shingles
        );
    }
    eprintln!(
        "works={} passages={} findings={} load={:.2}s total={:.2}s",
        works.len(),
        passages.len(),
        found.len(),
        loaded.as_secs_f64(),
        found_in.as_secs_f64()
    );

    if let Some(expected) = &truth {
        let scored = parallels::recall(&found, expected);
        eprintln!(
            "truth: expected={} found={} recall={:.1}%",
            scored.expected,
            scored.found,
            scored.share() * 100.0
        );
        for (from, to) in &scored.missing {
            eprintln!("missing\t{from}\t{to}");
        }
    }

    if args.switch("--write") {
        let personal = args.value("--personal").map(PathBuf::from);
        match parallels::write_findings(&root, personal.as_deref(), &works, &found) {
            Ok(report) => eprintln!(
                "wrote: works={} written={} kept={} removed={} skipped_existing={}",
                report.works, report.written, report.kept, report.removed, report.skipped_existing
            ),
            Err(error) => {
                eprintln!("{error}");
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}
