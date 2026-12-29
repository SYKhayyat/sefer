//! `POST /clip`: what Ksav hands to another application — plain words and HTML,
//! with no markup in either.
//!
//! The request is the document request the export services read, with `part`
//! beside it: the source being handed over (a selection made whole, a note, a
//! heading). `body` is the document it came from, which supplies what the part
//! needs to stand on its own: its setup lines and the bodies of the deferred
//! notes marked in it. Without `part` the whole document is handed over.
//!
//! The words are the `format` service's plain text and the HTML is the EPUB
//! writer's, over the same document model, so there is no second reading of the
//! markup anywhere.

use serde_json::{json, Value};
use typst::syntax::{SyntaxKind, SyntaxNode};

use crate::assets::Assets;
use crate::docnodes::{canonical_name, nodes};
use crate::model::{epub, Document};
use crate::noteindex::Rules;
use crate::scan::scan_bytes;
use crate::services::Reply;
use crate::wire;

/// A call that only sets something: it prints nothing, and a fragment needs it.
fn is_setting(name: &str) -> bool {
    [name, canonical_name(name)]
        .iter()
        .any(|n| n.starts_with("הגדרות_") || n.ends_with("_config"))
}

fn is_statement(line: &str) -> bool {
    ["#let", "#set", "#show", "#import"].iter().any(|k| {
        line.strip_prefix(k).is_some_and(|rest| {
            !rest
                .chars()
                .next()
                .is_some_and(|c| c.is_alphanumeric() || c == '_')
        })
    })
}

/// The document's own top-level `#let`, `#set`, `#show` and settings calls.
fn setup_of(doc: &str) -> Vec<&str> {
    let facts = scan_bytes(doc, false);
    let ns = nodes(doc, &facts);
    let roots: Vec<_> = ns.iter().filter(|n| n.parent.is_none()).collect();
    let inside = |at: usize| {
        let i = roots.partition_point(|n| n.from < at);
        i > 0 && at < roots[i - 1].to
    };
    let mut pairs = facts.closes.clone();
    pairs.sort_unstable();
    let mut next_pair = 0;
    let mut farthest = 0;
    let mut out = Vec::new();
    let mut end = 0;
    let mut at = 0;
    for line in doc.split_inclusive('\n') {
        let from = at;
        at += line.len();
        if from < end || !is_statement(line) || inside(from) {
            continue;
        }
        end = from + line.trim_end_matches(['\n', '\r']).len();
        // A statement runs on while a bracket it opened is still open.
        while next_pair < pairs.len() && pairs[next_pair].0 < from {
            next_pair += 1;
        }
        farthest = farthest.max(from);
        loop {
            while next_pair < pairs.len() && pairs[next_pair].0 < end {
                farthest = farthest.max(pairs[next_pair].1);
                next_pair += 1;
            }
            if farthest < end || end >= doc.len() {
                break;
            }
            end = doc[end + 1..].find('\n').map_or(doc.len(), |i| end + 1 + i);
        }
        out.push(&doc[from..end]);
    }
    for n in roots {
        if is_setting(&n.name) {
            out.push(&doc[n.from..n.to]);
        }
    }
    out
}

/// `part` with each deferred body in it replaced by its own words.
fn unwrapped(part: &str, rules: &Rules) -> String {
    let facts = scan_bytes(part, false);
    let mut out = part.to_string();
    let mut limit = part.len();
    for n in nodes(part, &facts).iter().rev() {
        if let (true, Some(&(from, to))) = (rules.defs.contains(&n.name), n.bodies.first()) {
            if n.to <= limit {
                out.replace_range(n.from..n.to, &part[from..to]);
                limit = n.from;
            }
        }
    }
    out
}

