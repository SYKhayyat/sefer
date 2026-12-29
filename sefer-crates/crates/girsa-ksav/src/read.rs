//! Reading a Ksav document back — its structure, not only its words.
//!
//! [`to_text`](crate::to_text) took the commands off and kept what was between
//! the brackets, which was enough to put a paragraph on a shelf and no more.
//! Measured against a real document it loses three things, and two of them
//! silently:
//!
//! ```text
//! #כותרת1[מבוא]                        → "מבוא", as body text. Not a heading,
//!                                          and so not a level of the address.
//! #רשימה(פריט[א], פריט[ב])              → nothing at all. The items live in the
//! #טבלה(עמודות: 2, תא[א], תא[ב])         arguments, and the arguments were skipped.
//! סוף#הערה[הערת שוליים].                 → "סוף הערת שוליים ." — the note spliced
//!                                          into the middle of the sentence.
//! ```
//!
//! A sefer of yours whose lists and tables are **absent from the shelf and from
//! the search** is the silent-gap defect this project refuses everywhere else
//! (spec.md §9.7's rule, one file over): it does not look like a loss, it looks
//! like a document that did not have a table in it.
//!
//! So this reads the markup into [`Block`]s. It is still a **reading and not an
//! evaluation** — Typst is the only thing that can say what a document
//! *renders* as, and putting the compiler inside the library to shelve a
//! paragraph is not a trade this makes. What it does is know which commands
//! are structure.
//!
//! # Flattened in reading order, and nothing dropped
//!
//! Ksav nests without limit — the engine ships an example 25 lists deep, and a
//! table inside a footnote inside a table cell. A tree faithful to that would
//! be a tree nothing here can address, since a segment id is a path of levels
//! and a citation is a range over them.
//!
//! So the blocks come out **flat, in reading order**, with the nesting recorded
//! where it can be read: an [`Block::Item`] carries its depth, a note carries
//! the number that was left in the text. A table inside a footnote emits its
//! rows after that footnote. Everything that was written is there and is
//! addressable; what is lost is only the shape of the containment, and it is
//! lost loudly rather than by omission.
//!
//! # The command table, and where it really lives
//!
//! Ksav's `engine/src/commands.rs` is the registry — 115 commands, each with a
//! category. This file knows only the ones that are **structure**: headings,
//! lists, tables, footnotes and block quotes, about forty names. Everything
//! else is inline by default and its content is kept, so a new style command in
//! Ksav needs no change here and cannot lose a word by being unknown.
//!
//! # Both spellings, because a Ksav document has two
//!
//! Every command in Ksav is bound twice — `#כותרת1` and `#h1`, `#רשימה` and
//! `#bullets` — and an English document uses the second throughout. This file
//! matched the Hebrew names only, so a shelved English sefer came back as a
//! flat run of paragraphs: no headings, therefore no levels in the address; no
//! items, no rows, and every footnote spliced into the middle of its sentence.
//! Not an error anywhere — [`Role::Inline`] is the *correct* answer for a name
//! nobody knows, and that is exactly what made it silent.
//!
//! So the names are normalised through [`ALIASES`] before anything is decided.
//! The pairs are Ksav's own, and Ksav's `engine/tests/from_girsa.rs` holds them
//! against `typst/ksav.typ` — the direction that can be checked, since Ksav
//! compiles this crate and the prelude is the thing that actually binds both
//! spellings. A pair that goes stale there is a build failure, not a sefer that
//! quietly lost its shape.

/// One thing in a document, in the order it was written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    /// `#כותרת1[…]`, `#כותרת(רמה: 4)[…]`, `#שער[…]`.
    Heading { level: u8, text: String },
    /// A run of body text. Notes that were in it have been taken out and left
    /// their marker behind.
    Paragraph(String),
    /// `#ציטוט[…]` — set apart from the text that quotes it.
    Quote(String),
    /// One `פריט[…]` of a list. `depth` is 0 for the outermost.
    Item {
        depth: u8,
        /// How the list numbers itself, where it does: `1`, `א`, or `None` for
        /// a bulleted list.
        ordinal: Option<String>,
        text: String,
    },
    /// One row of a `#טבלה`. A header row is the one built from `כותרת_תא`.
    Row { cells: Vec<String>, header: bool },
    /// A footnote of any of Ksav's kinds, lifted out of the sentence that
    /// carried it.
    Note {
        kind: NoteKind,
        /// The number left in the text, counting from 1 through the document.
        marker: usize,
        text: String,
    },
}

/// Which of Ksav's many footnotes this is.
///
/// They are different things on the page — a side note is beside the text and
/// an endnote is at the back — and they are different claims about the text: a
/// `#הערת_עורך` is a note **about** the words and never part of them, which is
/// exactly the distinction W20 draws between a correction and a girsa variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteKind {
    /// `#הערה`, `#הערה_א/ב/ג`, `#הערה_בדרגה(n)`, `#הערה_זרם` — the ordinary
    /// footnote at the foot of the page, in whichever band.
    Foot,
    /// `#הערת_צד`, `#הערת_ימין`, `#הערת_שמאל`, `#הערת_גיליון`.
    Side,
    /// `#הערתסיום` — at the back.
    End,
    /// `#מראה_מקום`, `#הערת_מקור` — a citation, which is what a sefer does.
    Mekor,
    /// `#הערת_עורך` — about the text, and never part of it.
    Editor,
    /// `#הערה_על_הערה` — a note on a note.
    OnNote,
}

impl NoteKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Foot => "foot",
            Self::Side => "side",
            Self::End => "end",
            Self::Mekor => "mekor",
            Self::Editor => "editor",
            Self::OnNote => "on-note",
        }
    }

    /// Whether this note is part of the text or a remark about it.
    ///
    /// An editor's note is the one that is not, and a sefer built from a
    /// document must not read one as though the author had written it into the
    /// sentence.
    #[must_use]
    pub const fn is_the_text(self) -> bool {
        !matches!(self, Self::Editor)
    }
}

/// What a command does to the shape of the document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    Heading(u8),
    /// A list. The `char` is how it numbers, where it does.
    List(Option<char>),
    Table,
    Note(NoteKind),
    Quote,
    /// A page or column break, a rule — a paragraph boundary with no words.
    Break,
    /// `#הגדרות_*` and friends: settings, no content, nothing to read.
    Setting,
    /// Anything else. Its content is words in the paragraph it sits in, which
    /// is what an unknown command gets too.
    Inline,
}

/// Every structural command this file keys on, in both of Ksav's spellings.
///
/// Not the whole registry, and deliberately: an unknown command is
/// [`Role::Inline`] and keeps its words, so the only names that have to be here
/// are the ones whose *shape* would otherwise be lost. Adding a style command
/// to Ksav still needs no change here.
///
/// `כותרת4`/`5`/`6` have no registry entry — the toolbar stops advertising at
/// three — but the prelude binds `h4`, `h5` and `h6` all the same, and a
/// document written by hand or by an older template contains them. A table
/// built by reading the toolbar is the mistake one repository over
/// (`mode.ts`'s old heading list); this one is built by reading the prelude.
pub const ALIASES: &[(&str, &str)] = &[
    ("שער", "title"),
    ("תת_שער", "subtitle"),
    ("כותרת1", "h1"),
    ("כותרת2", "h2"),
    ("כותרת3", "h3"),
    ("כותרת4", "h4"),
    ("כותרת5", "h5"),
    ("כותרת6", "h6"),
    ("כותרת", "hlevel"),
    ("רשימה", "bullets"),
    ("ממוספרת", "numbered"),
    ("ממוספרת_עברית", "henum"),
    ("רשימת_הגדרות", "deflist"),
    ("טבלה", "mktable"),
    ("הערה", "fnote"),
    ("הערה_א", "tier1"),
    ("הערה_ב", "tier2"),
    ("הערה_ג", "tier3"),
    ("הערה_בדרגה", "tier"),
    ("הערה_זרם", "stream_note"),
    ("הערת_צד", "callout"),
    ("הערת_ימין", "noteright"),
    ("הערת_שמאל", "noteleft"),
    ("הערת_גיליון", "sidenote"),
    ("הערת_תוכן", "contentnote"),
    ("הערתסיום", "endnote"),
    ("מראה_מקום", "sourcenote"),
    ("הערת_מקור", "sourcenote_stream"),
    ("הערת_עורך", "comment_"),
    ("הערה_על_הערה", "subnote"),
    ("ציטוט", "blockquote"),
    ("מעבר_עמוד", "pbreak"),
    ("מעבר_טור", "cbreak"),
    ("מעבר_שורה", "lbreak"),
    ("קו_מפריד", "hrule"),
    ("מקטע_עמוד", "page_section"),
    ("חסר", "blank"),
    ("כותרת_תא", "headcell"),
];

