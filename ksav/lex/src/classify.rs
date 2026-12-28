//! The markup classification that used to live in `app/src/spans.ts`.
//!
//! The lexer answers *where* the facts are; this answers what a call is: its
//! role in the document (heading, list, item, table, cell), the level and kind
//! the command table gives it, a table's columns and track widths, which cells
//! belong to it, and the call tree the surfaces read. Every rule here is a
//! move of the TypeScript implementation, not a new opinion: the tables and the
//! argument splitting are the same ones, in the same order (#443).

use std::collections::HashMap;

use crate::{Context, Facts};

/// What a call is, as far as the surfaces are concerned.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Other,
    Heading,
    List,
    Item,
    Table,
    Cell,
}

impl Role {
    pub fn code(self) -> u8 {
        match self {
            Role::Other => 0,
            Role::Heading => 1,
            Role::List => 2,
            Role::Item => 3,
            Role::Table => 4,
            Role::Cell => 5,
        }
    }
}

/// How a list numbers itself.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ListKind {
    Bullets,
    Numbered,
    Hebrew,
}

impl ListKind {
    pub fn code(self) -> u8 {
        match self {
            ListKind::Bullets => 1,
            ListKind::Numbered => 2,
            ListKind::Hebrew => 3,
        }
    }
}

/// A range inside a pair of delimiters — the text, not the brackets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Group {
    pub from: usize,
    pub to: usize,
}

/// One call, with everything the view's `Node` carries.
#[derive(Clone, Debug)]
pub struct NodeFacts {
    pub from: usize,
    pub to: usize,
    pub name: String,
    pub hash: bool,
    pub name_from: usize,
    pub name_to: usize,
    pub args: Option<Group>,
    pub bodies: Vec<Group>,
    pub ctx: Context,
    pub depth: usize,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub role: Role,
    pub level: Option<u32>,
    pub level_fixed: Option<bool>,
    pub title_groups: Option<Vec<Group>>,
    pub list_kind: Option<ListKind>,
    pub cols: Option<u32>,
    pub widths: Option<Vec<String>>,
    pub cols_arg: Option<Group>,
    pub cells: Option<Vec<usize>>,
    pub options: Option<Vec<String>>,
    pub header: Option<bool>,
    pub span: Option<u32>,
}

/** JavaScript's `\s`: what `trim`, `\s*` and `trimStart` read. */
#[inline]
fn is_js_space(u: u16) -> bool {
    matches!(
        u,
        0x0009
            | 0x000a
            | 0x000b
            | 0x000c
            | 0x000d
            | 0x0020
            | 0x00a0
            | 0x1680
            | 0x2028
            | 0x2029
            | 0x202f
            | 0x205f
            | 0x3000
            | 0xfeff
    ) || (0x2000..=0x200a).contains(&u)
}

fn skip_space_tab(units: &[u16], mut i: usize) -> usize {
    let n = units.len();
    while i < n && (units[i] == 0x20 || units[i] == 0x09) {
        i += 1;
    }
    i
}

fn trim_range(units: &[u16], from: usize, to: usize) -> Group {
    let mut a = from;
    let mut b = to;
    while a < b && is_js_space(units[a]) {
        a += 1;
    }
    while b > a && is_js_space(units[b - 1]) {
        b -= 1;
    }
    Group { from: a, to: b }
}

fn slice_string(units: &[u16], from: usize, to: usize) -> String {
    String::from_utf16_lossy(&units[from..to])
}

fn starts_with(units: &[u16], at: usize, needle: &str) -> bool {
    let mut i = at;
    for ch in needle.encode_utf16() {
        if units.get(i) != Some(&ch) {
            return false;
        }
        i += 1;
    }
    true
}

fn skip_js_space(units: &[u16], mut at: usize) -> usize {
    while at < units.len() && is_js_space(units[at]) {
        at += 1;
    }
    at
}

/// The end of a `(?:^|,)` boundary at `at`: true at the start or on a comma.
#[inline]
fn boundary(units: &[u16], at: usize) -> bool {
    at == 0 || units[at] == b',' as u16
}

