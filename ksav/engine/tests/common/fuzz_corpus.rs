//! The deterministic fuzz corpus shared by `tests/fuzz.rs` and `tests/fuzz_budget.rs`.
//!
//! The generator lives in `common` rather than in one test file because the
//! generated-corpus budget test runs in a process of its own (#99) while the
//! generator and the wire tests stay in `main`.
//!
//! Determinism is the point rather than an inconvenience. A fuzz test that
//! cannot be re-run on the input that failed is a test that reports a crash and
//! then loses it, so this one is a seeded LCG with the seed printed in every
//! failure message, and the failing document's own text quoted beside it. Copy
//! the seed, get the document back.

/// The product's own vocabulary, as pairs that open and close.
///
/// Taken from `commands::COMMANDS`' `insert` strings — the same text the editor
/// actually inserts — rather than written out here. A hand-written copy would be
/// a second registry, and this file is about documents, not about being the list
/// that disagrees with the product when a command is renamed.
///
/// `insert` marks the cursor with `|`, so a pair is the text either side of it:
/// `#הדגשה[|]` is `("#הדגשה[", "]")`, and `#כותרת(רמה: 4)[|]` is
/// `("#כותרת(רמה: 4)[", "]")`. Anything with no `|` is skipped rather than
/// guessed at.
pub(crate) fn openers() -> Vec<(String, String)> {
    ksav_engine::commands::COMMANDS
        .iter()
        .filter_map(|c| {
            let (open, close) = c.insert.split_once('|')?;
            // A command whose insert is a whole document is not a fragment to
            // nest inside another one.
            if open.is_empty() || close.is_empty() {
                return None;
            }
            Some((open.to_string(), close.to_string()))
        })
        .collect()
}

/// Fragments that open a structure, closed by an arbitrary later fragment.
///
/// The hand-written ones are deliberate: they are the characters a writer types
/// that are *not* commands, which the registry cannot enumerate, and the
/// mismatched closers (a `]` for a `(`) that are the whole point of
/// `Family::Fragment`.
const RAW_OPENERS: &[&str] = &[
    "[", "{", "(", "\"", "`", "#[", "//", "/*", "$", "@", "<", "`",
];

/// Fragments that close one, or close the wrong one.
const CLOSERS: &[&str] = &["]", "}", ")", "\"", "`", "]", "*", "/", "$", "]", " #", ">"];

/// Text a real document is made of, in both scripts, none of which is malformed
/// on its own — so a document built only from these has no excuse to fail.
const WORDS: &[&str] = &[
    "שלום",
    "עולם",
    "word",
    "words",
    "א",
    "a",
    "  ",
    "\n",
    "\n\n",
    "  - ",
    "1. ",
    "ב\"ה",
    "מהרש\"א",
    "(ע\"א)",
    "\\",
    "\u{200e}",
    "\t",
    "טקסט עם רווח",
];

/// The same, plus the fragments that *should* fail: a stray control character, a
/// command with no name, a table with no columns, a number too large to be one.
const HOSTILE_WORDS: &[&str] = &[
    "\u{202e}",
    "\u{fffd}",
    "\u{0}",
    "#",
    "/",
    "1e999",
    "0x",
    "999999999999999999999999",
    "#כותרת_1\n",
    "#עבור i = 0; i < 3; i += 1 []",
    "#עבור x in () []",
    "#טבלה(עמודות: 0)",
    "#ספירה(\"א\")",
    "#הערה[",
    "@key",
    "<label>",
];

/// Which kind of document to generate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Family {
    /// Structures that close, and text a writer would type. Most of these must
    /// compile — that is what the anti-vacuity assertion checks.
    Document,
    /// Unbalanced and malformed. None of these has to compile; all of them must
    /// be a verdict.
    Fragment,
}

/// A tiny LCG: three lines, reproducible, and good enough to shuffle fragments.
pub(crate) struct Rng(pub(crate) u64);