/// The two argument names this file reads, in both spellings.
///
/// Kept apart from [`ALIASES`] rather than merged into it, because `ממוספרת` is
/// a command (`numbered`) *and* a parameter (`numbered: …`), and one flat table
/// over both would answer whichever it met first. That is the same mistake the
/// prelude's own `_en_params` records at `justify`/`align`, one word with two
/// readings, and it is worth not making twice.
pub const PARAM_ALIASES: &[(&str, &str)] = &[("עמודות", "columns"), ("רמה", "level")];

/// The Hebrew spelling of `name`, or `name` itself if it is already Hebrew — or
/// is a command nobody here has heard of, which is most of them.
fn hebrew<'a>(table: &[(&'static str, &'static str)], name: &'a str) -> &'a str {
    table
        .iter()
        .find(|(_, en)| *en == name)
        .map_or(name, |(he, _)| *he)
}

/// What a command name does.
///
/// Unknown is [`Role::Inline`] on purpose: Ksav gains style commands, and a
/// reader that dropped what it did not recognise would lose a sentence for a
/// font change.
fn role(name: &str) -> Role {
    match hebrew(ALIASES, name) {
        "שער" => Role::Heading(1),
        "תת_שער" => Role::Heading(2),
        "כותרת1" => Role::Heading(1),
        "כותרת2" => Role::Heading(2),
        "כותרת3" => Role::Heading(3),
        "כותרת4" => Role::Heading(4),
        "כותרת5" => Role::Heading(5),
        "כותרת6" => Role::Heading(6),
        // `#כותרת(רמה: n)[…]`. The level is in the arguments and is read there;
        // 4 is what Ksav's own snippet inserts, and is the floor if it is
        // missing rather than a guess at what was meant.
        "כותרת" => Role::Heading(4),

        "רשימה" => Role::List(None),
        "ממוספרת" => Role::List(Some('1')),
        "ממוספרת_עברית" => Role::List(Some('א')),
        "רשימת_הגדרות" => Role::List(None),

        "טבלה" => Role::Table,

        "הערה" | "הערה_א" | "הערה_ב" | "הערה_ג" | "הערה_בדרגה" | "הערה_זרם" => {
            Role::Note(NoteKind::Foot)
        }
        "הערת_צד" | "הערת_ימין" | "הערת_שמאל" | "הערת_גיליון" | "הערת_תוכן" => {
            Role::Note(NoteKind::Side)
        }
        "הערתסיום" => Role::Note(NoteKind::End),
        "מראה_מקום" | "הערת_מקור" => Role::Note(NoteKind::Mekor),
        "הערת_עורך" => Role::Note(NoteKind::Editor),
        "הערה_על_הערה" => Role::Note(NoteKind::OnNote),

        "ציטוט" => Role::Quote,

        "מעבר_עמוד" | "מעבר_טור" | "מעבר_שורה" | "קו_מפריד" | "מקטע_עמוד" | "חסר" => {
            Role::Break
        }

        // The settings family is a prefix in Hebrew and a *suffix* in English —
        // `#הגדרות_כותרות` is `#headings_config` — so the English half is not a
        // name in the table above and could not be. Ten of them, all `_en`
        // wrappers over a `#let הגדרות_*`, and every one of them holds
        // configuration rather than words.
        n if n.starts_with("הגדרות_") || n.ends_with("_config") => Role::Setting,

        _ => Role::Inline,
    }
}

/// Read a Ksav document into its blocks, in reading order.
///
/// Never fails: a document that is half-written, or that ends inside a bracket,
/// yields the blocks it got to. This runs over files a person is in the middle
/// of typing. Past [`NESTING_LIMIT`] levels of content commands it stops
/// descending and reads what is left as words; see that constant for why.
#[must_use]
pub fn read(markup: &str) -> Vec<Block> {
    let mut reader = Reader {
        src: markup.as_bytes(),
        chars: markup.char_indices().collect(),
        at: 0,
        out: Vec::new(),
        pending: Vec::new(),
        notes: 0,
        nesting: 0,
        splits: true,
    };
    let text = reader.run(None, 0);
    reader.flush(text);
    reader.out
}

/// How many content commands deep the reader will follow before it stops
/// descending and reads the rest as words.
///
/// The reading is mutually recursive — `run` → `command` → `content` → `sub` →
/// `run` — and one stack frame per level is a cost the *writer* of the document
/// chooses. `#ציטוט[` repeated two thousand times is 26 KB of input and a stack
/// overflow, which in Rust is an immediate abort: no unwinding, no `Result`,
/// nothing to catch. Both applications read documents somebody else wrote —
/// Girsa reads one when a file is dropped on the window — so the input is not
/// trusted and the depth has to be bounded here rather than by good manners.
///
/// Sixty-four is generous for a document written by a person and nowhere near
/// the ceiling of the smallest thread that runs this: every Tauri command is
/// `async`, so the reading happens on the runtime's blocking pool rather than
/// on the main thread's 8 MB.
///
/// It also bounds the copying. `content` slices the bracketed body out with
/// `raw`, which for a document nested straight down is the whole remaining
/// tail, and `sub` re-collects `char_indices` over it. That is quadratic in the
/// nesting; capping the nesting caps the quadratic at sixty-four passes.
pub const NESTING_LIMIT: u8 = 64;

struct Reader<'a> {
    src: &'a [u8],
    /// The document by character, so a Hebrew name is read a letter at a time
    /// and never split down the middle of one.
    chars: Vec<(usize, char)>,
    at: usize,
    out: Vec<Block>,
    /// Notes found inside the paragraph being read, emitted after it — a
    /// footnote belongs *after* the sentence that carried it and not inside it.
    pending: Vec<Block>,
    notes: usize,
    /// How many content commands deep this reading is, which is the recursion
    /// and not the list nesting. The `depth` threaded through `run`, `command`
    /// and `sub` is a label that ends up on `Block::Item`; it is never compared
    /// against anything, and a document can nest content without nesting a
    /// single list. This is the one that bounds the stack. See
    /// [`NESTING_LIMIT`].
    nesting: u8,
    /// Whether a blank line ends a paragraph here. True at the top of a
    /// document and false inside a content body: a blank line within a quote,
    /// a list item or a cell is layout inside that block, not a boundary that
    /// cuts its words into a separate paragraph emitted after it.
    splits: bool,
}

