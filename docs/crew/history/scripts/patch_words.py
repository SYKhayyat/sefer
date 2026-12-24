p = '~/.cache/ksav-crew/w-scan/ksav/lex/src/lib.rs'
s = open(p).read()
anchor = "/// One lexical pass. `recover` is the only difference"
helper = '''/// Convert a [`Facts`] from UTF-16 offsets back to UTF-8 byte offsets.
///
/// `scan_pass` records UTF-16 positions (the service wire's and the editor's
/// coordinate); the engine's `words` service slices the text by byte, and used
/// to read byte offsets straight from the scan. This restores that reading
/// without slowing the scan itself (#443).
pub fn to_byte_offsets(text: &str, facts: &mut Facts) {
    if text.is_ascii() {
        return;
    }
    let units = text.encode_utf16().count();
    let mut map = vec![0u32; units + 1];
    let mut byte = 0usize;
    let mut utf16 = 0usize;
    for c in text.chars() {
        let width = c.len_utf16();
        for slot in &mut map[utf16..utf16 + width] {
            *slot = byte as u32;
        }
        byte += c.len_utf8();
        utf16 += width;
    }
    map[units] = byte as u32;
    let convert = |value: &mut usize| *value = map[*value] as usize;
    for range in facts
        .comments
        .iter_mut()
        .chain(&mut facts.raws)
        .chain(&mut facts.strings)
        .chain(&mut facts.content_groups)
    {
        convert(&mut range.from);
        convert(&mut range.to);
    }
    for (open, close) in &mut facts.closes {
        convert(open);
        convert(close);
    }
    for head in &mut facts.heads {
        convert(&mut head.from);
        convert(&mut head.name_from);
        convert(&mut head.name_to);
    }
    for frame in &mut facts.frames {
        convert(&mut frame.open);
        convert(&mut frame.close);
    }
    for delimiter in &mut facts.delims {
        convert(&mut delimiter.pos);
    }
}

'''
assert anchor in s
s = s.replace(anchor, helper + anchor, 1)
open(p, 'w').write(s)

p = '~/.cache/ksav-crew/w-scan/ksav/engine/src/scan.rs'
s = open(p).read()
s = s.replace('''    context_name, delimiter_char, scan_pass, Context, Delimiter, Facts, Frame, Head, Range,''',
              '''    context_name, delimiter_char, scan_pass, to_byte_offsets, Context, Delimiter, Facts, Frame,
    Head, Range,''')
open(p, 'w').write(s)

p = '~/.cache/ksav-crew/w-scan/ksav/engine/src/words.rs'
s = open(p).read()
s = s.replace("use crate::scan::{scan_pass, Facts};", "use crate::scan::{scan_pass, to_byte_offsets, Facts};")
old = '''    let mut strict = scan_pass(text, false);
    // As `spans.ts::scanUncached`: the comments a scan carries are the recovery
    // pass's when the strict pass says the document is unbalanced.
    let comments = if strict.needs_recovery {
        scan_pass(text, true).comments
    } else {
        std::mem::take(&mut strict.comments)
    };'''
new = '''    let mut strict = scan_pass(text, false);
    // As `spans.ts::scanUncached`: the comments a scan carries are the recovery
    // pass's when the strict pass says the document is unbalanced.
    let mut recovery = strict.needs_recovery.then(|| scan_pass(text, true));
    to_byte_offsets(text, &mut strict);
    if let Some(rec) = recovery.as_mut() {
        to_byte_offsets(text, rec);
    }
    let comments = match recovery {
        Some(rec) => rec.comments,
        None => std::mem::take(&mut strict.comments),
    };'''
assert old in s
s = s.replace(old, new)
old = '''        let mut strict = scan_pass(text, false);
        let comments = if strict.needs_recovery {
            scan_pass(text, true).comments
        } else {
            std::mem::take(&mut strict.comments)
        };'''
new = '''        let mut strict = scan_pass(text, false);
        let mut recovery = strict.needs_recovery.then(|| scan_pass(text, true));
        to_byte_offsets(text, &mut strict);
        if let Some(rec) = recovery.as_mut() {
            to_byte_offsets(text, rec);
        }
        let comments = match recovery {
            Some(rec) => rec.comments,
            None => std::mem::take(&mut strict.comments),
        };'''
assert old in s
s = s.replace(old, new)
open(p, 'w').write(s)
print("ok")
