//! Note rules shared by the engine and the in-editor wasm module.
//!
//! Two decisions that the editor used to make in TypeScript live here, once:
//!
//!   - which destination a note's arguments name (`Pick`), and
//!   - where a newly deferred body is filed (`Filed`).
//!
//! Offsets in and out are UTF-16 code units, the editor's coordinates; the
//! scanner (`ksav-lex`) is asked for byte offsets internally.

use std::collections::HashMap;

use ksav_lex::{scan_bytes, Facts};

fn byte_to_utf16(text: &str, byte: usize) -> usize {
    let mut at = byte.min(text.len());
    while at > 0 && !text.is_char_boundary(at) {
        at -= 1;
    }
    if text.is_ascii() {
        return at;
    }
    text[..at].chars().map(char::len_utf16).sum()
}

fn utf16_to_byte(text: &str, at: usize) -> Option<usize> {
    if text.is_ascii() {
        return (at <= text.len()).then_some(at);
    }
    let mut seen = 0usize;
    for (byte, ch) in text.char_indices() {
        if seen == at {
            return Some(byte);
        }
        let next = seen + ch.len_utf16();
        if next > at {
            return None;
        }
        seen = next;
    }
    (seen == at).then_some(text.len())
}

fn skip_space_tab(text: &str, mut i: usize) -> usize {
    let bytes = text.as_bytes();
    while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
        i += 1;
    }
    i
}

fn js_trim_end(text: &str) -> &str {
    text.trim_end_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
}

fn is_name_start(c: char) -> bool {
    c.is_ascii_alphabetic() || ('\u{0590}'..='\u{05ff}').contains(&c) || c == '_'
}

fn name_end(s: &str, start: usize) -> usize {
    let mut end = start;
    let mut chars = s[start..].char_indices().peekable();
    let Some(&(_, first)) = chars.peek() else {
        return start;
    };
    if !is_name_start(first) {
        return start;
    }
    while let Some(&(i, c)) = chars.peek() {
        if i == 0 || is_name_start(c) || c.is_ascii_digit() {
            end = start + i + c.len_utf8();
            chars.next();
        } else {
            break;
        }
    }
    end
}

fn skip_ws(s: &str, mut i: usize) -> usize {
    while i < s.len() {
        let c = s[i..].chars().next().unwrap();
        if !c.is_whitespace() {
            break;
        }
        i += c.len_utf8();
    }
    i
}

fn arg_name(arg: &str) -> Option<&str> {
    let i = skip_ws(arg, 0);
    let e = name_end(arg, i);
    if e == i {
        return None;
    }
    let j = skip_ws(arg, e);
    if arg.as_bytes().get(j) == Some(&b':') {
        Some(&arg[i..e])
    } else {
        None
    }
}

// ---------------------------------------------------------------- args

/// `(?:^|,)\s*(?:key)\s*:\s*"([^"]*)"` for any of `keys`: the first match.
fn named_string_arg(args: &str, keys: &[&str]) -> Option<String> {
    let bytes = args.as_bytes();
    let mut starts = vec![0usize];
    for (i, b) in bytes.iter().enumerate() {
        if *b == b',' {
            starts.push(i + 1);
        }
    }
    for start in starts {
        let k = skip_ws(args, start);
        for key in keys {
            if args[k..].starts_with(key) {
                let after = skip_ws(args, k + key.len());
                if bytes.get(after) == Some(&b':') {
                    let q = skip_ws(args, after + 1);
                    if bytes.get(q) == Some(&b'"') {
                        let rest = &args[q + 1..];
                        if let Some(end) = rest.find('"') {
                            return Some(rest[..end].to_string());
                        }
                    }
                }
            }
        }
    }
    None
}

fn first_positional_string(args: &str) -> Option<String> {
    let k = skip_ws(args, 0);
    if args.as_bytes().get(k) != Some(&b'"') {
        return None;
    }
    let rest = &args[k + 1..];
    rest.find('"').map(|end| rest[..end].to_string())
}

// ---------------------------------------------------------------- the pick

/// The destination a note prints at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pick {
    pub dest: String,
    pub region: Option<String>,
}