impl Reader<'_> {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).map(|(_, c)| *c)
    }

    fn next(&mut self) -> Option<char> {
        let c = self.peek();
        if c.is_some() {
            self.at += 1;
        }
        c
    }

    /// The byte offset of the character at char index `at`.
    fn byte_at(&self, at: usize) -> usize {
        self.chars.get(at).map_or(self.src.len(), |(i, _)| *i)
    }

    /// If a Typst comment opens at the current character, consume it and say
    /// so. `//` runs to the end of its line and leaves the newline for the
    /// caller; `/* … */` runs to its matching ``*/`` and nests as Typst nests
    /// them. A comment left in the text was read as words, and a command
    /// inside one was turned into a block.
    ///
    /// `markup` is false inside code (arguments, settings), where `//` is
    /// always a comment. In markup an `http://` or `https://` link is not a
    /// comment, but a URL that starts an actual comment still hides its line.
    fn skip_comment(&mut self, markup: bool) -> bool {
        if self.peek() != Some('/') {
            return false;
        }
        match self.chars.get(self.at + 1).map(|(_, c)| *c) {
            Some('/') => {
                if markup {
                    let before = &self.src[..self.byte_at(self.at)];
                    if before.ends_with(b"http:") || before.ends_with(b"https:") {
                        return false;
                    }
                }
                self.at += 2;
                while let Some(c) = self.peek() {
                    if c == '\n' {
                        break;
                    }
                    self.at += 1;
                }
                true
            }
            Some('*') => {
                self.at += 2;
                let mut depth = 1usize;
                while let Some(c) = self.peek() {
                    let next = self.chars.get(self.at + 1).map(|(_, c)| *c);
                    if c == '/' && next == Some('*') {
                        depth += 1;
                        self.at += 2;
                    } else if c == '*' && next == Some('/') {
                        depth -= 1;
                        self.at += 2;
                        if depth == 0 {
                            break;
                        }
                    } else {
                        self.at += 1;
                    }
                }
                true
            }
            _ => false,
        }
    }

    /// Skip a raw block starting at the current character. Backticks open and
    /// close it; nothing inside is markup, so a `//` or a bracket there is
    /// text. A run of exactly two backticks is the empty raw block.
    fn skip_raw(&mut self) -> bool {
        if self.peek() != Some('`') {
            return false;
        }
        let mut run = 0usize;
        while self.peek() == Some('`') {
            run += 1;
            self.at += 1;
        }
        if run == 2 {
            return true;
        }
        let mut found = 0usize;
        while let Some(c) = self.peek() {
            self.at += 1;
            if c == '`' {
                found += 1;
                if found == run {
                    break;
                }
            } else {
                found = 0;
            }
        }
        true
    }

    /// Skip a Typst string literal in code at the current `"`. A backslash
    /// escapes the character after it; an unterminated string runs to the end.
    fn skip_string(&mut self) -> bool {
        if self.peek() != Some('"') {
            return false;
        }
        self.at += 1;
        while let Some(c) = self.peek() {
            self.at += 1;
            if c == '\\' {
                if self.peek().is_some() {
                    self.at += 1;
                }
            } else if c == '"' {
                break;
            }
        }
        true
    }

    /// Finish a paragraph, and let its notes out behind it.
    fn flush(&mut self, text: String) {
        let text = tidy(&text);
        if !text.is_empty() {
            self.out.push(Block::Paragraph(text));
        }
        self.out.append(&mut self.pending);
    }

    /// Read markup until `close`, returning the words in it and emitting every
    /// block it meets.
    ///
    /// `depth` is how deep in lists we are, which is the one piece of nesting
    /// that survives into the blocks.
    fn run(&mut self, close: Option<char>, depth: u8) -> String {
        let mut text = String::new();
        while let Some(c) = self.peek() {
            if Some(c) == close {
                self.at += 1;
                return text;
            }
            // A raw block is inert: `//` and brackets inside it are text.
            if c == '`' {
                let from = self.byte_at(self.at);
                self.skip_raw();
                let to = self.byte_at(self.at);
                if let Ok(raw) = std::str::from_utf8(&self.src[from..to]) {
                    text.push_str(raw);
                }
                continue;
            }
            // A Typst comment is layout, not words. Left in the text it came
            // out as prose and a command written inside one made a block.
            if self.skip_comment(true) {
                continue;
            }
            match c {
                // An escape: the character after it is one somebody wrote.
                '\\' => {
                    self.at += 1;
                    if let Some(next) = self.next() {
                        text.push(next);
                    }
                }
                '#' => {
                    self.at += 1;
                    let taken = std::mem::take(&mut text);
                    text = self.command(taken, depth);
                }
                '\n' => {
                    self.at += 1;
                    // A blank line ends a paragraph. One newline is a line
                    // break inside one.
                    if self.peek() == Some('\n') && close.is_none() && self.splits {
                        let taken = std::mem::take(&mut text);
                        self.flush(taken);
                    } else {
                        text.push('\n');
                    }
                }
                '[' | ']' => {
                    self.at += 1;
                    if !text.ends_with(char::is_whitespace) && !text.is_empty() {
                        text.push(' ');
                    }
                }
                _ => {
                    self.at += 1;
                    text.push(c);
                }
            }
        }
        text
    }

    /// A `#command`, with the paragraph so far handed in and handed back.
    fn command(&mut self, mut text: String, depth: u8) -> String {
        let name = self.name();
        let role = role(&name);

        // `(arguments)`, if there are any. Read for the ones that carry
        // content; skipped for everything else, because they are settings.
        let args = if self.peek() == Some('(') {
            self.at += 1;
            Some(self.args())
        } else {
            None
        };

        match role {
            Role::Setting | Role::Break => {
                if self.peek() == Some('[') {
                    self.at += 1;
                    // The other descent, and the only one that recurses on this
                    // reader rather than through `sub`. Counted the same way;
                    // past the limit the body is skipped whole, which costs
                    // nothing here because its words are thrown away anyway.
                    if self.nesting >= NESTING_LIMIT {
                        let _ = self.raw(']');
                    } else {
                        self.nesting += 1;
                        let _ = self.run(Some(']'), depth);
                        self.nesting -= 1;
                    }
                }
                self.flush(text);
                String::new()
            }
            Role::Heading(default_level) => {
                let level = args
                    .as_ref()
                    .and_then(|a| a.level)
                    .unwrap_or(default_level)
                    .clamp(1, 6);
                let (heading, mut inside) = self.content(depth);
                self.flush(text);
                if !heading.is_empty() {
                    self.out.push(Block::Heading {
                        level,
                        text: heading,
                    });
                }
                self.out.append(&mut inside);
                String::new()
            }
            Role::Quote => {
                let (quoted, mut inside) = self.content(depth);
                self.flush(text);
                if !quoted.is_empty() {
                    self.out.push(Block::Quote(quoted));
                }
                self.out.append(&mut inside);
                String::new()
            }
            Role::List(numbering) => {
                self.flush(text);
                if let Some(args) = args {
                    for (n, item) in args.parts.iter().enumerate() {
                        let ordinal = numbering.map(|kind| ordinal_at(kind, n));
                        let (text, mut inside) = self.sub(&item.body, depth.saturating_add(1));
                        if !text.is_empty() {
                            self.out.push(Block::Item {
                                depth,
                                ordinal,
                                text,
                            });
                        }
                        // Whatever the item held — a nested list, a heading, a
                        // table — comes out after it, where it was written,
                        // rather than being thrown away for being in an
                        // awkward place.
                        self.out.append(&mut inside);
                    }
                }
                String::new()
            }
            Role::Table => {
                self.flush(text);
                if let Some(args) = args {
                    self.table(&args, depth);
                }
                String::new()
            }
            Role::Note(kind) => {
                let (body, mut inside) = self.content(depth);
                // A note is a note whether or not any of its words are its own.
                // One whose body is only a block — a footnote that opens with a
                // quotation, a table, a list — has no words to hand back by the
                // time the body has been read apart, and the note was dropped
                // whole with it: no marker left in the sentence that carried it
                // and no note anywhere, only the block standing where the
                // footnote had been. `inside` is non-empty in exactly those
                // cases, and it is the note's content, so the note stands.
                if !body.is_empty() || !inside.is_empty() {
                    self.notes += 1;
                    // The marker goes where the note was, so the sentence still
                    // says that something hangs here — which is the whole
                    // difference between a footnote and an interruption.
                    text.push_str(&self.notes.to_string());
                    self.pending.push(Block::Note {
                        kind,
                        marker: self.notes,
                        text: body,
                    });
                }
                // Whatever the note held follows it, not the sentence above it.
                self.pending.append(&mut inside);
                text
            }
            Role::Inline => {
                let (inner, mut inside) = self.content(depth);
                // The command's words go in where the command stands, with no
                // space put in for them. Typst leaves no gap either side of a
                // content block that was written without one, so a word with a
                // letter of it made bold — `א#הדגשה[ב]ג` — is one word on the
                // page, and reading it as `א בג` invented two.
                text.push_str(&inner);
                self.pending.append(&mut inside);
                text
            }
        }
    }

    /// `[…]` if it is there, read as its own piece of markup.
    ///
    /// Read apart rather than in place, and this is not a detail: a block
    /// inside a content block — a table inside a footnote, a list inside a
    /// heading — ends the paragraph it is in, and in place that paragraph is
    /// *this* command's own words. They would leave as a stray paragraph and
    /// the command would come out empty, which is how a footnote with a table
    /// in it stopped being a footnote at all.
    fn content(&mut self, depth: u8) -> (String, Vec<Block>) {
        if self.peek() != Some('[') {
            return (String::new(), Vec::new());
        }
        self.at += 1;
        let markup = self.raw(']');
        self.sub(&markup, depth)
    }

    /// A command name — the letters after `#`.
    fn name(&mut self) -> String {
        let mut out = String::new();
        while let Some(c) = self.peek() {
            if c == '_' || c.is_alphanumeric() {
                out.push(c);
                self.at += 1;
            } else {
                break;
            }
        }
        out
    }

    /// Run a slice of markup as its own document, keeping this reader's notes
    /// and output.
    ///
    /// Used for the bodies inside `(arguments)`, which were sliced out before
    /// they could be walked — a list's items and a table's cells live there.
    fn sub(&mut self, markup: &str, depth: u8) -> (String, Vec<Block>) {
        // The floor of the recursion. Every descent in this reader goes through
        // here or through the one `run(Some(']'))` in `command`, so the two of
        // them together are the whole bound. Past the limit the body is read as
        // the words it is made of: a truncated reading of a pathological
        // document is the right answer, and an aborted process never is.
        if self.nesting >= NESTING_LIMIT {
            return (tidy(markup), Vec::new());
        }
        let mut inner = Reader {
            src: markup.as_bytes(),
            chars: markup.char_indices().collect(),
            at: 0,
            out: Vec::new(),
            pending: Vec::new(),
            notes: self.notes,
            nesting: self.nesting + 1,
            splits: false,
        };
        let trailing = inner.run(None, depth);
        inner.notes_out();
        self.notes = inner.notes;
        let mut blocks = inner.out;

        // The body's own words, and there are three places they can be.
        //
        // A block inside a list item — a nested list, a quote, a heading — ends
        // the item's paragraph before the item is finished, so the words
        // written before it are already a block by the time the body is read
        // out. Taking them back is the difference between an item that says
        // `חיצוני` and one that says nothing while a stray paragraph floats
        // beside it.
        //
        // And taking them back from the *front*, not from the end: this used
        // to reach for the trailing words whenever there were any, so
        // `פריט[אחד #ציטוט[מובאה] שניים]` came out as an item reading `שניים`
        // with `אחד` as a paragraph after it — the item's first word detached
        // and read one block too late, which is words out of the order
        // somebody wrote them in. The leading paragraph is the body's own
        // words; the words after a block go back to where they were written,
        // behind that block.
        let mut text = tidy(&trailing);
        if let Some(Block::Paragraph(leading)) = blocks.first().cloned() {
            blocks.remove(0);
            if !text.is_empty() {
                blocks.push(Block::Paragraph(text));
            }
            text = leading;
        }
        (text, blocks)
    }

    /// Let any notes still held out, at the end of a sub-reading.
    fn notes_out(&mut self) {
        let mut pending = std::mem::take(&mut self.pending);
        self.out.append(&mut pending);
    }

    /// The rows of a `#טבלה`.
    fn table(&mut self, args: &Args, depth: u8) {
        let columns = args.columns.unwrap_or(0);
        let mut row: Vec<String> = Vec::new();
        let mut header = false;
        // Blocks found inside cells — a table inside a footnote inside a cell
        // is in Ksav's own sample document. They follow the whole table rather
        // than interrupting its rows.
        let mut held: Vec<Block> = Vec::new();
        for cell in &args.parts {
            // A row ends when the column count says so, or when the kind of
            // cell changes — which is what separates a header row from the
            // first row of the body in a table that never said how wide it is.
            //
            // The second half of that rule was only in the comment: with no
            // `עמודות:` every cell in the table landed in one row, and a
            // header row and its body came out as a single row of heading
            // cells.
            if !row.is_empty() && cell.header != header {
                self.out.push(Block::Row {
                    cells: std::mem::take(&mut row),
                    header,
                });
            }
            if row.is_empty() {
                header = cell.header;
            }
            let (text, inside) = self.sub(&cell.body, depth);
            row.push(text);
            held.extend(inside);
            let full = columns > 0 && row.len() >= columns;
            if full {
                self.out.push(Block::Row {
                    cells: std::mem::take(&mut row),
                    header,
                });
            }
        }
        if !row.is_empty() {
            self.out.push(Block::Row { cells: row, header });
        }
        self.out.append(&mut held);
    }

    /// Everything between `(` and its `)`.
    ///
    /// Two kinds of thing live in there and they have to be told apart: named
    /// settings — `עמודות: 2`, `רמה: 4` — and the bodies of a container, which
    /// are written `פריט[…]`, `תא[…]`, `כותרת_תא[…]` with no `#` in front of
    /// them, or as `#מיזוג(2)[…]` with one.
    fn args(&mut self) -> Args {
        let mut out = Args::default();
        let mut word = String::new();
        while let Some(c) = self.peek() {
            if self.skip_comment(false) {
                continue;
            }
            match c {
                ')' => {
                    self.at += 1;
                    break;
                }
                '"' => {
                    self.at += 1;
                    while let Some(c) = self.next() {
                        if c == '\\' {
                            self.at += 1;
                        } else if c == '"' {
                            break;
                        }
                    }
                    word.clear();
                }
                ':' => {
                    self.at += 1;
                    let value = self.setting();
                    match hebrew(PARAM_ALIASES, word.trim()) {
                        "עמודות" => out.columns = value.trim().parse().ok(),
                        "רמה" => out.level = value.trim().parse().ok(),
                        _ => {}
                    }
                    word.clear();
                }
                '[' => {
                    self.at += 1;
                    let body = self.raw(']');
                    let name = word.trim().trim_start_matches('#');
                    out.parts.push(Part {
                        header: hebrew(ALIASES, name) == "כותרת_תא",
                        body,
                    });
                    word.clear();
                }
                '(' => {
                    // A nested call inside the arguments — `#מיזוג(2)[…]`, or a
                    // colour. Its own arguments are not this level's business.
                    self.at += 1;
                    let _ = self.raw(')');
                }
                ',' => {
                    self.at += 1;
                    word.clear();
                }
                _ => {
                    self.at += 1;
                    word.push(c);
                }
            }
        }
        out
    }

    /// The value of a `key: value` setting — up to the comma that ends it.
    ///
    /// # A string is one value, and its characters are not the call's
    ///
    /// `מילים:` is the words the range named, and a sefer's words have brackets
    /// and parentheses in them constantly — `(הגה)`, `[הרמ"א]`. Read as
    /// ordinary characters, the `]` in those words was the end of the call's
    /// argument list: the citation came out with no printed form, the `)` that
    /// followed was taken for the opening of an unterminated string, and every
    /// block after that citation in the document vanished with it. That is a
    /// document that looks like it simply ended.
    ///
    /// A Typst string is opened and closed by `"`, so nothing inside one is a
    /// bracket, a separator or an end of anything — a backslash escapes the
    /// character after it, and the scan says so here exactly as [`Self::args`]
    /// already did outside a value.
    fn setting(&mut self) -> String {
        let mut out = String::new();
        let mut depth = 0usize;
        while let Some(c) = self.peek() {
            if self.skip_comment(false) {
                continue;
            }
            match c {
                '"' => {
                    out.push(c);
                    self.at += 1;
                    while let Some(c) = self.next() {
                        out.push(c);
                        if c == '\\' {
                            if let Some(escaped) = self.next() {
                                out.push(escaped);
                            }
                        } else if c == '"' {
                            break;
                        }
                    }
                }
                ',' | ')' if depth == 0 => break,
                '(' | '[' => {
                    depth += 1;
                    out.push(c);
                    self.at += 1;
                }
                ')' | ']' => {
                    // A stray closing bracket in a value that was never opened
                    // used to underflow `depth` and abort the process while
                    // reading a document somebody was still typing. End the
                    // setting and let the caller see the character.
                    if depth == 0 {
                        break;
                    }
                    depth -= 1;
                    out.push(c);
                    self.at += 1;
                }
                _ => {
                    out.push(c);
                    self.at += 1;
                }
            }
        }
        out
    }

    /// Everything up to the matching `close`, as it stands — brackets and all,
    /// so it can be read as markup afterwards.
    fn raw(&mut self, close: char) -> String {
        let from = self.byte_at(self.at);
        let mut to = from;
        // Expected closers: `]` is content markup, `)` is code. The top of the
        // stack also says which lexical rules apply: a string literal or an
        // `http://` link in code is not markup and a `//` there only opens a
        // comment where Typst says it does.
        let mut stack: Vec<char> = vec![close];
        while let Some(c) = self.peek() {
            let code = stack.last() == Some(&')');
            if code {
                if c == '"' {
                    self.skip_string();
                    to = self.byte_at(self.at);
                    continue;
                }
                if c == '`' {
                    self.skip_raw();
                    to = self.byte_at(self.at);
                    continue;
                }
                if c == '/' && self.skip_comment(false) {
                    to = self.byte_at(self.at);
                    continue;
                }
                match c {
                    '(' => {
                        self.at += 1;
                        stack.push(')');
                        to = self.byte_at(self.at);
                    }
                    ')' => {
                        self.at += 1;
                        if stack.last() == Some(&')') {
                            stack.pop();
                        }
                        if stack.is_empty() {
                            break;
                        }
                        to = self.byte_at(self.at);
                    }
                    '[' => {
                        self.at += 1;
                        stack.push(']');
                        to = self.byte_at(self.at);
                    }
                    _ => {
                        self.at += 1;
                        to = self.byte_at(self.at);
                    }
                }
                continue;
            }
            // Content (markup) mode.
            if c == '\\' {
                self.at += 1;
                if self.peek().is_some() {
                    self.at += 1;
                }
                to = self.byte_at(self.at);
                continue;
            }
            if c == '`' {
                self.skip_raw();
                to = self.byte_at(self.at);
                continue;
            }
            if c == '/' && self.skip_comment(true) {
                to = self.byte_at(self.at);
                continue;
            }
            match c {
                '#' => {
                    self.at += 1;
                    if self.peek() == Some('"') {
                        self.skip_string();
                        to = self.byte_at(self.at);
                        continue;
                    }
                    while let Some(name) = self.peek() {
                        if name == '_' || name.is_alphanumeric() {
                            self.at += 1;
                        } else {
                            break;
                        }
                    }
                    match self.peek() {
                        Some('(') => {
                            self.at += 1;
                            stack.push(')');
                        }
                        Some('[') => {
                            self.at += 1;
                            stack.push(']');
                        }
                        _ => {}
                    }
                    to = self.byte_at(self.at);
                }
                '[' => {
                    self.at += 1;
                    stack.push(']');
                    to = self.byte_at(self.at);
                }
                ']' => {
                    self.at += 1;
                    if stack.last() == Some(&']') {
                        stack.pop();
                    }
                    if stack.is_empty() {
                        break;
                    }
                    to = self.byte_at(self.at);
                }
                _ => {
                    self.at += 1;
                    to = self.byte_at(self.at);
                }
            }
        }
        // Lossy in type only, and checked when the lossy-decode family was swept in
        // B11: `from` and `to` both come from `char_indices` over this same
        // `&str`'s bytes, so they are character boundaries by construction and there
        // is nothing for a replacement character to stand in for. Left as it is
        // rather than turned into a fallible read that cannot fail.
        String::from_utf8_lossy(self.src.get(from..to).unwrap_or_default()).into_owned()
    }
}

