//! Finding parallels by their words (#47).
//!
//! The graph used to contain only claims somebody made: a corpus label or a
//! link the reader drew. This module adds a third source, and says so on every
//! edge it writes: [`Method::MachineFound`]. It compares the words of two
//! places, with nikud and te'amim stripped, and proposes `parallel-to` links
//! between lines that share enough of them.
//!
//! # What it is not
//!
//! It is not a reader. A machine-found edge is never presented as a curated
//! fact ([`crate::repair::Repaired::is_curated`] refuses it until a person
//! confirms or draws one), and it is stored with its own method so it can
//! never be confused with a shipped seed or a hand-drawn claim. A reader who
//! rejects it, retypes it, moves its anchors or pins a span stores that
//! judgement in the personal layer under the edge's anchor name, exactly as
//! for a shipped edge; re-running [`write_findings`] keeps every machine row
//! the reader has touched.
//!
//! # How it finds one
//!
//! Two passes over the passages, both cheap in memory:
//!
//! 1. **Candidates — word shingles.** Every passage becomes a sorted set of
//!    k-word shingles over canonical words (final letters folded, nikud gone,
//!    internal `ו`/`י` folded where that is a spelling difference, common
//!    prefixes peeled). An inverted index holds each shingle only while it
//!    appears in at most [`Options::max_df`] passages; anything more common
//!    than that is a stock phrase and is dropped. Pairs sharing at least
//!    [`Options::min_shingles`] shingles go on.
//! 2. **Verification — alignment.** For each candidate pair a word-level LCS
//!    gives `matched` words and `coverage = matched / min(len_a, len_b)`,
//!    plus the longest contiguous run. Only pairs passing
//!    [`Options::min_matched`] and [`Options::min_coverage`] become findings.
//!
//! # Where this fails, by construction
//!
//! Paraphrase with different words scores near zero, which is the point of
//! measuring words and not ideas. Short quotations — fewer words than
//! [`Options::min_matched`] — cannot pass, and short passages shorter than
//! [`Options::min_words`] are not indexed at all. A stock phrase repeated
//! across many works is dropped by the document-frequency cap rather than
//! offered as a parallel. These are reported in the measurement rather than
//! papered over with a lower threshold that lets the stock phrases through.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;

use girsa_corpus::beside;
use girsa_corpus::import::{work_dir, Segment};
use girsa_corpus::segment::SegmentId;

use crate::repair::{name_of, Repairs};
use crate::store::{edges_path, Row};
use crate::{Anchor, Direction, Edge, EdgeType, Method};

/// How the detector looks for parallels.
///
/// Every field is deliberately a knob: the measurement in the issue's report
/// tried several values and the defaults below are the operating point it
/// chose, not a claim of magic. On the 39 Tanakh books they give about 86% of
/// the hand-built ground-truth pairs with ~2.7k findings in ~1.2s; raising
/// `max_df` to 50 more than doubles the findings and adds mostly stock
/// formulas. `girsa-link-parallels --truth <file>` scores a run against a list
/// of pairs a person judged parallel ([`recall`]), so a knob is changed
/// against a measurement rather than a guess.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Options {
    /// Words per shingle in the candidate index. 2 catches short scriptural
    /// parallels; 3 is stricter and misses most of them.
    pub shingle: usize,
    /// How many shingles two passages must share to be worth aligning.
    pub min_shingles: u32,
    /// Fewest matched words (in order, by LCS) for a finding.
    pub min_matched: usize,
    /// `matched / min(words_a, words_b)` must reach this.
    pub min_coverage: f32,
    /// Passages shorter than this many canonical words are not indexed.
    pub min_words: usize,
    /// Passages longer than this are not indexed — the LCS is quadratic and a
    /// paragraph-sized commentary is not the unit of a parallel claim here.
    pub max_words: usize,
    /// A shingle appearing in more passages than this is a stock phrase and is
    /// dropped from the candidate index.
    pub max_df: usize,
    /// Allow two places in the same work to be parallel (Psalms 14 and 53).
    pub same_work: bool,
    /// In the same work, skip passages this close together in reading order —
    /// a line next to itself is not a parallel.
    pub neighbours: usize,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            shingle: 2,
            min_shingles: 2,
            min_matched: 4,
            min_coverage: 0.4,
            min_words: 4,
            max_words: 600,
            max_df: 4,
            same_work: true,
            neighbours: 2,
        }
    }
}