/// `part` of `doc` as a document of its own: the setup it was written under and
/// the body of every deferred note marked in it, which is written elsewhere.
fn assemble(doc: &str, part: &str) -> String {
    let mut pieces: Vec<&str> = setup_of(doc)
        .into_iter()
        .filter(|s| !part.contains(s))
        .collect();
    let rules = Rules::app();
    let marked = rules.refs.keys().any(|name| part.contains(name.as_str()));
    // A body selected without its marker is words like any other: left as a
    // deferred body it would be moved to a marker that is not there.
    let opened = if marked {
        part.to_string()
    } else {
        unwrapped(part, &rules)
    };
    pieces.push(&opened);
    if marked {
        let facts = scan_bytes(doc, false);
        let bodies: Vec<String> = nodes(doc, &facts)
            .iter()
            .filter(|n| rules.defs.contains(&n.name))
            .map(|n| format!("#{}", doc[n.from..n.to].trim_start_matches('#')))
            .filter(|b| !part.contains(b.as_str()))
            .collect();
        let mut input = pieces.join("\n\n");
        for body in bodies {
            input.push('\n');
            input.push_str(&body);
        }
        return input;
    }
    pieces.join("\n\n")
}

/// The raw Typst a writer may type, rewritten as what the two writers read.
/// Without this they print it as source: statements and code blocks, labels,
/// references, mathematics, shorthands, term lists, nested marker lists and
/// Typst's own functions.
struct Reading<'a> {
    /// Names of the pictures that travel with the request; any other prints
    /// nothing, rather than its file name.
    pictures: &'a [&'a str],
}

impl Reading<'_> {
    fn node(&self, node: &SyntaxNode) -> String {
        match node.kind() {
            SyntaxKind::Label | SyntaxKind::Ref => String::new(),
            SyntaxKind::Equation => {
                let whole = node.full_text();
                crate::escape::content(whole.trim_matches('$').trim())
            }
            SyntaxKind::Shorthand => match node.full_text().as_str() {
                "--" => "\u{2013}".to_string(),
                "---" => "\u{2014}".to_string(),
                "..." => "\u{2026}".to_string(),
                "~" => "\u{a0}".to_string(),
                other => other.to_string(),
            },
            // A term and its description, as a paragraph of their own.
            SyntaxKind::TermItem => {
                let rest: String = node.children().skip(1).map(|c| self.node(c)).collect();
                format!("\n\n{}", rest.trim_start())
            }
            _ if node.children().len() == 0 => node.full_text().to_string(),
            _ => self.children(node),
        }
    }

    fn children(&self, node: &SyntaxNode) -> String {
        let kids: Vec<&SyntaxNode> = node.children().collect();
        let mut out = String::new();
        let mut i = 0;
        while i < kids.len() {
            let kid = kids[i];
            match kid.kind() {
                SyntaxKind::ListItem | SyntaxKind::EnumItem => {
                    let (list, next) = self.list(&kids, i);
                    out.push_str(&list);
                    i = next;
                    continue;
                }
                SyntaxKind::Hash => {
                    if let Some(code) = kids.get(i + 1).and_then(|c| self.code(c)) {
                        out.push_str(&code);
                        i += 2;
                        continue;
                    }
                    out.push('#');
                }
                _ => out.push_str(&self.node(kid)),
            }
            i += 1;
        }
        out
    }

    /// Neighbouring marker items as one `#רשימה` / `#ממוספרת`, which may nest.
    fn list(&self, kids: &[&SyntaxNode], from: usize) -> (String, usize) {
        let kind = kids[from].kind();
        let command = if kind == SyntaxKind::ListItem {
            "רשימה"
        } else {
            "ממוספרת"
        };
        let mut items = Vec::new();
        let mut next = from;
        let mut i = from;
        while i < kids.len() {
            if kids[i].kind() == kind {
                let body: String = kids[i].children().skip(1).map(|c| self.node(c)).collect();
                items.push(format!("פריט[{}]", body.trim()));
                next = i + 1;
            } else if !matches!(kids[i].kind(), SyntaxKind::Space | SyntaxKind::Parbreak) {
                break;
            }
            i += 1;
        }
        (format!("#{command}({})", items.join(", ")), next)
    }

    /// What stands in for `#` and the expression after it, where the writers
    /// would not read it themselves.
    fn code(&self, node: &SyntaxNode) -> Option<String> {
        match node.kind() {
            SyntaxKind::SetRule
            | SyntaxKind::ShowRule
            | SyntaxKind::LetBinding
            | SyntaxKind::ModuleImport
            | SyntaxKind::CodeBlock => Some(String::new()),
            SyntaxKind::FuncCall => self.call(node),
            _ => None,
        }
    }

    fn call(&self, node: &SyntaxNode) -> Option<String> {
        let mut kids = node.children();
        let callee = kids.next()?.full_text().to_string();
        let args = kids.next()?;
        let bodies: Vec<String> = args
            .children()
            .filter(|c| c.kind() == SyntaxKind::ContentBlock)
            .map(|c| {
                c.children()
                    .filter(|m| m.kind() == SyntaxKind::Markup)
                    .map(|m| self.node(m))
                    .collect()
            })
            .collect();
        let first_string = args
            .children()
            .find(|c| c.kind() == SyntaxKind::Str)
            .map(|c| c.full_text().trim_matches('"').to_string());
        let name = canonical_name(&callee);
        let listed = |command: &str| {
            let items: Vec<String> = bodies.iter().map(|b| format!("פריט[{b}]")).collect();
            format!("#{command}({})", items.join(", "))
        };
        Some(match name {
            "linebreak" => "#מעבר_שורה()".to_string(),
            "link" => match bodies.is_empty() {
                false => bodies.concat(),
                true => crate::escape::content(&first_string.unwrap_or_default()),
            },
            "enum" if !bodies.is_empty() => listed("ממוספרת"),
            "list" if !bodies.is_empty() => listed("רשימה"),
            "תמונה" | "image" => match first_string {
                Some(file) if self.pictures.contains(&file.as_str()) => return None,
                _ => String::new(),
            },
            // Typst's own functions, which the prelude does not name: their
            // words are what is printed.
            _ if callee.is_ascii() && crate::model::vocab::spelled(&callee).is_none() => {
                bodies.concat()
            }
            _ => return None,
        })
    }
}