impl Rng {
    pub(crate) fn next(&mut self) -> u64 {
        // Numerical Recipes' constants. Wrapping, because that is the point.
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        self.0 >> 33
    }

    /// One of `from`, by index.
    ///
    /// `?Sized`, because every caller passes a slice of `&str`: the element it
    /// hands back is a string, and a `Sized` bound would force the compiler to
    /// infer `T = str` and refuse. It was written `T` and the whole test target
    /// stopped compiling (#215's corpus landed with it) — which nothing noticed,
    /// because only the file was ever run by name.
    pub(crate) fn pick<'a, T: ?Sized>(&mut self, from: &'a [&'a T]) -> &'a T {
        from[(self.next() as usize) % from.len()]
    }

    pub(crate) fn upto(&mut self, n: usize) -> usize {
        (self.next() as usize) % n.max(1)
    }
}

/// One generated document, and the seed that produced it.
pub(crate) fn document(seed: u64, family: Family) -> String {
    let mut rng = Rng(seed);
    let pairs = openers();
    let pieces = 1 + rng.upto(40);
    let mut out = String::new();
    for _ in 0..pieces {
        match (family, rng.upto(10)) {
            (Family::Document, 0..=4) => out.push_str(rng.pick(WORDS)),
            (Family::Document, 5..=6) => {
                // A structure that closes the one it opened, with text inside —
                // and sometimes nested, which is what a real document does.
                let (open, close) = &pairs[rng.upto(pairs.len())];
                out.push_str(open);
                for _ in 0..rng.upto(3) {
                    out.push_str(rng.pick(WORDS));
                    if rng.upto(2) == 0 {
                        let (o, c) = &pairs[rng.upto(pairs.len())];
                        out.push_str(o);
                        out.push_str(rng.pick(WORDS));
                        out.push_str(c);
                    }
                }
                out.push_str(close);
            }
            (Family::Document, _) => {
                // A paragraph, which is what a real document is mostly made of.
                //
                // This branch emitted a heading line until it was measured:
                // `#כותרת_1` is not a command — `#כותרת1` is — so the corpus came
                // out 95% documents that died in the parser, and the
                // anti-vacuity assertion below is what said so.
                out.push_str(rng.pick(WORDS));
                out.push_str("\n\n");
                out.push_str(rng.pick(WORDS));
            }
            (Family::Fragment, 0..=2) => out.push_str(rng.pick(HOSTILE_WORDS)),
            (Family::Fragment, 3..=5) => {
                out.push_str(&random_opener(&mut rng, &pairs));
                out.push_str(rng.pick(HOSTILE_WORDS));
                out.push_str(rng.pick(CLOSERS));
            }
            (Family::Fragment, 6..=7) => {
                // A structure opened and never closed, which is the shape a
                // half-typed document is in on every keystroke.
                out.push_str(&random_opener(&mut rng, &pairs));
                out.push_str(rng.pick(HOSTILE_WORDS));
            }
            (Family::Fragment, 8) => {
                // A closer with nothing to close.
                out.push_str(rng.pick(CLOSERS));
            }
            (Family::Fragment, _) => {
                // A name, as a writer would type it mid-word, and a runaway
                // paste of one fragment.
                out.push('#');
                out.push_str(rng.pick(HOSTILE_WORDS));
                out.push('(');
                let f = rng.pick(HOSTILE_WORDS);
                for _ in 0..rng.upto(200) {
                    out.push_str(f);
                }
            }
        }
    }
    out
}

/// An opener from either source: the product's own, or a bare character.
pub(crate) fn random_opener(rng: &mut Rng, pairs: &[(String, String)]) -> String {
    if rng.upto(3) == 0 {
        rng.pick(RAW_OPENERS).to_string()
    } else if pairs.is_empty() {
        "(".to_string()
    } else {
        pairs[rng.upto(pairs.len())].0.clone()
    }
}