/// One past a `(?:^|,)\s*(?:a|b)\s*:\s*` match beginning at `at`, if there is one.
fn named_arg_head(units: &[u16], at: usize, names: &[&str]) -> Option<usize> {
    if !boundary(units, at) {
        return None;
    }
    let mut i = at + usize::from(units.get(at) == Some(&(b',' as u16)));
    i = skip_js_space(units, i);
    let mut matched = false;
    for name in names {
        if starts_with(units, i, name) {
            i += name.encode_utf16().count();
            matched = true;
            break;
        }
    }
    if !matched {
        return None;
    }
    i = skip_js_space(units, i);
    if units.get(i) != Some(&(b':' as u16)) {
        return None;
    }
    i += 1;
    Some(skip_js_space(units, i))
}

/// `(?:^|,)\s*(?:רמה|level)\s*:\s*(\d+)` on the argument slice.
fn level_arg(units: &[u16], from: usize, to: usize) -> Option<u32> {
    let slice = &units[from..to];
    for at in 0..slice.len() {
        if !boundary(slice, at) {
            continue;
        }
        let Some(mut i) = named_arg_head(slice, at, &["רמה", "level"]) else {
            continue;
        };
        let start = i;
        while i < slice.len() && (slice[i] as u32) >= 0x30 && (slice[i] as u32) <= 0x39 {
            i += 1;
        }
        if i > start {
            let digits: String = String::from_utf16_lossy(&slice[start..i]);
            if let Ok(value) = digits.parse::<i64>() {
                return Some(value.max(1) as u32);
            }
        }
    }
    None
}

/// `(?:^|,)\s*(?:עמודות|columns)\s*:\s*` result: match start and one past its end.
fn cols_arg_head(units: &[u16], from: usize, to: usize) -> Option<(usize, usize)> {
    let slice = &units[from..to];
    for at in 0..slice.len() {
        if !boundary(slice, at) {
            continue;
        }
        if let Some(end) = named_arg_head(slice, at, &["עמודות", "columns"]) {
            return Some((from + at, from + end));
        }
    }
    None
}

const CELL_NAMES: &[&str] = &["כותרת_תא", "headcell", "colspan_", "מיזוג", "cell", "תא"];

/// `^(?:כותרת_תא|headcell|colspan_|מיזוג|cell|תא)\s*[([]`
fn is_cell_arg(text: &str) -> bool {
    let units: Vec<u16> = text.encode_utf16().collect();
    let trimmed = trim_range(&units, 0, units.len());
    let s = &units[trimmed.from..trimmed.to];
    for name in CELL_NAMES {
        if starts_with(s, 0, name) {
            let mut i = skip_js_space(s, name.encode_utf16().count());
            while i < s.len() && is_js_space(s[i]) {
                i += 1;
            }
            if s.get(i) == Some(&(b'(' as u16)) || s.get(i) == Some(&(b'[' as u16)) {
                return true;
            }
        }
    }
    false
}

/// `^(?:עמודות|columns)\s*:`
fn is_cols_head(text: &str) -> bool {
    let units: Vec<u16> = text.encode_utf16().collect();
    let trimmed = trim_range(&units, 0, units.len());
    let s = &units[trimmed.from..trimmed.to];
    for name in ["עמודות", "columns"] {
        if starts_with(s, 0, name) {
            let i = skip_js_space(s, name.encode_utf16().count());
            if s.get(i) == Some(&(b':' as u16)) {
                return true;
            }
        }
    }
    false
}

fn is_merge_args(text: &str) -> Option<u32> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let mut i = skip_js_space(&units, 0);
    let start = i;
    while i < units.len() && (units[i] as u32) >= 0x30 && (units[i] as u32) <= 0x39 {
        i += 1;
    }
    if i == start {
        return None;
    }
    let end = skip_js_space(&units, i);
    if end != units.len() {
        return None;
    }
    let digits: String = String::from_utf16_lossy(&units[start..i]);
    digits.parse::<i64>().ok().map(|v| v.max(1) as u32)
}