fn pick(dest: &str, region: Option<String>) -> Pick {
    Pick {
        dest: dest.to_string(),
        region,
    }
}

fn destination_for_channel(name: &str) -> Option<&'static str> {
    match name {
        "foot" | "רגל" => Some("foot"),
        "end" | "סוף" => Some("end"),
        "section" | "סוף_מדור" => Some("section"),
        "side" | "צד" => Some("side"),
        "file" | "קובץ" => Some("file"),
        _ => None,
    }
}

fn is_command(command: &str, he: &str, en: &str) -> bool {
    command == he || command == en
}

/// Where a note written as `command` with argument text `args` prints.
///
/// The one implementation of `channels.pickFor`, which the editor used to
/// answer with its own regular expressions over the same list.
pub fn pick_for(command: &str, args: &str) -> Pick {
    if let Some(region) = named_string_arg(args, &["אזור", "region"]) {
        return pick("region", Some(region));
    }
    if let Some(named) = named_string_arg(args, &["ערוץ", "channel"]) {
        if let Some(dest) = destination_for_channel(&named) {
            return pick(dest, None);
        }
        return pick("region", Some(named));
    }
    if is_command(command, "הערה_זרם", "stream_note") {
        if let Some(first) = first_positional_string(args) {
            return pick("region", Some(first));
        }
    }
    if is_command(command, "הערתסיום", "endnote") {
        return pick("end", None);
    }
    if is_command(command, "הערת_גיליון", "sidenote")
        || is_command(command, "הערת_ימין", "noteright")
        || is_command(command, "העת_שמאל", "noteleft")
        || is_command(command, "הערת_שמאל", "noteleft")
    {
        return pick("side", None);
    }
    for (he, en) in [
        ("מדור_א", "band1"),
        ("מדור_ב", "band2"),
        ("מדור_ג", "band3"),
        ("מדור_ד", "band4"),
        ("מדור_ה", "band5"),
        ("מדור_ו", "band6"),
        ("מדור_ז", "band7"),
        ("מדור_בדרגה", "band"),
    ] {
        if is_command(command, he, en) {
            return pick("end", None);
        }
    }
    pick("foot", None)
}

/// Read a note's own argument list at `from` (a UTF-16 offset) and answer its
/// destination. The note's command is passed as the index names it.
pub fn note_destination(text: &str, from16: usize, command: &str) -> Pick {
    let from = utf16_to_byte(text, from16).unwrap_or(text.len());
    let facts = scan_bytes(text, false);
    let closes: HashMap<usize, usize> = facts.closes.iter().copied().collect();
    let mut args = "";
    for h in &facts.heads {
        if h.from != from {
            continue;
        }
        let at = skip_space_tab(text, h.name_to);
        if text.as_bytes().get(at) == Some(&b'(') {
            if let Some(&close) = closes.get(&at) {
                args = &text[at + 1..close];
            }
        }
        break;
    }
    pick_for(command, args)
}

// ---------------------------------------------------------------- deferred scan

const REF_NAMES: &[&str] = &["הערה_בשם", "note_named"];
const DEF_NAMES: &[&str] = &["גוף_הערה", "note_body"];
const REGION_NAMES: &[&str] = &["גופי_הערות", "note_bodies"];

fn lang_of(name: &str) -> &'static str {
    match name.chars().next() {
        Some(c) if c.is_ascii_alphabetic() => "en",
        _ => "he",
    }
}

fn unquote(raw: &str) -> String {
    let s = raw.trim();
    if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') {
        return s[1..s.len() - 1].to_string();
    }
    if s.len() >= 2 && s.starts_with('[') && s.ends_with(']') {
        return s[1..s.len() - 1].trim().to_string();
    }
    s.to_string()
}

fn ignored_ranges(text: &str, facts: &Facts) -> HashMap<usize, usize> {
    let mut ignored = HashMap::new();
    for r in &facts.comments {
        ignored.insert(r.from, r.to);
    }
    for r in &facts.raws {
        ignored.insert(r.from, r.to);
    }
    for r in &facts.strings {
        ignored.insert(r.from.saturating_sub(1), (r.to + 1).min(text.len()));
    }
    ignored
}