/// The settings and bodies of one `(…)`.
#[derive(Debug, Default)]
struct Args {
    /// `עמודות: n` on a table.
    columns: Option<usize>,
    /// `רמה: n` on a heading.
    level: Option<u8>,
    parts: Vec<Part>,
}

/// One `פריט[…]` or `תא[…]`, still as markup.
#[derive(Debug)]
struct Part {
    header: bool,
    body: String,
}

/// `1`, `2`, `3` … or `א`, `ב`, `ג` …
fn ordinal_at(kind: char, n: usize) -> String {
    if kind != 'א' {
        return (n + 1).to_string();
    }
    // Hebrew letters, and past כ"ב it falls back to a number rather than
    // inventing a spelling nobody writes.
    const LETTERS: [char; 22] = [
        'א', 'ב', 'ג', 'ד', 'ה', 'ו', 'ז', 'ח', 'ט', 'י', 'כ', 'ל', 'מ', 'נ', 'ס', 'ע', 'פ', 'צ',
        'ק', 'ר', 'ש', 'ת',
    ];
    LETTERS
        .get(n)
        .map_or_else(|| (n + 1).to_string(), ToString::to_string)
}

/// Collapse the whitespace a reading leaves behind, keeping line breaks.
fn tidy(text: &str) -> String {
    text.lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

#[cfg(test)]
mod tests {
    // A panic in a test is a failure report. The workspace denies these in
    // library code, where a panic would take the reader's window with it.
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn a_heading_is_a_heading_and_not_a_paragraph() {
        assert_eq!(
            read("#כותרת1[מבוא]"),
            vec![Block::Heading {
                level: 1,
                text: "מבוא".into()
            }]
        );
        assert_eq!(
            read("#כותרת(רמה: 4)[פרט]"),
            vec![Block::Heading {
                level: 4,
                text: "פרט".into()
            }]
        );
        // `#שער` is the document's own title and is level 1; the subtitle
        // under it is level 2, which is what it is on the page.
        assert_eq!(
            read("#שער[ספר]\n#תת_שער[חלק א]"),
            vec![
                Block::Heading {
                    level: 1,
                    text: "ספר".into()
                },
                Block::Heading {
                    level: 2,
                    text: "חלק א".into()
                }
            ]
        );
    }

    #[test]
    fn a_list_is_items_and_not_nothing() {
        // The defect this file exists for: the items are in the *arguments*,
        // and a reader that skipped the arguments dropped the whole list
        // without a word.
        assert_eq!(
            read("#רשימה(\n  פריט[ראשון],\n  פריט[שני],\n)"),
            vec![
                Block::Item {
                    depth: 0,
                    ordinal: None,
                    text: "ראשון".into()
                },
                Block::Item {
                    depth: 0,
                    ordinal: None,
                    text: "שני".into()
                },
            ]
        );
    }

    #[test]
    fn a_numbered_list_says_how_it_numbers() {
        let read = read("#ממוספרת_עברית(פריט[א], פריט[ב])");
        assert_eq!(
            read,
            vec![
                Block::Item {
                    depth: 0,
                    ordinal: Some("א".into()),
                    text: "א".into()
                },
                Block::Item {
                    depth: 0,
                    ordinal: Some("ב".into()),
                    text: "ב".into()
                },
            ]
        );
        let numbered = super::read("#ממוספרת(פריט[x])");
        assert_eq!(
            numbered[0],
            Block::Item {
                depth: 0,
                ordinal: Some("1".into()),
                text: "x".into()
            }
        );
    }

    #[test]
    fn a_table_is_rows_and_not_nothing() {
        assert_eq!(
            read("#טבלה(עמודות: 2, כותרת_תא[א], כותרת_תא[ב], תא[1], תא[2],)"),
            vec![
                Block::Row {
                    cells: vec!["א".into(), "ב".into()],
                    header: true
                },
                Block::Row {
                    cells: vec!["1".into(), "2".into()],
                    header: false
                },
            ]
        );
    }

    #[test]
    fn a_table_without_columns_still_starts_a_new_row_when_the_cells_change_kind() {
        assert_eq!(
            read("#טבלה(כותרת_תא[א], כותרת_תא[ב], תא[1], תא[2])"),
            vec![
                Block::Row {
                    cells: vec!["א".into(), "ב".into()],
                    header: true
                },
                Block::Row {
                    cells: vec!["1".into(), "2".into()],
                    header: false
                },
            ]
        );
    }

    #[test]
    fn a_footnote_leaves_the_sentence_alone() {
        // Before this, `סוף#הערה[הערה].` read as `סוף הערה .` — the note
        // spliced into the middle of the sentence and the full stop orphaned.
        assert_eq!(
            read("סוף#הערה[הערת שוליים]."),
            vec![
                Block::Paragraph("סוף1.".into()),
                Block::Note {
                    kind: NoteKind::Foot,
                    marker: 1,
                    text: "הערת שוליים".into()
                },
            ]
        );
    }

    #[test]
    fn the_kinds_of_note_are_kept_apart() {
        // An editor's note is *about* the text and is never part of it — the
        // same distinction W20 draws between a correction and a girsa variant.
        let blocks = read("א#הערת_עורך[צריך עיון] ב#מראה_מקום[ברכות ב.] ג#הערתסיום[בסוף]");
        let kinds: Vec<NoteKind> = blocks
            .iter()
            .filter_map(|b| match b {
                Block::Note { kind, .. } => Some(*kind),
                _ => None,
            })
            .collect();
        assert_eq!(
            kinds,
            vec![NoteKind::Editor, NoteKind::Mekor, NoteKind::End]
        );
        assert!(!NoteKind::Editor.is_the_text());
        assert!(NoteKind::Mekor.is_the_text());
    }

    #[test]
    fn a_list_inside_a_list_is_deeper_and_is_still_there() {
        let blocks = read("#רשימה(פריט[חיצוני #ממוספרת(פריט[פנימי])])");
        let depths: Vec<u8> = blocks
            .iter()
            .filter_map(|b| match b {
                Block::Item { depth, .. } => Some(*depth),
                _ => None,
            })
            .collect();
        assert_eq!(depths, vec![0, 1], "the inner item is one level down");
        assert!(blocks.iter().any(|b| matches!(
            b,
            Block::Item { text, .. } if text.contains("פנימי")
        )));
    }

    #[test]
    fn a_body_keeps_the_words_it_opened_with_and_the_rest_stay_where_they_were_written() {
        // Every body this file reads apart has the same shape — a list item, a
        // quote, a heading, a footnote, a table cell — and a block inside one
        // ends the paragraph it is in. So the words written *before* the block
        // were already a block of their own by the time the body came back,
        // and the reader reached for the words at the *end* instead: an item
        // written `אחד <ציטוט> שניים` came out as an item reading `שניים` with
        // `אחד` detached as a paragraph after it. Every word was still there
        // and in the wrong order, which is the kind of loss this project
        // refuses: it does not look like a loss, it looks like a document
        // somebody wrote that way.
        assert_eq!(
            read("#רשימה(פריט[אחד #ציטוט[מובאה] שניים])"),
            vec![
                Block::Item {
                    depth: 0,
                    ordinal: None,
                    text: "אחד".into()
                },
                Block::Quote("מובאה".into()),
                Block::Paragraph("שניים".into()),
            ]
        );
        assert_eq!(
            read("#ציטוט[אחד #כותרת2[כותרת] שניים]"),
            vec![
                Block::Quote("אחד".into()),
                Block::Heading {
                    level: 2,
                    text: "כותרת".into()
                },
                Block::Paragraph("שניים".into()),
            ]
        );
        // A note's own words are the ones it opened with too, and the marker
        // is still left in the sentence that carried it.
        assert_eq!(
            read("טקסט#הערה[אחד #ציטוט[מובאה] שניים] המשך"),
            vec![
                Block::Paragraph("טקסט1 המשך".into()),
                Block::Note {
                    kind: NoteKind::Foot,
                    marker: 1,
                    text: "אחד".into()
                },
                Block::Quote("מובאה".into()),
                Block::Paragraph("שניים".into()),
            ]
        );
        // And the shape that already worked still does: an item that opened
        // with a block has no leading words to take, so its trailing words are
        // still its own.
        assert_eq!(
            read("#רשימה(פריט[#ציטוט[מובאה] שניים])"),
            vec![
                Block::Item {
                    depth: 0,
                    ordinal: None,
                    text: "שניים".into()
                },
                Block::Quote("מובאה".into()),
            ]
        );
    }

    /// A footnote that opens with a block is still a footnote.
    ///
    /// The sibling of the table-in-a-footnote case below, and the last shape a
    /// note can lose its identity in. A note whose body is *only* a block — a
    /// footnote that begins with a quotation or a table rather than with words
    /// of its own — had nothing to hand back by the time the body was read
    /// apart, so the whole note went: no marker in the sentence that carried
    /// it, and no note anywhere in the reading, only the block standing where
    /// the footnote had been. A footnote that vanishes is worse than one drawn
    /// plainly.
    #[test]
    fn a_footnote_that_opens_with_a_block_is_still_a_footnote() {
        assert_eq!(
            read("טקסט#הערה[#ציטוט[מובאה]] המשך"),
            vec![
                Block::Paragraph("טקסט1 המשך".into()),
                Block::Note {
                    kind: NoteKind::Foot,
                    marker: 1,
                    text: String::new()
                },
                Block::Quote("מובאה".into()),
            ]
        );
        // The same for the other kinds, and for a note whose one block is a
        // table: the row is still there and so is the note that held it.
        let blocks = read("טקסט#הערת_צד[#טבלה(עמודות: 1, תא[א])] המשך");
        assert!(
            blocks.iter().any(|b| matches!(
                b,
                Block::Note {
                    kind: NoteKind::Side,
                    marker: 1,
                    ..
                }
            )),
            "{blocks:#?}"
        );
        assert!(
            blocks.iter().any(|b| matches!(b, Block::Row { .. })),
            "{blocks:#?}"
        );
        assert!(
            blocks
                .iter()
                .any(|b| matches!(b, Block::Paragraph(text) if text == "טקסט1 המשך")),
            "{blocks:#?}"
        );
        // A note with nothing in it at all is still nothing, and no marker is
        // left behind for it.
        assert_eq!(
            read("טקסט#הערה[] המשך"),
            vec![Block::Paragraph("טקסט המשך".into())]
        );
    }

    #[test]
    fn a_footnote_with_a_table_in_it_is_still_a_footnote() {
        // Found in Ksav's own sample document, and it is the sharpest form of
        // the bug: the table ended the note's paragraph while the note was
        // still being read, so the note's words left as a stray paragraph and
        // the note came out empty — which meant no marker in the cell above
        // and no note anywhere. A footnote that vanishes is worse than one
        // drawn plainly.
        let blocks = read(
            "תא#הערה[מלים
#טבלה(עמודות: 2, תא[א], תא[ב])]",
        );
        assert_eq!(
            blocks[0],
            Block::Paragraph("תא1".into()),
            "the marker is still in the sentence: {blocks:#?}"
        );
        assert_eq!(
            blocks[1],
            Block::Note {
                kind: NoteKind::Foot,
                marker: 1,
                text: "מלים".into()
            },
            "{blocks:#?}"
        );
        assert_eq!(
            blocks[2],
            Block::Row {
                cells: vec!["א".into(), "ב".into()],
                header: false
            },
            "and the table it held follows it: {blocks:#?}"
        );
    }

    #[test]
    fn a_table_inside_a_footnote_inside_a_cell_still_comes_out() {
        // Ksav's own sample document does exactly this. Nothing here pretends
        // to keep the containment — the blocks are flat — but every word is
        // present and addressable, which is the property that matters.
        let blocks =
            read("#טבלה(עמודות: 1, תא[ראה הערה#הערה[#טבלה(עמודות: 2, תא[פנימי א], תא[פנימי ב])]])");
        let words: String = format!("{blocks:?}");
        assert!(words.contains("פנימי א"), "{blocks:#?}");
        assert!(words.contains("פנימי ב"), "{blocks:#?}");
    }

    #[test]
    fn an_unknown_command_keeps_its_words() {
        // Ksav gains style commands. A reader that dropped what it did not
        // know would lose a sentence for a font change.
        assert_eq!(
            read("#פקודה_שאין[מילים]"),
            vec![Block::Paragraph("מילים".into())]
        );
        assert_eq!(
            read("א #הדגשה[ב] ג"),
            vec![Block::Paragraph("א ב ג".into())]
        );
    }

    /// An inline command between two letters prints between two letters.
    ///
    /// Typst puts no space either side of a content block that was written
    /// with none, so a word somebody put emphasis on in the middle of — a
    /// letter of a d'rush made bold, a word linkified in place — is still one
    /// word on the page. The reader inserted a space between the text and the
    /// command's own words, and `אבג` came back as `א בג`: two words, neither
    /// of which is in the sefer, and a search for either of them misses.
    #[test]
    fn an_inline_command_does_not_open_a_gap_inside_a_word() {
        assert_eq!(read("א#הדגשה[ב]ג"), vec![Block::Paragraph("אבג".into())]);
        // …and the same in the middle of a Hebrew word with a niqqud under it,
        // where the command sits on a letter and not between words.
        assert_eq!(read("שָׁ#הדגשה[לו]ם"), vec![Block::Paragraph("שָׁלום".into())]);
        // A space the writer did write is still a space.
        assert_eq!(
            read("א #הדגשה[ב] ג"),
            vec![Block::Paragraph("א ב ג".into())]
        );
    }

    #[test]
    fn a_setting_has_no_words_in_it() {
        assert_eq!(read("#הגדרות_רשימות(סמן: ([◆], [–]), הזחה: 1.5em)"), vec![]);
    }

    #[test]
    fn an_escaped_bracket_is_a_bracket() {
        assert_eq!(
            read(r"\#לא פקודה \[ולא סוגר\]"),
            vec![Block::Paragraph("#לא פקודה [ולא סוגר]".into())]
        );
    }

    #[test]
    fn a_comment_is_not_words_and_does_not_make_a_block() {
        // A Typst comment is layout, not text. Its words were read as prose,
        // and a command written inside one turned into a heading or a list
        // item in the reading.
        assert_eq!(
            read("שלום // הערה\nעולם"),
            vec![Block::Paragraph("שלום\nעולם".into())]
        );
        assert_eq!(
            read("א /* #כותרת1[כותרת] */ ג"),
            vec![Block::Paragraph("א ג".into())]
        );
        // Nested block comments close at their own matching `*/`.
        assert_eq!(
            read("א /* outer /* inner */ still outer */ ג #כותרת1[ב]"),
            vec![
                Block::Paragraph("א ג".into()),
                Block::Heading {
                    level: 1,
                    text: "ב".into()
                }
            ]
        );
        // A bracket inside a comment in a body does not end the body.
        assert_eq!(
            read("#ציטוט[אחד /* ] */שניים]"),
            vec![Block::Quote("אחד שניים".into())]
        );
    }

    #[test]
    fn urls_strings_raw_blocks_and_escaped_slashes_are_not_comments() {
        // A markup URL is a link, not a comment: the rest of the line is text.
        assert_eq!(
            read("ראה https://example.org/a ואז עוד"),
            vec![Block::Paragraph("ראה https://example.org/a ואז עוד".into())]
        );
        assert_eq!(
            read("ראה http://example.org/b ואז עוד"),
            vec![Block::Paragraph("ראה http://example.org/b ואז עוד".into())]
        );
        // `//` inside a code string is text, not a comment.
        assert_eq!(
            read("#קישור(\"https://example.org\")[קישור] ואז עוד"),
            vec![Block::Paragraph("קישור ואז עוד".into())]
        );
        // The same inside a content body, where the body is first cut out by
        // raw() before its command arguments are read.
        assert_eq!(
            read("#ציטוט[ראה #קישור(\"https://example.org\")[קישור] ואז עוד]"),
            vec![Block::Quote("ראה קישור ואז עוד".into())]
        );
        // `//` inside a backtick raw block is text.
        assert_eq!(
            read("א `// ולא הערה` ב"),
            vec![Block::Paragraph("א `// ולא הערה` ב".into())]
        );
        // An escaped `\/\/` is prose, not a comment.
        assert_eq!(read("א \\/\\/ ב"), vec![Block::Paragraph("א // ב".into())]);
        // A real comment is still skipped.
        assert_eq!(read("א // הערה\nב"), vec![Block::Paragraph("א\nב".into())]);
    }

    #[test]
    fn a_comment_in_nested_arguments_does_not_close_the_call() {
        // #137: a `)` written inside a comment in a nested call's arguments
        // closed that call early — and the enclosing call with it — so the
        // rest of a table came out as prose. `מיזוג` is a real Ksav cell and a
        // nested call in the table's own arguments.
        assert_eq!(
            read("#טבלה(עמודות: 2, מיזוג(/* ) */ 2)[רחב], תא[א])"),
            vec![Block::Row {
                cells: vec!["רחב".into(), "א".into()],
                header: false
            }]
        );
        // The same with a line comment, which ends at its newline and leaves
        // the rest of the nested call to be read.
        assert_eq!(
            read("#טבלה(עמודות: 2, מיזוג(// )\n2)[רחב], תא[א])"),
            vec![Block::Row {
                cells: vec!["רחב".into(), "א".into()],
                header: false
            }]
        );
        // And a comment in a content body inside the nested arguments.
        assert_eq!(
            read("#טבלה(עמודות: 2, מיזוג(2)[א /* ) */ ב], תא[ג])"),
            vec![Block::Row {
                cells: vec!["א ב".into(), "ג".into()],
                header: false
            }]
        );
    }

    #[test]
    fn a_document_that_stops_mid_bracket_yields_what_it_had() {
        // This runs over files somebody is in the middle of typing.
        let blocks = read("#כותרת1[מבוא]\n\nטקסט#הערה[לא נסגר");
        assert!(blocks.contains(&Block::Heading {
            level: 1,
            text: "מבוא".into()
        }));
        assert!(!blocks.is_empty());
    }

    #[test]
    fn a_stray_closing_bracket_in_a_setting_does_not_panic() {
        // Half-typed documents are read all the time. A `]` where a setting
        // never opened a bracket used to underflow the nesting count.
        assert_eq!(read("#טבלה(עמודות: 2])"), vec![]);
        assert_eq!(read("#כותרת(רמה: 4])"), vec![]);
    }

    #[test]
    fn a_quote_spanning_a_blank_line_stays_one_quote_in_order() {
        // A blank line inside a content body is layout inside the quote, not
        // two documents. Split out as a paragraph it came back *after* the
        // quote it had been cut from, with the words out of order.
        assert_eq!(
            read("#ציטוט[פסקה ראשונה\n\nפסקה שנייה]"),
            vec![Block::Quote("פסקה ראשונה\nפסקה שנייה".into())]
        );
        assert_eq!(
            read("#רשימה(פריט[ראשון\n\nשני])"),
            vec![Block::Item {
                depth: 0,
                ordinal: None,
                text: "ראשון\nשני".into()
            }]
        );
    }

    #[test]
    fn a_blank_line_ends_a_paragraph_and_one_newline_does_not() {
        assert_eq!(
            read("שורה א\nשורה ב\n\nפסקה שנייה"),
            vec![
                Block::Paragraph("שורה א\nשורה ב".into()),
                Block::Paragraph("פסקה שנייה".into()),
            ]
        );
    }

    /// The same document in both spellings reads to the same blocks.
    ///
    /// This is the fence, and it is written as a translation rather than as a
    /// list of names on purpose: a list would be a second copy of [`ALIASES`]
    /// and would agree with it by construction. Here the Hebrew half is read by
    /// the code that always worked, and the English half has to arrive at the
    /// same answer — headings at the same levels, items at the same depths, the
    /// header row still a header row, the note still lifted out of its
    /// sentence.
    ///
    /// Before the aliases, every English block came back `Paragraph`.
    #[test]
    fn an_english_document_reads_the_same_as_its_hebrew_twin() {
        const HE: &str = "#שער[ספר]
#כותרת4[פרק]

טקסט#הערה[שוליים] המשך.

#רשימה(פריט[ראשון], פריט[שני #ממוספרת(פריט[פנימי])])

#טבלה(עמודות: 2, כותרת_תא[א], כותרת_תא[ב], תא[1], תא[2])

#ציטוט[מובאה]

#הגדרות_כותרות(רמה: 2)

#מעבר_עמוד";
        const EN: &str = "#title[ספר]
#h4[פרק]

טקסט#fnote[שוליים] המשך.

#bullets(item[ראשון], item[שני #numbered(item[פנימי])])

#mktable(columns: 2, headcell[א], headcell[ב], cell[1], cell[2])

#blockquote[מובאה]

#headings_config(level: 2)

#pbreak";
        let he = read(HE);
        assert_eq!(read(EN), he, "the English spelling read differently");
        // …and the Hebrew reading is not itself a flat run of paragraphs, or
        // the equality above would hold for the wrong reason — which is the
        // shape `ONLY_AT_TOP` takes in a comparison test.
        assert!(
            he.iter()
                .any(|b| matches!(b, Block::Heading { level: 4, .. }))
                && he.iter().any(|b| matches!(b, Block::Item { depth: 1, .. }))
                && he
                    .iter()
                    .any(|b| matches!(b, Block::Row { header: true, .. }))
                && he.iter().any(|b| matches!(b, Block::Note { .. }))
                && he.iter().any(|b| matches!(b, Block::Quote(_))),
            "{he:#?}"
        );
    }

    /// No name is in the table twice, on either side.
    ///
    /// [`hebrew`] takes the first match, so a duplicate is a silent preference
    /// rather than an error — and the two sides are different kinds of
    /// duplicate: a repeated Hebrew name is a typo, a repeated English one is
    /// two commands that would read as one.
    #[test]
    fn the_alias_table_has_no_name_twice() {
        for table in [ALIASES, PARAM_ALIASES] {
            for (i, (he, en)) in table.iter().enumerate() {
                let dup_he = table.iter().skip(i + 1).find(|(h, _)| h == he);
                let dup_en = table.iter().skip(i + 1).find(|(_, e)| e == en);
                assert!(dup_he.is_none(), "{he} is in the table twice");
                assert!(dup_en.is_none(), "{en} is in the table twice");
            }
        }
    }

    /// A settings command has no words in it in either language.
    #[test]
    fn an_english_setting_is_still_a_setting() {
        // The English half is a *suffix* where the Hebrew is a prefix, which is
        // why this is its own case rather than a row of the table.
        for src in [
            "#הגדרות_רשימות(סמן: ([◆], [–]))",
            "#lists_config(marker: ([◆], [–]))",
            "#footnote_config(spacing: 1em)",
            "#tables_config(inset: 4pt)",
        ] {
            assert_eq!(read(src), vec![], "{src} left words behind");
        }
    }

    #[test]
    fn a_break_ends_a_paragraph_and_adds_no_words() {
        assert_eq!(
            read("א\n#מעבר_עמוד\nב"),
            vec![Block::Paragraph("א".into()), Block::Paragraph("ב".into())]
        );
    }

    /// A citation's words are a string, and sefer words have brackets in them.
    ///
    /// `מילים:` is what [`crate::mekor_with_words`] writes the quoted words as
    /// — `(הגה)`, `[הרמ"א]`, and every other parenthetical in a Shulchan Arukh.
    /// The argument scanner read a string's characters as the call's own, so
    /// the `]` in those words closed the argument list early, the `)` that
    /// followed opened a string that never closed, and everything from the
    /// citation on was eaten: the printed citation gone out of its own note,
    /// and every block after it in the document gone with it. A sefer that
    /// stops mid-sentence looks exactly like a document that ended there.
    ///
    /// Written through the writer rather than by hand, because this is the
    /// round trip: what [`crate::mekor_with_words`] writes, this file has to be
    /// able to read.
    #[test]
    fn a_citation_whose_words_carry_a_bracket_does_not_swallow_the_document() {
        for words in ["(הגה)", "[הרמ\"א]", "א]ב", "א)ב", "א[ב", "א(ב"] {
            let markup = format!(
                "{}\n{}\n#כותרת1[סוף]\n",
                crate::quote_block("יתגבר כארי"),
                crate::mekor_with_words(
                    "שו\"ע או\"ח א' א'",
                    Some("girsa:shulchan-arukh/orach-chayim/1:1"),
                    Some(girsa_source::Range {
                        from: 0,
                        to: Some(4),
                    }),
                    Some(words),
                )
            );
            let blocks = read(&markup);
            assert!(
                blocks.iter().any(|b| matches!(
                    b,
                    Block::Note { kind: NoteKind::Mekor, text, .. }
                        if text == "שו\"ע או\"ח א' א'"
                )),
                "{words:?}: the citation lost its printed form: {blocks:#?}"
            );
            assert!(
                blocks
                    .iter()
                    .any(|b| matches!(b, Block::Heading { text, .. } if text == "סוף")),
                "{words:?}: the rest of the document was read as part of the citation: {blocks:#?}"
            );
        }
    }
}
