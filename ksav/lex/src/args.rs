//! Argument-list splitting with Typst's context rules, moved out of
//! `spans.ts::walkArgs` so the view no longer decides where an argument ends.
//!
//! This is the standalone walk a caller runs on a substring (`splitArgs`,
//! `splitArgsRaw`, `topLevelColon`), not the facts-based split the classifier
//! uses: it starts mid-document, keeps its own context stack, and reads the
//! same comments, strings and escapes as the lexer.

use crate::Context;

#[inline]
fn is_name_start(u: u16) -> bool {
    (b'A' as u16..=b'Z' as u16).contains(&u)
        || (b'a' as u16..=b'z' as u16).contains(&u)
        || (0x0590..=0x05ff).contains(&u)
        || u == b'_' as u16
}

#[inline]
fn is_name_ch(u: u16) -> bool {
    is_name_start(u) || (b'0' as u16..=b'9' as u16).contains(&u) || u == b'-' as u16
}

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

fn trimmed_empty(units: &[u16], from: usize, to: usize) -> bool {
    let mut a = from;
    let mut b = to;
    while a < b && is_js_space(units[a]) {
        a += 1;
    }
    while b > a && is_js_space(units[b - 1]) {
        b -= 1;
    }
    a == b
}

#[inline]
fn at(units: &[u16], i: isize) -> u16 {
    if i < 0 {
        return 0;
    }
    units.get(i as usize).copied().unwrap_or(0)
}

/// The command name and hash immediately before an opener, skipping complete
/// groups already written — `spans.ts::headBefore`, ported.
fn head_before(units: &[u16], i: usize, open_at: &[i32], base: usize) -> (bool, usize, usize) {
    let mut j = i as isize - 1;
    loop {
        if j < 0 {
            return (false, 0, 0);
        }
        let c = at(units, j);
        if c != b')' as u16 && c != b']' as u16 {
            break;
        }
        let index = j - base as isize;
        let open = if index < 0 {
            0
        } else {
            open_at.get(index as usize).copied().unwrap_or(0)
        };
        if open == 0 {
            return (false, 0, 0);
        }
        j = open as isize - 2;
    }
    if !is_name_ch(at(units, j)) {
        return (at(units, j) == b'#' as u16, 0, 0);
    }
    let end = j + 1;
    while j >= 0 && is_name_ch(at(units, j)) {
        j -= 1;
    }
    let start = j + 1;
    if !is_name_start(at(units, start)) {
        return (false, 0, 0);
    }
    let hash = j >= 0 && at(units, j) == b'#' as u16;
    (hash, start as usize, end as usize)
}

fn walk(units: &[u16], from: usize, to: usize, visit: &mut dyn FnMut(usize, u16) -> bool) -> bool {
    let mut depth = 0usize;
    let mut ctx = Context::Code;
    let mut stack: Vec<Context> = Vec::new();
    let size = to.saturating_sub(from) + 1;
    let mut open_at = vec![0i32; size];
    let mut opens: Vec<usize> = Vec::new();
    let mut i = from as isize;
    let end = to as isize;
    while i < end {
        let idx = i as usize;
        let c = at(units, i);
        let next = at(units, i + 1);
        if c == b'/' as u16 && (next == b'/' as u16 || next == b'*' as u16) {
            if next == b'/' as u16 && at(units, i - 1) != b':' as u16 {
                let mut nl = idx;
                while nl < units.len() && units[nl] != b'\n' as u16 {
                    nl += 1;
                }
                let stop = if nl >= units.len() || nl > to { to } else { nl };
                i = stop as isize - 1;
                i += 1;
                continue;
            }
            if next == b'*' as u16 {
                let mut end_at = units.len();
                let mut k = idx + 2;
                while k + 1 < units.len() {
                    if units[k] == b'*' as u16 && units[k + 1] == b'/' as u16 {
                        end_at = k + 2;
                        break;
                    }
                    k += 1;
                }
                let stop = if end_at >= units.len() || end_at > to {
                    to
                } else {
                    end_at
                };
                i = stop as isize - 1;
                i += 1;
                continue;
            }
        }
        if ctx == Context::Content && c == b'\\' as u16 {
            i += 2;
            continue;
        }
        if ctx == Context::Code && c == b'"' as u16 {
            let mut j = i + 1;
            while j < end && at(units, j) != b'"' as u16 {
                j += if at(units, j) == b'\\' as u16 { 2 } else { 1 };
            }
            i = j + 1;
            continue;
        }
        if c == b'(' as u16 || c == b'[' as u16 || c == b'{' as u16 {
            stack.push(ctx);
            let hash = head_before(units, idx, &open_at, from).0;
            ctx = if c == b'[' as u16 {
                Context::Content
            } else if ctx == Context::Code || hash {
                Context::Code
            } else {
                ctx
            };
            opens.push(idx);
            depth += 1;
        } else if c == b')' as u16 || c == b']' as u16 || c == b'}' as u16 {
            if depth > 0 {
                depth -= 1;
                ctx = stack.pop().unwrap_or(Context::Code);
                if let Some(open) = opens.pop() {
                    if idx >= from && idx - from < open_at.len() {
                        open_at[idx - from] = open as i32 + 1;
                    }
                }
            } else if visit(idx, c) {
                return true;
            }
        } else if depth == 0 && visit(idx, c) {
            return true;
        }
        i += 1;
    }
    false
}

/// `spans.ts::splitArgsRaw`: the argument list split at top-level commas,
/// empty segments kept.
pub fn split_args_raw(units: &[u16], from: usize, to: usize) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    let mut start = from;
    let limit = to.min(units.len());
    let from = from.min(limit);
    walk(units, from, limit, &mut |i, c| {
        if c != b',' as u16 {
            return false;
        }
        out.push((start, i));
        start = i + 1;
        false
    });
    out.push((start, limit));
    out
}

/// `spans.ts::splitArgs`: the split with segments that are only whitespace
/// dropped.
pub fn split_args(units: &[u16], from: usize, to: usize) -> Vec<(usize, usize)> {
    split_args_raw(units, from, to)
        .into_iter()
        .filter(|&(a, b)| !trimmed_empty(units, a, b))
        .collect()
}

/// `spans.ts::topLevelColon`: the index of the top-level `:`, or None.
pub fn top_level_colon(units: &[u16], from: usize, to: usize) -> Option<usize> {
    let mut found = None;
    let limit = to.min(units.len());
    let from = from.min(limit);
    walk(units, from, limit, &mut |i, c| {
        if c != b':' as u16 {
            return false;
        }
        found = Some(i);
        true
    });
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    #[test]
    fn commas_in_a_nested_body_or_string_do_not_split() {
        let text = u("#f(א, [ב, ג], \"ד,ה\")");
        let parts = split_args(&text, 3, 20);
        assert_eq!(parts.len(), 3);
    }

    #[test]
    fn a_parenthesis_in_a_body_is_prose() {
        let text = u("פריט[דברי (רש\"י) כאן], פריט[שני]");
        let parts = split_args(&text, 0, text.len());
        assert_eq!(parts.len(), 2);
    }

    #[test]
    fn a_top_level_colon_inside_a_group_is_not_seen() {
        let text = u("יישור: (left, right)");
        assert_eq!(top_level_colon(&text, 0, text.len()), Some(5));
    }
}