/// One passage as the detector sees it: its permanent name and its canonical
/// words in reading order.
#[derive(Debug, Clone)]
pub struct Passage {
    pub id: SegmentId,
    pub work: String,
    pub keys: Vec<String>,
}

impl Passage {
    /// Prepare one passage's text. HTML/XML markup is removed first so a tag
    /// class never becomes a Hebrew word, then the tree's one normalizer
    /// strips nikud and te'amim and folds final letters.
    #[must_use]
    pub fn of_text(id: SegmentId, text: &str) -> Self {
        let clean = strip_markup(text);
        let mut keys = Vec::new();
        girsa_hebrew::for_each_token(&clean, |word, _, _| {
            let key = canonical(word);
            if !key.is_empty() {
                keys.push(key);
            }
        });
        let work = id.work().to_string();
        Self { id, work, keys }
    }
}

/// One pair the detector judged parallel.
#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    /// Canonical direction: the lexicographically earlier work/id is `from`.
    pub from: SegmentId,
    pub to: SegmentId,
    /// Longest common subsequence of canonical words.
    pub matched: usize,
    /// `matched / min(words_from, words_to)`.
    pub coverage: f32,
    /// Longest contiguous matched run.
    pub longest_run: usize,
    /// Shingles shared in the candidate index.
    pub shared_shingles: u32,
}

impl Finding {
    /// The edge this finding becomes. Always `parallel-to`, always
    /// [`Method::MachineFound`], never by hand, never a shipped seed.
    #[must_use]
    pub fn edge(&self) -> Edge {
        Edge {
            from: Anchor::point(self.from.clone()),
            to: Anchor::point(self.to.clone()),
            edge_type: EdgeType::ParallelTo,
            method: Method::MachineFound,
            direction: Direction::NotRecorded,
            source_label: String::new(),
        }
    }
}

/// How many of a person's expected parallel pairs a run found (#47).
///
/// A measurement of *how good the automatic detection is* needs two sides:
/// what the run proposed, and the pairs somebody judged parallel beforehand.
/// `expected` is the second side, one `(from, to)` pair of refs per line. A
/// pair counts as found only when a finding names exactly those two places —
/// in either direction, because the direction a person wrote a pair down in
/// is not a claim about the texts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Recall {
    /// Pairs in the expectation.
    pub expected: usize,
    /// Pairs some finding named.
    pub found: usize,
    /// The pairs no finding named, in the expectation's order.
    pub missing: Vec<(SegmentId, SegmentId)>,
}

impl Recall {
    /// The share of the expected pairs that were found; `0.0` when there were
    /// none to find.
    #[must_use]
    pub fn share(&self) -> f32 {
        if self.expected == 0 {
            return 0.0;
        }
        #[allow(clippy::cast_precision_loss)]
        let found = self.found as f32;
        #[allow(clippy::cast_precision_loss)]
        let expected = self.expected as f32;
        found / expected
    }
}

/// Score `findings` against the pairs `expected` judged parallel.
///
/// `missing` is the useful half beside the number: a recall says how good the
/// detector is on the whole sample, and the list of pairs nobody found says
/// where a threshold change hurts.
#[must_use]
pub fn recall(findings: &[Finding], expected: &[(SegmentId, SegmentId)]) -> Recall {
    let named: HashSet<(String, String)> = findings
        .iter()
        .map(|finding| (finding.from.to_string(), finding.to.to_string()))
        .collect();
    let mut scored = Recall {
        expected: expected.len(),
        ..Recall::default()
    };
    for (from, to) in expected {
        let (one, two) = (from.to_string(), to.to_string());
        let hit = named.contains(&(one.clone(), two.clone()))
            || named.contains(&(two.clone(), one.clone()));
        if hit {
            scored.found += 1;
        } else {
            scored.missing.push((from.clone(), to.clone()));
        }
    }
    scored
}

/// What went wrong reading the text the detector was pointed at.
#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("reading {path}: {source}")]
    Read {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("parsing {path}: {source}")]
    Parse {
        path: String,
        #[source]
        source: serde_json::Error,
    },
}