/// `source` with its raw Typst rewritten.
fn readable(source: &str, pictures: &[&str]) -> String {
    Reading { pictures }.node(&typst::syntax::parse(source))
}

/// The runs of `source` that print as written: no markup, no call's arguments.
fn prose_runs(node: &SyntaxNode, at: usize, runs: &mut Vec<(usize, usize)>) {
    let end = at + node.len();
    if matches!(
        node.kind(),
        SyntaxKind::Text | SyntaxKind::Space | SyntaxKind::SmartQuote
    ) {
        match runs.last_mut() {
            Some(last) if last.1 == at => last.1 = end,
            _ => runs.push((at, end)),
        }
        return;
    }
    let mut from = at;
    for child in node.children() {
        // Code has spaces and no words of its own; only markup is read.
        if node.kind() == SyntaxKind::Markup || !child.kind().is_trivia() {
            prose_runs(child, from, runs);
        }
        from += child.len();
    }
}

/// Where `words` stands in `text`, any stretch of white space matching any other.
fn occurrences(text: &str, words: &str) -> Vec<(usize, usize)> {
    let wanted: Vec<&str> = words.split_whitespace().collect();
    let Some((first, rest)) = wanted.split_first() else {
        return Vec::new();
    };
    text.match_indices(first)
        .filter_map(|(at, _)| {
            let mut end = at + first.len();
            for word in rest {
                let tail = &text[end..];
                let after = tail.trim_start();
                if after.len() == tail.len() || !after.starts_with(word) {
                    return None;
                }
                end += tail.len() - after.len() + word.len();
            }
            Some((at, end))
        })
        .collect()
}

/// A replacement found in the words of a selection, to be made in its source.
pub(crate) struct Found {
    /// Where the words start, in characters of the words.
    pub from: usize,
    pub words: String,
    pub markup: String,
}