/** What a name is, decided once per distinct name. */
#[derive(Clone)]
struct Kind {
    role: Role,
    level: Option<u32>,
    level_fixed: Option<bool>,
    list_kind: Option<ListKind>,
    header: Option<bool>,
    merge: bool,
}

impl Kind {
    fn other() -> Self {
        Kind {
            role: Role::Other,
            level: None,
            level_fixed: None,
            list_kind: None,
            header: None,
            merge: false,
        }
    }
}

fn kind_of(name: &str) -> Kind {
    if matches!(name, "שער" | "title" | "תת_שער" | "subtitle") {
        return Kind::other();
    }
    if matches!(name, "סימן" | "siman") {
        return Kind {
            role: Role::Heading,
            level: Some(1),
            level_fixed: Some(true),
            list_kind: None,
            header: None,
            merge: false,
        };
    }
    let named = match name {
        "כותרת1" | "h1" => Some(1),
        "כותרת2" | "h2" => Some(2),
        "כותרת3" | "h3" => Some(3),
        "כותרת4" | "h4" => Some(4),
        "כותרת5" | "h5" => Some(5),
        "כותרת6" | "h6" => Some(6),
        _ => None,
    };
    if let Some(level) = named {
        return Kind {
            role: Role::Heading,
            level: Some(level),
            level_fixed: Some(false),
            list_kind: None,
            header: None,
            merge: false,
        };
    }
    if matches!(name, "כותרת" | "hlevel") {
        return Kind {
            role: Role::Heading,
            level: None,
            level_fixed: Some(false),
            list_kind: None,
            header: None,
            merge: false,
        };
    }
    let list = match name {
        "רשימה" | "bullets" => Some(ListKind::Bullets),
        "ממוספרת" | "numbered" => Some(ListKind::Numbered),
        "ממוספרת_עברית" | "henum" => Some(ListKind::Hebrew),
        _ => None,
    };
    if let Some(kind) = list {
        return Kind {
            role: Role::List,
            level: None,
            level_fixed: None,
            list_kind: Some(kind),
            header: None,
            merge: false,
        };
    }
    if matches!(name, "פריט" | "item") {
        return Kind {
            role: Role::Item,
            level: None,
            level_fixed: None,
            list_kind: None,
            header: None,
            merge: false,
        };
    }
    if matches!(name, "טבלה" | "mktable") {
        return Kind {
            role: Role::Table,
            level: None,
            level_fixed: None,
            list_kind: None,
            header: None,
            merge: false,
        };
    }
    let cell = match name {
        "תא" | "cell" => Some((false, false)),
        "כותרת_תא" | "headcell" => Some((true, false)),
        "מיזוג" | "colspan_" => Some((false, true)),
        _ => None,
    };
    if let Some((header, merge)) = cell {
        return Kind {
            role: Role::Cell,
            level: None,
            level_fixed: None,
            list_kind: None,
            header: Some(header),
            merge,
        };
    }
    Kind::other()
}

fn argument_facts(facts: &Facts, length: usize) -> HashMap<usize, usize> {
    let mut ignored = HashMap::new();
    for g in &facts.comments {
        ignored.insert(g.from, g.to);
    }
    for g in &facts.raws {
        ignored.insert(g.from, g.to);
    }
    for g in &facts.strings {
        ignored.insert(g.from.saturating_sub(1), (g.to + 1).min(length));
    }
    ignored
}

fn split_args_from_facts(
    units: &[u16],
    from: usize,
    to: usize,
    close_of: &[u32],
    ignored: &HashMap<usize, usize>,
) -> Vec<Group> {
    let mut out: Vec<Group> = Vec::new();
    let mut depth = 0usize;
    let mut start = from;
    let mut i = from;
    while i < to {
        if let Some(&end) = ignored.get(&i) {
            let stop = end.min(to);
            i = stop.max(i + 1);
            continue;
        }
        let close = close_of.get(i).copied().unwrap_or(0);
        if close != 0 && (close as usize) - 1 < to {
            i = close as usize;
            continue;
        }
        let c = units.get(i).copied().unwrap_or(0);
        if c == b'[' as u16 || c == b'(' as u16 || c == b'{' as u16 {
            depth += 1;
        } else if c == b']' as u16 || c == b')' as u16 || c == b'}' as u16 {
            depth = depth.saturating_sub(1);
        } else if depth == 0 && c == b',' as u16 {
            out.push(Group { from: start, to: i });
            start = i + 1;
        }
        i += 1;
    }
    out.push(Group { from: start, to });
    out.retain(|g| {
        let t = trim_range(units, g.from, g.to);
        t.from < t.to
    });
    out
}