fn split_args_raw(text: &str, facts: &Facts, from: usize, to: usize) -> Vec<(usize, usize)> {
    let ignored = ignored_ranges(text, facts);
    let closes: HashMap<usize, usize> = facts.closes.iter().copied().collect();
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut start = from;
    let mut depth: usize = 0;
    let mut i = from;
    while i < to {
        if let Some(&end) = ignored.get(&i) {
            i = end.min(to);
            continue;
        }
        if let Some(&close) = closes.get(&i) {
            if close < to {
                i = close + 1;
                continue;
            }
        }
        match bytes.get(i) {
            Some(b'[' | b'(' | b'{') => depth += 1,
            Some(b']' | b')' | b'}') => depth = depth.saturating_sub(1),
            Some(b',') if depth == 0 => {
                out.push((start, i));
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    out.push((start, to));
    out
}

struct Ref {
    name: String,
    from: usize,
    kind: Option<String>,
    lang: &'static str,
}

struct Def {
    name: String,
    from: usize,
    to: usize,
}

struct Deferred {
    refs: Vec<Ref>,
    defs: Vec<Def>,
    region: Option<(usize, usize, usize, usize)>,
}

fn deferred_of(text: &str) -> Deferred {
    let facts = scan_bytes(text, false);
    let closes: HashMap<usize, usize> = facts.closes.iter().copied().collect();
    let mut refs = Vec::new();
    let mut defs = Vec::new();
    let mut region = None;

    for h in &facts.heads {
        let name = &text[h.name_from..h.name_to];
        if !REF_NAMES.contains(&name) {
            continue;
        }
        let open = skip_space_tab(text, h.name_to);
        let ch = text.as_bytes().get(open).copied();
        let Some(&close) = closes.get(&open) else {
            continue;
        };
        let inner = &text[open + 1..close];
        if ch == Some(b'[') {
            refs.push(Ref {
                name: unquote(inner),
                from: h.from,
                kind: None,
                lang: lang_of(name),
            });
            continue;
        }
        if ch != Some(b'(') {
            continue;
        }
        let inner_facts = scan_bytes(inner, false);
        let mut name_arg: Option<String> = None;
        let mut kind: Option<String> = None;
        for (ga, gb) in split_args_raw(inner, &inner_facts, 0, inner.len()) {
            let a = &inner[ga..gb];
            if a.trim().is_empty() {
                continue;
            }
            match arg_name(a) {
                Some("סוג") | Some("kind") => {
                    if let Some(colon) = a.find(':') {
                        kind = Some(a[colon + 1..].trim().to_string());
                    }
                }
                Some("שם") | Some("name") => {
                    if let Some(colon) = a.find(':') {
                        name_arg = Some(a[colon + 1..].to_string());
                    }
                }
                None if name_arg.is_none() => {
                    name_arg = Some(a.to_string());
                }
                _ => {}
            }
        }
        let Some(raw_name) = name_arg else {
            continue;
        };
        refs.push(Ref {
            name: unquote(raw_name.trim()),
            from: h.from,
            kind,
            lang: lang_of(name),
        });
    }

    for h in &facts.heads {
        let name = &text[h.name_from..h.name_to];
        if !DEF_NAMES.contains(&name) {
            continue;
        }
        let open = skip_space_tab(text, h.name_to);
        let ch = text.as_bytes().get(open).copied();
        if ch != Some(b'(') && ch != Some(b'[') {
            continue;
        }
        let Some(&close) = closes.get(&open) else {
            continue;
        };
        let body_open = skip_space_tab(text, close + 1);
        if text.as_bytes().get(body_open) != Some(&b'[') {
            continue;
        }
        let Some(&body_close) = closes.get(&body_open) else {
            continue;
        };
        let raw = &text[open + 1..close];
        defs.push(Def {
            name: unquote(raw.trim()),
            from: h.from,
            to: body_close + 1,
        });
    }

    let regions: Vec<&ksav_lex::Head> = facts
        .heads
        .iter()
        .filter(|h| REGION_NAMES.contains(&&text[h.name_from..h.name_to]))
        .collect();
    if let Some(h) = regions.last() {
        let open = skip_space_tab(text, h.name_to);
        if text.as_bytes().get(open) == Some(&b'[') {
            if let Some(&close) = closes.get(&open) {
                region = Some((h.from, close + 1, open + 1, close));
            }
        }
    }
    Deferred { refs, defs, region }
}

fn kind_of_ref(r: &Ref) -> &str {
    r.kind
        .as_deref()
        .unwrap_or_else(|| if r.lang == "en" { "fnote" } else { "הערה" })
}

fn marker_of(parts: &Deferred, name: &str) -> Option<usize> {
    parts.refs.iter().find(|r| r.name == name).map(|r| r.from)
}

fn neighbours<'a>(
    parts: &'a Deferred,
    defs: &'a [Def],
    name: Option<&str>,
    grouped: bool,
) -> (Option<&'a Def>, Option<&'a Def>) {
    let last = defs.last();
    let Some(name) = name else {
        return (last, None);
    };
    let Some(mine) = marker_of(parts, name) else {
        return (last, None);
    };
    let mut ranks: HashMap<&str, usize> = HashMap::new();
    if grouped {
        for r in &parts.refs {
            let k = kind_of_ref(r);
            if !ranks.contains_key(k) {
                let next = ranks.len();
                ranks.insert(k, next);
            }
        }
    }
    let rank = |n: &str| -> usize {
        if !grouped {
            return 0;
        }
        parts
            .refs
            .iter()
            .find(|r| r.name == n)
            .and_then(|r| ranks.get(kind_of_ref(r)).copied())
            .unwrap_or(usize::MAX)
    };
    let my_rank = rank(name);
    let mut after: Option<&Def> = None;
    let mut before: Option<&Def> = None;
    for d in defs {
        if d.name == name {
            continue;
        }
        let earlier = if !grouped {
            marker_of(parts, &d.name).unwrap_or(usize::MAX) < mine
        } else {
            let r = rank(&d.name);
            r < my_rank || (r == my_rank && marker_of(parts, &d.name).unwrap_or(usize::MAX) < mine)
        };
        if earlier {
            after = Some(d);
        } else if before.is_none() {
            before = Some(d);
        }
    }
    (after, before)
}

/// A heading row as the engine's `headingedit headings` reports it.
#[derive(Debug, Clone, Copy)]
pub struct Heading {
    pub from: usize,
    pub to: usize,
    pub section_end: usize,
}

/// Where a newly filed body goes, and the text with it in.
#[derive(Debug, Clone)]
pub struct Filed {
    pub text: String,
    pub at: usize,
    pub insert_at: Option<usize>,
    pub definition_from: Option<usize>,
    pub errand: Option<(String, String)>,
}

fn section_at(headings: &[Heading], near: usize) -> Option<Heading> {
    let mut found = None;
    for &h in headings {
        if h.from > near {
            break;
        }
        found = Some(h);
    }
    found
}

/// Does this document already include `name` — `#כלול("name")` alone on a line.
fn includes(text: &str, name: &str) -> bool {
    let facts = scan_bytes(text, false);
    let closes: HashMap<usize, usize> = facts.closes.iter().copied().collect();
    for h in &facts.heads {
        let head = &text[h.name_from..h.name_to];
        if head != "כלול" && head != "include_part" {
            continue;
        }
        let at = skip_space_tab(text, h.name_to);
        let mut args: Option<(usize, usize)> = None;
        let mut to = h.name_to;
        if text.as_bytes().get(at) == Some(&b'(') {
            if let Some(&close) = closes.get(&at) {
                args = Some((at + 1, close));
                to = close + 1;
                let after = skip_space_tab(text, close + 1);
                if text.as_bytes().get(after) == Some(&b'[') {
                    if let Some(&body_close) = closes.get(&after) {
                        to = body_close + 1;
                    }
                }
            }
        }
        let Some((af, ato)) = args else {
            continue;
        };
        let line_start = text[..h.from].rfind('\n').map_or(0, |i| i + 1);
        let nl = text[to..].find('\n').map_or(text.len(), |i| to + i);
        if !text[line_start..h.from].trim().is_empty() || !text[to..nl].trim().is_empty() {
            continue;
        }
        let str_hit = facts.strings.iter().find(|g| {
            g.from > af
                && g.to < ato
                && text.as_bytes().get(g.from.wrapping_sub(1)) == Some(&b'"')
                && text.as_bytes().get(g.to) == Some(&b'"')
                && text[af..g.from - 1].trim().is_empty()
                && text[g.to + 1..ato].trim().is_empty()
        });
        if let Some(g) = str_hit {
            if text[g.from..g.to].trim() == name {
                return true;
            }
        }
    }
    false
}

fn include_line(name: &str, lang: &str) -> String {
    let cmd = if lang == "en" {
        "include_part"
    } else {
        "כלול"
    };
    format!("#{cmd}(\"{name}\")")
}

#[allow(clippy::too_many_arguments)]
fn file_in_section(
    text: &str,
    entry: &str,
    name: Option<&str>,
    grouped: bool,
    near: usize,
    parts: &Deferred,
    headings: &[Heading],
) -> Option<Filed> {
    let h = section_at(headings, near)?;
    let to = h.section_end;
    let defs: Vec<Def> = parts
        .defs
        .iter()
        .filter(|d| d.from >= h.from && d.to <= to)
        .map(|d| Def {
            name: d.name.clone(),
            from: d.from,
            to: d.to,
        })
        .collect();
    let (after, before) = neighbours(parts, &defs, name, grouped);
    if let Some(a) = after {
        let at = a.to;
        let mut out = String::with_capacity(text.len() + entry.len() + 1);
        out.push_str(&text[..at]);
        out.push('\n');
        out.push_str(entry);
        out.push_str(&text[at..]);
        return Some(Filed {
            text: out,
            at: byte_to_utf16(text, at) + 1,
            insert_at: Some(byte_to_utf16(text, at)),
            definition_from: Some(byte_to_utf16(text, at) + 1),
            errand: None,
        });
    }
    if let Some(b) = before {
        let at = text[..b.from].rfind('\n').map_or(0, |i| i + 1);
        let mut out = String::with_capacity(text.len() + entry.len() + 1);
        out.push_str(&text[..at]);
        out.push_str(entry);
        out.push('\n');
        out.push_str(&text[at..]);
        let at16 = byte_to_utf16(text, at);
        return Some(Filed {
            text: out,
            at: at16,
            insert_at: Some(at16),
            definition_from: Some(at16),
            errand: None,
        });
    }
    let end_bound = to.min(text.len());
    if h.from > end_bound {
        return None;
    }
    let slice = &text[h.from..end_bound];
    let trimmed_len = js_trim_end(slice).len();
    let end = h.from + trimmed_len;
    let insert = format!("\n\n{entry}");
    let mut out = String::with_capacity(text.len() + insert.len());
    out.push_str(&text[..end]);
    out.push_str(&insert);
    out.push_str(&text[end..]);
    let end16 = byte_to_utf16(text, end);
    Some(Filed {
        text: out,
        at: end16 + 2,
        insert_at: Some(end16),
        definition_from: Some(end16 + 2),
        errand: None,
    })
}

/// Where a new deferred body goes, and the text with it in.
#[allow(clippy::too_many_arguments)]
pub fn file_body(
    text: &str,
    entry: &str,
    name: Option<&str>,
    grouped: bool,
    home: &str,
    near16: i64,
    companion: &str,
    headings: &[Heading],
) -> Filed {
    let near = if near16 < 0 {
        None
    } else {
        utf16_to_byte(text, near16 as usize)
    };
    if home == "companion" {
        let head = entry
            .trim_start()
            .strip_prefix('#')
            .unwrap_or(entry.trim_start());
        let end = head
            .char_indices()
            .find(|(_, c)| !(is_name_start(*c) || c.is_ascii_digit()))
            .map_or(head.len(), |(i, _)| i);
        let lang = lang_of(&head[..end]);
        let with_include = if includes(text, companion) {
            text.to_string()
        } else {
            format!(
                "{}\n\n{}\n",
                js_trim_end(text),
                include_line(companion, lang)
            )
        };
        let at16 = match near {
            Some(b) => byte_to_utf16(text, b),
            None => byte_to_utf16(&with_include, with_include.len()),
        };
        return Filed {
            text: with_include,
            at: at16,
            insert_at: None,
            definition_from: None,
            errand: Some((companion.to_string(), entry.to_string())),
        };
    }
    let parts = deferred_of(text);
    if home == "section" {
        let byte_heads: Vec<Heading> = headings
            .iter()
            .map(|h| Heading {
                from: utf16_to_byte(text, h.from).unwrap_or(text.len()),
                to: utf16_to_byte(text, h.to).unwrap_or(text.len()),
                section_end: utf16_to_byte(text, h.section_end).unwrap_or(text.len()),
            })
            .collect();
        if let Some(b) = near {
            if let Some(filed) = file_in_section(text, entry, name, grouped, b, &parts, &byte_heads)
            {
                return filed;
            }
        }
    }
    let defs: Vec<Def> = parts
        .defs
        .iter()
        .map(|d| Def {
            name: d.name.clone(),
            from: d.from,
            to: d.to,
        })
        .collect();
    let (after, before) = neighbours(&parts, &defs, name, grouped);
    if let Some(a) = after {
        let at = a.to;
        let mut out = String::with_capacity(text.len() + entry.len() + 1);
        out.push_str(&text[..at]);
        out.push('\n');
        out.push_str(entry);
        out.push_str(&text[at..]);
        return Filed {
            text: out,
            at: byte_to_utf16(text, at) + 1,
            insert_at: Some(byte_to_utf16(text, at)),
            definition_from: Some(byte_to_utf16(text, at) + 1),
            errand: None,
        };
    }
    if let Some(b) = before {
        let at = text[..b.from].rfind('\n').map_or(0, |i| i + 1);
        let mut out = String::with_capacity(text.len() + entry.len() + 1);
        out.push_str(&text[..at]);
        out.push_str(entry);
        out.push('\n');
        out.push_str(&text[at..]);
        let at16 = byte_to_utf16(text, at);
        return Filed {
            text: out,
            at: at16,
            insert_at: Some(at16),
            definition_from: Some(at16),
            errand: None,
        };
    }
    if let Some((_, _, inner_from, inner_to)) = parts.region {
        let pad = if text[inner_from..inner_to].trim().is_empty() {
            "\n"
        } else {
            ""
        };
        let at = inner_to;
        let insert = format!("{pad}{entry}\n");
        let mut out = String::with_capacity(text.len() + insert.len());
        out.push_str(&text[..at]);
        out.push_str(&insert);
        out.push_str(&text[at..]);
        let at16 = byte_to_utf16(text, at) + pad.len();
        return Filed {
            text: out,
            at: at16,
            insert_at: Some(byte_to_utf16(text, at)),
            definition_from: Some(at16),
            errand: None,
        };
    }
    if let Some(last) = parts.defs.last() {
        let at = last.to;
        let mut out = String::with_capacity(text.len() + entry.len() + 1);
        out.push_str(&text[..at]);
        out.push('\n');
        out.push_str(entry);
        out.push_str(&text[at..]);
        return Filed {
            text: out,
            at: byte_to_utf16(text, at) + 1,
            insert_at: Some(byte_to_utf16(text, at)),
            definition_from: Some(byte_to_utf16(text, at) + 1),
            errand: None,
        };
    }
    let trimmed = js_trim_end(text);
    let mut out = String::with_capacity(trimmed.len() + entry.len() + 4);
    out.push_str(trimmed);
    out.push_str("\n\n");
    out.push_str(entry);
    out.push('\n');
    let at16 = byte_to_utf16(text, trimmed.len()) + 2;
    Filed {
        text: out,
        at: at16,
        insert_at: Some(byte_to_utf16(text, trimmed.len())),
        definition_from: Some(at16),
        errand: None,
    }
}