/// Read one work's passages from `corpus/works/<slug>/segments.jsonl`.
/// Headings and pages with no words are still segments in the corpus but not
/// candidates here; segments whose kind has no words are skipped.
///
/// # Errors
///
/// If the file cannot be read or a row does not parse.
pub fn load_work(root: &Path, slug: &str) -> Result<Vec<Passage>, LoadError> {
    let path = work_dir(root, slug).join("segments.jsonl");
    let body = std::fs::read_to_string(&path).map_err(|source| LoadError::Read {
        path: path.display().to_string(),
        source,
    })?;
    let mut passages = Vec::new();
    for line in body.lines().filter(|line| !line.trim().is_empty()) {
        let segment: Segment = serde_json::from_str(line).map_err(|source| LoadError::Parse {
            path: path.display().to_string(),
            source,
        })?;
        if !segment.kind.has_words() {
            continue;
        }
        passages.push(Passage::of_text(segment.id, &segment.text));
    }
    Ok(passages)
}

/// Read several works, in the order given, and flatten them into passages.
///
/// # Errors
///
/// If any work cannot be read or parsed; the message names the file.
pub fn load_works(root: &Path, slugs: &[String]) -> Result<Vec<Passage>, LoadError> {
    let mut passages = Vec::new();
    for slug in slugs {
        passages.extend(load_work(root, slug)?);
    }
    Ok(passages)
}