fn classify(
    units: &[u16],
    node: &mut NodeFacts,
    close_of: &[u32],
    ignored: &HashMap<usize, usize>,
) {
    let kind = kind_of(&node.name);
    if kind.role == Role::Other {
        return;
    }
    if kind.role == Role::Heading && kind.level.is_some() && kind.level_fixed == Some(true) {
        node.role = Role::Heading;
        node.level = kind.level;
        node.level_fixed = Some(true);
        let mut titles: Vec<Group> = Vec::new();
        if let Some(args) = node.args {
            let parts = split_args_from_facts(units, args.from, args.to, close_of, ignored);
            for g in parts {
                let t = trim_range(units, g.from, g.to);
                if units.get(t.from) == Some(&(b'[' as u16)) {
                    titles.push(Group {
                        from: t.from + 1,
                        to: t.to.saturating_sub(1),
                    });
                }
            }
        }
        if titles.is_empty() && !node.bodies.is_empty() {
            titles = node.bodies.clone();
        }
        node.title_groups = Some(titles);
        return;
    }
    if kind.role == Role::Heading {
        node.role = Role::Heading;
        let level = if kind.level.is_none() {
            if let Some(args) = node.args {
                level_arg(units, args.from, args.to)
            } else {
                None
            }
        } else {
            kind.level
        };
        node.level = Some(level.unwrap_or(1));
        node.level_fixed = Some(false);
        node.title_groups = Some(node.bodies.iter().take(1).copied().collect());
        return;
    }
    if kind.role == Role::List {
        node.role = Role::List;
        node.list_kind = kind.list_kind;
        return;
    }
    if kind.role == Role::Item {
        node.role = Role::Item;
        return;
    }
    if kind.role == Role::Table {
        node.role = Role::Table;
        read_columns(units, node, close_of, ignored);
        return;
    }
    node.role = Role::Cell;
    node.header = Some(kind.header.unwrap_or(false));
    let mut span = 1u32;
    if kind.merge {
        if let Some(args) = node.args {
            if let Some(v) = is_merge_args(&slice_string(units, args.from, args.to)) {
                span = v;
            }
        }
    }
    node.span = Some(span);
}

fn read_columns(
    units: &[u16],
    node: &mut NodeFacts,
    close_of: &[u32],
    ignored: &HashMap<usize, usize>,
) {
    node.cols = Some(2);
    let Some(args) = node.args else {
        return;
    };
    let Some((match_start, value_at)) = cols_arg_head(units, args.from, args.to) else {
        return;
    };
    let match_end = value_at;
    let mut trim_start = match_start;
    while trim_start < match_end && is_js_space(units[trim_start]) {
        trim_start += 1;
    }
    node.cols_arg = Some(Group {
        from: trim_start,
        to: value_at,
    });
    if units.get(value_at) == Some(&(b'(' as u16)) {
        let shut = close_of.get(value_at).copied().unwrap_or(0) as usize;
        if shut == 0 {
            return;
        }
        let shut = shut - 1;
        let parts = split_args_from_facts(units, value_at + 1, shut, close_of, ignored);
        let widths: Vec<String> = parts
            .into_iter()
            .map(|g| {
                let t = trim_range(units, g.from, g.to);
                slice_string(units, t.from, t.to)
            })
            .filter(|s| !s.is_empty())
            .collect();
        if !widths.is_empty() {
            node.cols = Some(widths.len() as u32);
            node.widths = Some(widths);
        }
        return;
    }
    let slice = &units[value_at.min(units.len())..];
    let mut digits = 0usize;
    while digits < slice.len()
        && (slice[digits] as u32) >= 0x30
        && (slice[digits] as u32) <= 0x39
    {
        digits += 1;
    }
    if digits > 0 {
        let text = String::from_utf16_lossy(&slice[..digits]);
        if let Ok(v) = text.parse::<i64>() {
            node.cols = Some(v.max(1) as u32);
        }
    }
}