/// Make each replacement in `source` where the same words stand in `shown`, its
/// plain text. One that markup splits is left alone: the source is not lost to
/// a link.
pub(crate) fn place(source: &str, shown: &str, found: &[Found]) -> String {
    let mut runs = Vec::new();
    prose_runs(&typst::syntax::parse(source), 0, &mut runs);
    let mut edits: Vec<(usize, usize, &str)> = Vec::new();
    for f in found {
        let at = shown
            .char_indices()
            .nth(f.from)
            .map_or(shown.len(), |(i, _)| i);
        let nth = occurrences(shown, &f.words)
            .iter()
            .filter(|&&(from, _)| from < at)
            .count();
        let here = runs
            .iter()
            .flat_map(|&(a, b)| {
                occurrences(&source[a..b], &f.words)
                    .into_iter()
                    .map(move |(x, y)| (a + x, a + y))
            })
            .nth(nth);
        if let Some((from, to)) = here {
            edits.push((from, to, f.markup.as_str()));
        }
    }
    edits.sort_by_key(|e| std::cmp::Reverse(e.0));
    let mut out = source.to_string();
    let mut limit = source.len();
    for (from, to, markup) in edits {
        if to <= limit {
            out.replace_range(from..to, markup);
            limit = from;
        }
    }
    out
}

/// The words of a selection, as another application is told them.
pub(crate) fn words(source: &str) -> String {
    let (resolved, _) = crate::docformat::resolve_deferred(source);
    crate::docformat::plain(&readable(&resolved, &[]))
        .trim()
        .to_string()
}