/// All works under `corpus/works`, sorted by slug, so a full scan is
/// deterministic. A work's slug is read from its `work.json`; the directory
/// path matches it for every corpus this tree writes, but the metadata is the
/// authority.
///
/// # Errors
///
/// If the works directory cannot be walked.
pub fn all_works(root: &Path) -> Result<Vec<String>, LoadError> {
    let works = root.join("works");
    let mut found = BTreeSet::new();
    let mut stack = vec![works.clone()];
    while let Some(dir) = stack.pop() {
        let entries = std::fs::read_dir(&dir).map_err(|source| LoadError::Read {
            path: dir.display().to_string(),
            source,
        })?;
        for entry in entries {
            let entry = entry.map_err(|source| LoadError::Read {
                path: dir.display().to_string(),
                source,
            })?;
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.file_name().and_then(|n| n.to_str()) == Some("segments.jsonl") {
                if let Some(work_dir) = path.parent() {
                    let meta = work_dir.join("work.json");
                    if let Ok(body) = std::fs::read_to_string(&meta) {
                        if let Ok(value) = serde_json::from_str::<serde_json::Value>(&body) {
                            if let Some(slug) = value.get("slug").and_then(|v| v.as_str()) {
                                found.insert(slug.to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(found.into_iter().collect())
}

/// Run the detector over already-loaded passages.
#[must_use]
pub fn find(passages: &[Passage], options: &Options) -> Vec<Finding> {
    if options.shingle == 0 || options.min_words == 0 || options.max_df == 0 {
        return Vec::new();
    }
    // A passage too short or too long is not a candidate at all. This is what
    // makes a short quotation unanswerable by construction: the report says so
    // rather than pretending a 2-word match is a parallel.
    let eligible: Vec<bool> = passages
        .iter()
        .map(|p| {
            p.keys.len() >= options.min_words.max(options.shingle)
                && p.keys.len() <= options.max_words
        })
        .collect();

    // First pass: the document frequency of every shingle. A shingle that
    // turns out to appear in more than `max_df` passages is a stock phrase and
    // is dropped completely — its earlier occurrences included. Counting pair
    // evidence while the list was still growing would leave a formula's first
    // `max_df` copies paired with each other, which is the false positive the
    // cap exists to prevent.
    let mut postings: HashMap<u64, Option<Vec<u32>>> = HashMap::new();
    for (i, passage) in passages.iter().enumerate() {
        if !eligible[i] {
            continue;
        }
        for hash in shingle_hashes(&passage.keys, options.shingle) {
            match postings.entry(hash) {
                std::collections::hash_map::Entry::Vacant(vacant) => {
                    vacant.insert(Some(vec![i as u32]));
                }
                std::collections::hash_map::Entry::Occupied(mut occupied) => {
                    let slot = occupied.get_mut();
                    let too_common = match slot {
                        None => false,
                        Some(list) => {
                            if list.len() >= options.max_df {
                                // Adding this passage takes the shingle past
                                // its document-frequency cap: a stock phrase,
                                // not evidence. Drop every occurrence seen so
                                // far too.
                                true
                            } else {
                                list.push(i as u32);
                                false
                            }
                        }
                    };
                    if too_common {
                        *slot = None;
                    }
                }
            }
        }
    }

    // Second pass: pair evidence only from shingles that stayed under the cap.
    let mut pair_counts: HashMap<u64, u32> = HashMap::new();
    for list in postings.values().flatten() {
        for (x, &a) in list.iter().enumerate() {
            for &b in &list[x + 1..] {
                let (a, b) = (a as usize, b as usize);
                if allowed_pair(passages, a, b, options) {
                    *pair_counts.entry(pair_key(a, b)).or_insert(0) += 1;
                }
            }
        }
    }

    let mut findings = Vec::new();
    for (key, shared) in pair_counts {
        if shared < options.min_shingles {
            continue;
        }
        let (a, b) = decode_pair(key);
        let pa = &passages[a as usize];
        let pb = &passages[b as usize];
        let (from, to) = if before(pa, pb) { (pa, pb) } else { (pb, pa) };
        let shortest = from.keys.len().min(to.keys.len());
        if shortest < options.min_words {
            continue;
        }
        let (matched, longest_run) = align(&from.keys, &to.keys);
        #[allow(clippy::cast_precision_loss)]
        let coverage = matched as f32 / shortest as f32;
        if matched >= options.min_matched && coverage >= options.min_coverage {
            findings.push(Finding {
                from: from.id.clone(),
                to: to.id.clone(),
                matched,
                coverage,
                longest_run,
                shared_shingles: shared,
            });
        }
    }
    findings.sort_by(|a, b| {
        a.from
            .to_string()
            .cmp(&b.from.to_string())
            .then_with(|| a.to.to_string().cmp(&b.to.to_string()))
    });
    findings
}

/// What [`write_findings`] did to the graph.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WriteReport {
    /// Works whose shard was considered.
    pub works: usize,
    /// Fresh machine rows written.
    pub written: usize,
    /// Machine rows kept because the reader had said something about them.
    pub kept: usize,
    /// Untouched machine rows removed (a re-run no longer finds them).
    pub removed: usize,
    /// Findings not written because a shipped/drawn edge already names the
    /// exact same pair (which would otherwise share one repair key).
    pub skipped_existing: usize,
}

/// Write findings into the corpus link shards, preserving everything else.
///
/// The rule that makes a detector safe to re-run:
///
/// * rows that are not machine-found are passed through byte-for-byte;
/// * a machine row the reader has judged, retyped, reanchored or pinned is
///   passed through too, under its stored anchors, even if the detector no
///   longer proposes it — so a rejection is never silently forgotten;
/// * an untouched machine row is replaced by what this run proposes, and old
///   untouched ones no longer found disappear;
/// * a fresh finding whose exact anchor pair a shipped/drawn edge already has
///   is skipped rather than added as a second row with the same repair key.
///
/// # Errors
///
/// If a shard cannot be read or written.
pub fn write_findings(
    root: &Path,
    personal: Option<&Path>,
    selected_works: &[String],
    findings: &[Finding],
) -> Result<WriteReport, LoadError> {
    let repairs = match personal {
        Some(path) => Repairs::open(path).0,
        None => Repairs::nowhere(),
    };
    let mut by_work: BTreeMap<String, Vec<&Finding>> = BTreeMap::new();
    for finding in findings {
        by_work
            .entry(finding.from.work().to_string())
            .or_default()
            .push(finding);
    }
    let mut works: BTreeSet<String> = selected_works.iter().cloned().collect();
    for finding in findings {
        works.insert(finding.from.work().to_string());
    }
    let mut report = WriteReport {
        works: works.len(),
        ..WriteReport::default()
    };
    for slug in works {
        let path = edges_path(root, &slug);
        let existing = if path.is_file() {
            std::fs::read_to_string(&path).map_err(|source| LoadError::Read {
                path: path.display().to_string(),
                source,
            })?
        } else {
            String::new()
        };
        let mut out_lines: Vec<String> = Vec::new();
        let mut kept_names: HashSet<String> = HashSet::new();
        let mut non_machine_names: HashSet<String> = HashSet::new();
        for line in existing.lines().filter(|line| !line.trim().is_empty()) {
            match serde_json::from_str::<Row>(line) {
                Ok(row) if row.method == Method::MachineFound.as_str() => {
                    let name = format!("{} → {}", row.from, row.to);
                    if repairs.says_anything_about(&name) {
                        kept_names.insert(name);
                        out_lines.push(line.to_string());
                        report.kept += 1;
                    } else {
                        report.removed += 1;
                    }
                }
                Ok(row) => {
                    non_machine_names.insert(format!("{} → {}", row.from, row.to));
                    out_lines.push(line.to_string());
                }
                Err(_) => out_lines.push(line.to_string()),
            }
        }
        if let Some(these) = by_work.get(&slug) {
            for finding in these {
                let edge = finding.edge();
                let row = Row::of(&edge);
                let line = serde_json::to_string(&row).map_err(|source| LoadError::Parse {
                    path: path.display().to_string(),
                    source,
                })?;
                let name = name_of(&edge);
                if kept_names.contains(&name) {
                    continue;
                }
                if non_machine_names.contains(&name) {
                    report.skipped_existing += 1;
                    continue;
                }
                out_lines.push(line);
                report.written += 1;
            }
        }
        if out_lines.is_empty() && !path.is_file() {
            continue;
        }
        let mut body = out_lines.join("\n");
        if !body.is_empty() {
            body.push('\n');
        }
        beside::write(&path, body).map_err(|source| LoadError::Read {
            path: path.display().to_string(),
            source,
        })?;
    }
    Ok(report)
}

/// Strip HTML tags and entities before normalization. The corpus keeps some
/// inline markup (`<span class="mam-kq">`, `&thinsp;`); without this the class
/// names become ASCII words and fill every shingle with `span class mam`.
fn strip_markup(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut it = text.chars().peekable();
    let mut in_tag = false;
    let mut in_brace = false;
    while let Some(c) = it.next() {
        if in_tag {
            if c == '>' {
                in_tag = false;
                out.push(' ');
            }
            continue;
        }
        if in_brace {
            // Editorial markers like `{ס}` and `{פ}` are not words; without
            // this their Hebrew letter would become a one-letter token.
            if c == '}' {
                in_brace = false;
                out.push(' ');
            }
            continue;
        }
        if c == '<' {
            in_tag = true;
            continue;
        }
        if c == '{' {
            in_brace = true;
            continue;
        }
        if c == '&' {
            // Skip an entity up to its semicolon, or leave the following
            // non-alphanumeric character for the normalizer to decide on.
            while let Some(next) = it.peek().copied() {
                if next == ';' {
                    it.next();
                    break;
                }
                if next.is_ascii_alphanumeric() || next == '#' {
                    it.next();
                } else {
                    break;
                }
            }
            out.push(' ');
            continue;
        }
        out.push(c);
    }
    out
}

/// The canonical form one word is indexed under.
///
/// Peel a common Hebrew prefix while the word stays long enough to still be a
/// word (a four-letter word loses at most the prefixes that are safe there),
/// then fold internal `ו`/`י`, which is the cheap ktiv male/chaser tolerance:
/// `אפפוני` and `אפפני` agree, `כוהן` and `כהן` agree, and `שמים` does not
/// collapse into `מים` because a four-letter word keeps its first letter.
fn canonical(word: &str) -> String {
    let unquoted: String = word.chars().filter(|c| *c != '\'' && *c != '"').collect();
    let chars: Vec<char> = unquoted.chars().collect();
    let mut start = 0usize;
    while chars.len() - start > 3 {
        let left = chars.len() - start;
        let c = chars[start];
        let prefix = matches!(c, 'ו' | 'ה' | 'ב' | 'כ' | 'ל' | 'מ' | 'ש' | 'ד');
        let short_safe = matches!(c, 'ו' | 'ה' | 'ב' | 'כ' | 'ל');
        if prefix && (left >= 5 || short_safe) {
            start += 1;
        } else {
            break;
        }
    }
    let tail = &chars[start..];
    if tail.len() <= 3 {
        return tail.iter().collect();
    }
    let mut folded = String::with_capacity(tail.len());
    folded.push(tail[0]);
    for &c in &tail[1..tail.len() - 1] {
        if c != 'ו' && c != 'י' {
            folded.push(c);
        }
    }
    folded.push(tail[tail.len() - 1]);
    folded
}

fn shingle_hashes(keys: &[String], k: usize) -> Vec<u64> {
    if k == 0 || keys.len() < k {
        return Vec::new();
    }
    let mut hashes = Vec::with_capacity(keys.len() - k + 1);
    for start in 0..=keys.len() - k {
        let mut hash = 1_469_598_103_934_665_603u64;
        for key in &keys[start..start + k] {
            for byte in key.as_bytes() {
                hash ^= u64::from(*byte);
                hash = hash.wrapping_mul(1_099_511_628_211);
            }
            hash ^= 0xff;
            hash = hash.wrapping_mul(1_099_511_628_211);
        }
        hashes.push(hash);
    }
    hashes.sort_unstable();
    hashes.dedup();
    hashes
}

fn pair_key(a: usize, b: usize) -> u64 {
    let (lo, hi) = if a < b { (a, b) } else { (b, a) };
    ((lo as u64) << 32) | (hi as u64)
}

fn decode_pair(key: u64) -> (u32, u32) {
    ((key >> 32) as u32, (key & 0xffff_ffff) as u32)
}

fn allowed_pair(passages: &[Passage], a: usize, b: usize, options: &Options) -> bool {
    if a == b {
        return false;
    }
    if passages[a].work == passages[b].work {
        if !options.same_work {
            return false;
        }
        if a.abs_diff(b) <= options.neighbours {
            return false;
        }
    }
    true
}

fn before(a: &Passage, b: &Passage) -> bool {
    a.work
        .cmp(&b.work)
        .then_with(|| a.id.to_string().cmp(&b.id.to_string()))
        .is_le()
}

/// Word-level LCS and longest contiguous run over canonical keys.
fn align(a: &[String], b: &[String]) -> (usize, usize) {
    let width = b.len();
    let mut previous = vec![0u32; width + 1];
    let mut current = vec![0u32; width + 1];
    let mut run_previous = vec![0u32; width + 1];
    let mut run_current = vec![0u32; width + 1];
    let mut longest = 0u32;
    for word in a {
        for j in 1..=width {
            if *word == b[j - 1] {
                current[j] = previous[j - 1] + 1;
                run_current[j] = run_previous[j - 1] + 1;
                if run_current[j] > longest {
                    longest = run_current[j];
                }
            } else {
                current[j] = previous[j].max(current[j - 1]);
                run_current[j] = 0;
            }
        }
        std::mem::swap(&mut previous, &mut current);
        std::mem::swap(&mut run_previous, &mut run_current);
    }
    (previous[width] as usize, longest as usize)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::repair::Verdict;
    use girsa_corpus::segment::Ordinal;

    fn id(work: &str, n: u32) -> SegmentId {
        SegmentId::new(work, vec!["1".into()], Ordinal::root(n))
    }

    fn passage(work: &str, n: u32, text: &str) -> Passage {
        Passage::of_text(id(work, n), text)
    }

    #[test]
    fn a_shared_biblical_verse_is_found_with_nikud_and_spelling_difference() {
        let a = passage(
            "ii-samuel",
            1,
            "וַיֹּאמַר יְהוָה סַלְעִי וּמְצֻדָתִי וּמְפַלְטִי לִי אֱלֹהֵי צוּרִי אֶחֱסֶה בּוֹ",
        );
        let b = passage(
            "psalms",
            1,
            "ויאמר יהוה סלעי ומצודתי ומפלטי לי אלהי צורי אחסה בו מגני וקרן ישעי",
        );
        let found = find(&[a, b], &Options::default());
        assert_eq!(found.len(), 1, "{found:#?}");
        assert_eq!(found[0].from.work(), "ii-samuel");
        assert_eq!(found[0].to.work(), "psalms");
        assert!(found[0].matched >= 4);
        assert!(found[0].longest_run >= 3);
    }

    #[test]
    fn a_formula_seen_in_more_passages_than_the_cap_is_dropped_from_its_first_copies_too() {
        // Five copies of the same royal-summary formula in five works. At a
        // cap of three every shingle is a stock phrase and must contribute
        // nothing — including the first three copies. Counting pairs while the
        // posting list was still growing would have kept C(3,2) of them.
        let text = "ויתר דברי המלך וכל אשר עשה הלא הם כתובים על ספר דברי הימים למלכי ישראל";
        let passages: Vec<Passage> = (1..=5)
            .map(|n| passage(&format!("w{n}"), 1, text))
            .collect();
        let capped = find(
            &passages,
            &Options {
                max_df: 3,
                ..Options::default()
            },
        );
        assert!(
            capped.is_empty(),
            "a formula above the cap is not a parallel: {capped:#?}"
        );
        let open = find(
            &passages,
            &Options {
                max_df: 10,
                ..Options::default()
            },
        );
        assert_eq!(
            open.len(),
            10,
            "five identical passages pair once each: {open:#?}"
        );
    }

    #[test]
    fn shared_stock_words_are_not_a_parallel() {
        let a = passage("bavli/a", 1, "אמר רבי אלעזר משום רבי חנינא");
        let b = passage("bavli/b", 1, "אמר רבי אלעזר בשם איש אחר");
        let found = find(&[a, b], &Options::default());
        assert!(
            found.is_empty(),
            "a stock opening is not a parallel: {found:#?}"
        );
    }

    #[test]
    fn a_short_quote_below_the_floor_is_not_found() {
        let a = passage("alpha", 1, "שמע ישראל");
        let b = passage("beta", 1, "שמע ישראל");
        let found = find(&[a, b], &Options::default());
        assert!(found.is_empty(), "two words are not enough: {found:#?}");
    }

    #[test]
    fn two_psalms_in_one_work_can_be_parallel_but_not_their_neighbour() {
        let a = passage("psalms", 1, "אמר נבל בלבו אין אלהים השחיתו התעיבו עלילה");
        let b = passage("psalms", 9, "אמר נבל בלבו אין אלהים השחיתו התעיבו עלילה");
        // The two are identical words; only the reading-order rule should
        // decide whether they are candidates.
        let found = find(&[a.clone(), b.clone()], &Options::default());
        assert!(found.is_empty(), "neighbours are not parallels: {found:#?}");
        let far = find(
            &[
                a,
                passage("psalms", 2, "שיר אחר לגמרי עם מילים אחרות לגמרי"),
                passage("psalms", 3, "ועוד שיר אחר עם מילים שונות"),
                passage("psalms", 4, "ושיר רביעי שאינו קשור לכלום"),
                b,
            ],
            &Options::default(),
        );
        assert_eq!(far.len(), 1, "Psalms 14 and 53 are a parallel: {far:#?}");
    }

    #[test]
    fn the_direction_of_a_finding_does_not_depend_on_load_order() {
        let a = passage(
            "alpha",
            1,
            "ויאמר יהוה סלעי ומצודתי ומפלטי לי אלהי צורי אחסה בו",
        );
        let b = passage(
            "beta",
            1,
            "ויאמר יהוה סלעי ומצודתי ומפלטי לי אלהי צורי אחסה בו",
        );
        let one = find(&[a.clone(), b.clone()], &Options::default());
        let two = find(&[b, a], &Options::default());
        assert_eq!(one.len(), 1);
        assert_eq!(two.len(), 1);
        assert_eq!(one[0].from, two[0].from);
        assert_eq!(one[0].to, two[0].to);
        assert_eq!(one[0].from.work(), "alpha");
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("girsa-link-parallels-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn machine(work_from: &str, n_from: u32, work_to: &str, n_to: u32) -> Edge {
        Edge {
            from: Anchor::point(id(work_from, n_from)),
            to: Anchor::point(id(work_to, n_to)),
            edge_type: EdgeType::ParallelTo,
            method: Method::MachineFound,
            direction: Direction::NotRecorded,
            source_label: String::new(),
        }
    }

    fn write_rows(root: &Path, edges: &[Edge]) {
        let mut writer = crate::store::Writer::default();
        for edge in edges {
            writer.push(edge);
        }
        writer.flush(root).expect("the shard writes");
    }

    #[test]
    fn rewriting_keeps_shipped_rows_and_a_readers_rejection_of_a_machine_row() {
        let root = scratch("keep");
        let personal = scratch("keep-personal");
        std::fs::create_dir_all(&personal).expect("personal");
        let found = machine("alpha", 1, "beta", 1);
        let shipped = Edge {
            from: Anchor::point(id("alpha", 2)),
            to: Anchor::point(id("beta", 2)),
            edge_type: EdgeType::References,
            method: Method::SefariaSeed,
            direction: Direction::NotRecorded,
            source_label: String::new(),
        };
        write_rows(&root, &[found.clone(), shipped]);
        let (mut repairs, trouble) = Repairs::open(&personal);
        assert!(trouble.is_empty());
        repairs
            .judge(&found, Verdict::Rejected, "the test")
            .expect("rejects");

        // Re-run with nothing to propose: the touched machine row stays (so
        // the rejection remains visible and can be taken back), and the
        // shipped row is untouched.
        let report =
            write_findings(&root, Some(&personal), &["alpha".into()], &[]).expect("rewrites");
        assert_eq!(report.kept, 1);
        assert_eq!(report.removed, 0);
        let rows = crate::store::read_back(&root, "alpha").expect("reads");
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().any(|e| e.method == Method::MachineFound));
        assert!(rows.iter().any(|e| e.method == Method::SefariaSeed));
        let over = repairs.apply(rows);
        let judged = over
            .iter()
            .find(|r| r.edge.method == Method::MachineFound)
            .expect("the machine row");
        assert!(
            judged.rejected,
            "the reader's rejection survived the rewrite"
        );

        // Re-run with the same proposal: no duplicate row is added.
        let finding = Finding {
            from: id("alpha", 1),
            to: id("beta", 1),
            matched: 8,
            coverage: 0.8,
            longest_run: 8,
            shared_shingles: 4,
        };
        let report = write_findings(
            &root,
            Some(&personal),
            &["alpha".into()],
            std::slice::from_ref(&finding),
        )
        .expect("rewrites again");
        assert_eq!(report.written, 0);
        assert_eq!(report.kept, 1);
        assert_eq!(
            crate::store::read_back(&root, "alpha")
                .expect("reads")
                .len(),
            2
        );
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&personal);
    }

    #[test]
    fn an_untouched_machine_row_is_replaced_and_a_shipped_pair_is_not_duplicated() {
        let root = scratch("replace");
        let old = machine("alpha", 1, "beta", 1);
        let shipped = Edge {
            from: Anchor::point(id("alpha", 3)),
            to: Anchor::point(id("beta", 3)),
            edge_type: EdgeType::References,
            method: Method::SefariaSeed,
            direction: Direction::NotRecorded,
            source_label: String::new(),
        };
        write_rows(&root, &[old, shipped]);
        let fresh = Finding {
            from: id("alpha", 2),
            to: id("beta", 2),
            matched: 7,
            coverage: 0.7,
            longest_run: 7,
            shared_shingles: 3,
        };
        let duplicate = Finding {
            from: id("alpha", 3),
            to: id("beta", 3),
            matched: 7,
            coverage: 0.7,
            longest_run: 7,
            shared_shingles: 3,
        };
        let report =
            write_findings(&root, None, &["alpha".into()], &[fresh, duplicate]).expect("rewrites");
        assert_eq!(report.removed, 1, "the old untouched machine row went");
        assert_eq!(report.written, 1, "the fresh one landed");
        assert_eq!(
            report.skipped_existing, 1,
            "the shipped pair was not doubled"
        );
        let rows = crate::store::read_back(&root, "alpha").expect("reads");
        assert_eq!(rows.len(), 2);
        assert!(rows
            .iter()
            .any(|e| e.method == Method::MachineFound && e.from.from == id("alpha", 2)));
        assert!(rows
            .iter()
            .any(|e| e.method == Method::SefariaSeed && e.from.from == id("alpha", 3)));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn recall_counts_a_pair_either_way_round_and_names_the_missing_ones() {
        let found = Finding {
            from: id("alpha", 1),
            to: id("beta", 1),
            matched: 8,
            coverage: 0.8,
            longest_run: 8,
            shared_shingles: 4,
        };
        let expected = vec![
            (id("alpha", 1), id("beta", 1)),
            (id("beta", 1), id("alpha", 1)),
            (id("alpha", 2), id("beta", 2)),
        ];
        let scored = recall(std::slice::from_ref(&found), &expected);
        assert_eq!(scored.expected, 3);
        assert_eq!(scored.found, 2, "a pair counts written either way round");
        assert_eq!(scored.missing, vec![(id("alpha", 2), id("beta", 2))]);
        assert!((scored.share() - 2.0 / 3.0).abs() < f32::EPSILON);
        assert!(recall(&[], &[]).share().abs() < f32::EPSILON);
    }

    #[test]
    fn a_machine_found_edge_is_not_curated_until_a_person_confirms_it() {
        let repairs = Repairs::nowhere();
        let finding = Finding {
            from: id("alpha", 1),
            to: id("beta", 1),
            matched: 8,
            coverage: 0.8,
            longest_run: 8,
            shared_shingles: 4,
        };
        let seen = repairs.apply(vec![finding.edge()]);
        assert!(!seen[0].is_curated());
        assert!(!seen[0].mine);
        assert!(seen[0].confidence() < 0.5);

        let mut repairs = Repairs::nowhere();
        repairs
            .judge(&finding.edge(), Verdict::Confirmed, "the test")
            .expect("confirms");
        let seen = repairs.apply(vec![finding.edge()]);
        assert!(seen[0].is_curated(), "a person confirmed it");
    }
}