/// Classify every call of `text`, given the lexer's strict facts.
pub fn classify_nodes(text: &str, facts: &Facts) -> Vec<NodeFacts> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let length = units.len();
    let mut close_of = vec![0u32; length + 1];
    for &(open, close) in &facts.closes {
        if open <= length && close <= length {
            close_of[open] = (close + 1) as u32;
        }
    }
    let ignored = argument_facts(facts, length);
    let mut nodes: Vec<NodeFacts> = Vec::with_capacity(facts.heads.len());
    for head in &facts.heads {
        let mut at = skip_space_tab(&units, head.name_to);
        let mut args = None;
        if units.get(at) == Some(&(b'(' as u16)) {
            let close = close_of.get(at).copied().unwrap_or(0) as usize;
            if close != 0 {
                args = Some(Group {
                    from: at + 1,
                    to: close - 1,
                });
                at = skip_space_tab(&units, close);
            }
        }
        let mut bodies: Vec<Group> = Vec::new();
        while units.get(at) == Some(&(b'[' as u16)) {
            let close = close_of.get(at).copied().unwrap_or(0) as usize;
            if close == 0 {
                break;
            }
            bodies.push(Group {
                from: at + 1,
                to: close - 1,
            });
            at = skip_space_tab(&units, close);
        }
        let to = if let Some(last) = bodies.last() {
            last.to + 1
        } else if let Some(a) = args {
            a.to + 1
        } else {
            head.name_to
        };
        let mut node = NodeFacts {
            from: head.from,
            to,
            name: slice_string(&units, head.name_from, head.name_to),
            hash: head.hash,
            name_from: head.name_from,
            name_to: head.name_to,
            args,
            bodies,
            ctx: head.ctx,
            depth: 0,
            parent: None,
            children: Vec::new(),
            role: Role::Other,
            level: None,
            level_fixed: None,
            title_groups: None,
            list_kind: None,
            cols: None,
            widths: None,
            cols_arg: None,
            cells: None,
            options: None,
            header: None,
            span: None,
        };
        classify(&units, &mut node, &close_of, &ignored);
        nodes.push(node);
    }

    // Containment, from the flat list. Heads are already in document order.
    let mut open: Vec<usize> = Vec::new();
    for i in 0..nodes.len() {
        let from = nodes[i].from;
        while let Some(&last) = open.last() {
            if nodes[last].to <= from {
                open.pop();
            } else {
                break;
            }
        }
        let parent = open.last().copied();
        nodes[i].parent = parent;
        nodes[i].depth = parent.map_or(0, |p| nodes[p].depth + 1);
        if let Some(p) = parent {
            nodes[p].children.push(i);
        }
        open.push(i);
    }

    // A table's cells and non-cell arguments. Needs the containment tree.
    for i in 0..nodes.len() {
        if nodes[i].role != Role::Table || nodes[i].args.is_none() {
            continue;
        }
        let cells: Vec<usize> = nodes[i]
            .children
            .iter()
            .copied()
            .filter(|&c| nodes[c].role == Role::Cell)
            .collect();
        let args = nodes[i].args.expect("checked above");
        let parts = split_args_from_facts(&units, args.from, args.to, &close_of, &ignored);
        let options: Vec<String> = parts
            .into_iter()
            .map(|g| {
                let t = trim_range(&units, g.from, g.to);
                slice_string(&units, t.from, t.to)
            })
            .filter(|a| !is_cell_arg(a) && !is_cols_head(a))
            .collect();
        nodes[i].cells = Some(cells);
        nodes[i].options = Some(options);
    }
    nodes
}