/// `POST /clip` → `{ok, text, html}`.
pub fn clip_request(input: &str) -> Reply {
    let mut v: Value = match serde_json::from_str(input) {
        Ok(v) => v,
        Err(e) => return Reply::fail(format!("malformed clip request: {e}")),
    };
    let Some(body) = v.get("body").and_then(Value::as_str) else {
        return Reply::fail("malformed clip request: body must be a string");
    };
    let whole = match v.get("part").and_then(Value::as_str) {
        Some(part) => assemble(body, part),
        None => body.to_string(),
    };
    if let Some(object) = v.as_object_mut() {
        object.insert("body".to_string(), json!(whole));
    }
    let d = match wire::read_document(&v.to_string()) {
        Ok(d) => d,
        Err(why) => return Reply::fail(format!("{} · {}", why.he, why.en)),
    };
    // Deferred notes go back where they are marked before either writer reads.
    let (source, _) = crate::docformat::resolve_deferred(&d.expanded.text);
    // The cleaning an export asks for (pointing, the names) is asked of this too.
    let source = crate::print::clean(&source, &d.cfg);
    let (assets, _missing, _refused) = Assets::from_request(&d.v);
    // Words carry no pictures; HTML carries those it has.
    let text = crate::docformat::plain(&readable(&source, &[]));
    let pictures: Vec<&str> = assets.files.iter().map(|a| a.name.as_str()).collect();
    let doc = Document::read_with_parts(&readable(&source, &pictures), &d.cfg, &assets, &d.parts);
    Reply::ok(json!({
        "ok": true,
        "text": text,
        "html": epub::html_fragment(&doc, &assets),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clip(body: &str, part: &str) -> Value {
        let reply = clip_request(&json!({ "body": body, "part": part }).to_string());
        serde_json::from_str(&reply.json()).expect("a JSON answer")
    }

    /// The words and the HTML of `part` standing by itself.
    fn both(part: &str) -> (String, String) {
        let v = clip(part, part);
        (
            v["text"].as_str().expect("text").trim().to_string(),
            v["html"].as_str().expect("html").to_string(),
        )
    }

    #[test]
    fn a_mark_leaves_only_its_words() {
        let (text, html) = both("אלף #הדגשה[בית] גימל");
        assert_eq!(text, "אלף בית גימל");
        assert_eq!(html, "<p>אלף <strong>בית</strong> גימל</p>");
    }

    #[test]
    fn a_selected_marker_brings_its_note() {
        let doc = "#let y = 1\n\nאלף#הערה_בשם(\"1\") בית\n\n#גוף_הערה(\"1\")[גוף ההערה]\n";
        let v = clip(doc, "אלף#הערה_בשם(\"1\")");
        let text = v["text"].as_str().unwrap();
        let html = v["html"].as_str().unwrap();
        assert!(text.contains("גוף ההערה"), "{text}");
        assert!(html.contains("גוף ההערה"), "{html}");
        for out in [text, html] {
            assert!(!out.contains("הערה_בשם"), "{out}");
            assert!(!out.contains("let y"), "{out}");
        }
    }

    #[test]
    fn setup_statements_are_found_whole() {
        let doc = "#let y = 1\n#set text(\n  size: 12pt,\n)\nא\n#הדגשה[\n#let z = 2\n]\n#הגדרות_כותרות(גודל: 14)\n#letter\n";
        assert_eq!(
            setup_of(doc),
            vec![
                "#let y = 1",
                "#set text(\n  size: 12pt,\n)",
                "#הגדרות_כותרות(גודל: 14)",
            ]
        );
    }

    #[test]
    fn a_selection_inside_a_deferred_body_keeps_its_words() {
        let doc = "אלף#הערה_בשם(\"1\")\n\n#גוף_הערה(\"1\")[גוף]\n";
        let v = clip(doc, "#גוף_הערה(\"1\")[גוף]");
        assert_eq!(v["text"].as_str().unwrap().trim(), "גוף");
    }

    #[test]
    fn the_html_keeps_headings_lists_tables_and_notes() {
        let (_, html) = both("#כותרת2[שער]\n\n- a\n- b\n\n#טבלה(עמודות: 2, תא[א], תא[ב])\n");
        assert!(html.contains("<h2>שער</h2>"), "{html}");
        assert!(html.contains("<ul><li>a</li><li>b</li></ul>"), "{html}");
        assert!(html.contains("<td>"), "{html}");
        let (text, html) = both("מלה#הערה[הסבר] סוף");
        assert!(
            text.contains("הסבר") && html.contains("הסבר"),
            "{text} {html}"
        );
    }

    #[test]
    fn a_link_lands_in_the_source_and_keeps_its_formatting() {
        let source = "עיין #הדגשה[היטב] ברכות\nב ועוד #ציון(\"ברכות ב\")";
        let shown = words(source);
        assert!(!shown.contains('#'), "{shown}");
        let from = shown[..shown.find("ברכות").unwrap()].chars().count();
        let found = Found {
            from,
            words: "ברכות ב".to_string(),
            markup: "LINK".to_string(),
        };
        assert_eq!(
            place(source, &shown, &[found]),
            "עיין #הדגשה[היטב] LINK ועוד #ציון(\"ברכות ב\")"
        );
    }

    /// Every construct #232 named, and no source punctuation in either form.
    #[test]
    fn no_markup_reaches_another_application() {
        let doc = "#set text(\n  size: 12pt,\n)\n#{ let a = 1 }\n#show heading: it => it\n\n\
                   #כותרת1[פתיחה #הדגשה[חשובה]] <a>\n\nאלף @a $x^2$ -- בית#linebreak()גימל \
                   #link(\"https://x.org\")\n\n/ term: def\n\n#enum[first][second]\n\n\
                   - one\n  - two\n\n#תוכן()\n\n#מרכז[אמצע]\n\n// הערה\n";
        let (text, html) = both(doc);
        let shown = html.replace('\n', " ");
        let mut words = String::new();
        let mut in_tag = false;
        for c in shown.chars() {
            match c {
                '<' => in_tag = true,
                '>' => in_tag = false,
                _ if !in_tag => words.push(c),
                _ => {}
            }
        }
        for out in [text.as_str(), words.as_str()] {
            for leak in [
                "#", "size:", "let a", "it =>", "@a", "$", "--", "/ term", "first]", "&lt;a",
            ] {
                assert!(!out.contains(leak), "{leak} in {out}");
            }
            for kept in [
                "פתיחה",
                "חשובה",
                "one",
                "two",
                "אמצע",
                "first",
                "second",
                "term",
                "def",
                "x.org",
            ] {
                assert!(out.contains(kept), "{kept} missing from {out}");
            }
        }
    }
}
