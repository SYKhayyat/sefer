//! The engine's lexer (`ksav-lex`) as a small synchronous WebAssembly module.
//!
//! The editor loads this at startup and calls it on the main thread, so a
//! synchronous caller (`plainText`, `deferred.scan`, `scan`, ...) gets the
//! engine's own markup facts without a round trip. No wasm-bindgen: the
//! interface is a few C-ABI exports and the module has no imports.
//!
//! - `ksav_reserve(len) -> ptr`: room for `len` bytes of UTF-8 input text; the
//!   caller encodes straight into the module's own input buffer.
//! - `ksav_scan(len) -> out_len` (`-1` on invalid UTF-8): scans the first `len`
//!   bytes of that buffer into the static result buffer and answers its byte
//!   length.
//! - `ksav_result_ptr() -> ptr`: the result buffer, valid until the next scan.
//! - `ksav_classify(len) -> out_len`: classify supplied facts;
//! - `ksav_args(len, from, to, mode) -> out_len`: split an argument list;
//! - `ksav_is_name_start`, `ksav_is_name_ch`, `ksav_lang_en`,
//!   `ksav_name_end`, `ksav_name_start_before`: the name rule;
//! - `ksav_lex_abi() -> u32`: the ABI version (5).
//!
//! # Why binary and not the engine's JSON
//!
//! The engine's `scan` service answers JSON because it crosses a process and a
//! browser worker. Measured on the 634 KB sefer fixture, building that
//! `serde_json::Value` tree cost 527 ms of 552 ms native, and the 6 MB string
//! cost another 770 ms to `JSON.parse` in JS. The lexer itself is 25 ms. So
//! this module answers the same facts as aligned little-endian `u32` words the
//! editor reads through typed-array views straight into the `Scan` it was going
//! to build anyway (§431: the first ABI was a variable-length byte stream the
//! loader decoded into version-1 wire objects, validated, and copied again;
//! that bridge cost more than the lexer did).
//!
//! # The result layout (ABI 4)
//!
//! The result buffer is a `u32` array, so every section is 4-byte aligned and
//! the reader takes a typed-array view over it instead of decoding field by
//! field. All offsets in the header are **word** offsets from the buffer start.
//!
//! ## Header (32 words)
//!
//! | word | meaning |
//! |---|---|
//! | 0 | `text_length` (UTF-16 units) |
//! | 1, 2 | frame count, word offset |
//! | 3, 4 | closer count, word offset |
//! | 5, 6 | recovery-comment count, word offset |
//! | 7, 8 | strict-comment count, word offset |
//! | 9, 10 | raw count, word offset |
//! | 11, 12 | string count, word offset |
//! | 13, 14 | content-group count, word offset |
//! | 15, 16 | close-pair count, word offset |
//! | 17, 18 | head count, word offset |
//! | 19 | unique name count |
//! | 20 | word offset of the `name_count + 1` byte offsets into the name blob |
//! | 21 | name blob byte length |
//! | 22 | word offset of the name blob (UTF-8, padded to whole words) |
//! | 23 | lexer passes taken (1 balanced, 2 when the recovery pass ran) |
//! | 24, 25 | classified node count, word offset |
//! | 26, 27 | node group count, word offset |
//! | 28, 29 | cell reference count, word offset |
//! | 30, 31 | node value count, word offset |
//!
//! ## Sections
//!
//! - **frames**: stride 4 — `open`, `close`, `name` (an index into the name
//!   table), `flags` (bit 0: code context; 0 is content).
//! - **closers**: stride 1 — `position * 2 + (structural ? 1 : 0)`, from the
//!   recovery pass, ascending. The opener half of a delimiter list is the
//!   bracket frames themselves; the editor rebuilds `Delimiter[]` from both
//!   lazily, exactly as it did from the TypeScript lexer's packed closers
//!   (`ksav/app/src/delimits.ts`).
//! - **ranges** (comments, strictComments, raws, strings, contentGroups):
//!   stride 2 — `from`, `to`; bit 31 of `to` marks an unterminated comment/raw.
//! - **closes**: stride 2 — `open`, `close`.
//! - **heads**: stride 4 — `from`, `nameFrom`, `nameTo`, `flags` (bit 0: hash,
//!   bit 1: code context).
//! - **nodes**: stride 25 — `from`, `to`, `nameFrom`, `nameTo`, `meta` (bit 0
//!   hash, bit 1 code ctx, bits 4..7 role), `argsFrom+1`, `argsTo`,
//!   `bodiesStart`, `bodiesCount`, `titlesStart`, `titlesCount`, `cellsStart`,
//!   `cellsCount`, `optionsStart`, `optionsCount`, `widthsStart`, `widthsCount`,
//!   `cols+1`, `colsArgFrom+1`, `colsArgTo`, `level+1`, `flags2` (bit 0
//!   levelFixed, bits 1..2 list kind, bit 3 header), `span+1`, `depth`,
//!   `parent+1`.
//! - **groups**: stride 2 — `from`, `to`.
//! - **cell refs**: stride 1 — node indices.
//! - **values**: stride 1 — name-table indices for table options and widths.
//! - **name offsets**: `name_count + 1` words, UTF-8 byte offsets into the
//!   blob, the last equal to the blob length.
//! - **name blob**: the unique names, UTF-8, padded with zero bytes to a whole
//!   number of words.
//!
//! Every offset is already a UTF-16 offset, and the merge of openers and
//! closers is `ksav-lex::scan_parts`'s, exactly the facts
//! `ksav-lex::scan_text` serializes for the engine.

use std::collections::HashMap;
use std::ptr::addr_of_mut;

/// Bit 31 of a range's `to` word: the comment or raw block never terminated.
const UNTERMINATED: u32 = 0x8000_0000;

/// The fixed header's length in words; the layout is documented above.
const HEADER_WORDS: usize = 32;

const TEXT_LENGTH: usize = 0;
const FRAME_COUNT: usize = 1;
const FRAME_OFFSET: usize = 2;
const CLOSER_COUNT: usize = 3;
const CLOSER_OFFSET: usize = 4;
const COMMENT_COUNT: usize = 5;
const COMMENT_OFFSET: usize = 6;
const STRICT_COMMENT_COUNT: usize = 7;
const STRICT_COMMENT_OFFSET: usize = 8;
const RAW_COUNT: usize = 9;
const RAW_OFFSET: usize = 10;
const STRING_COUNT: usize = 11;
const STRING_OFFSET: usize = 12;
const GROUP_COUNT: usize = 13;
const GROUP_OFFSET: usize = 14;
const CLOSE_COUNT: usize = 15;
const CLOSE_OFFSET: usize = 16;
const HEAD_COUNT: usize = 17;
const HEAD_OFFSET: usize = 18;
const NAME_COUNT: usize = 19;
const NAME_OFFSET_OFFSET: usize = 20;
const NAME_BLOB_LENGTH: usize = 21;
const NAME_BLOB_OFFSET: usize = 22;
const PASSES: usize = 23;
const NODE_COUNT: usize = 24;
const NODE_OFFSET: usize = 25;
const NODE_GROUP_COUNT: usize = 26;
const NODE_GROUP_OFFSET: usize = 27;
const CELL_REF_COUNT: usize = 28;
const CELL_REF_OFFSET: usize = 29;
const VALUE_COUNT: usize = 30;
const VALUE_OFFSET: usize = 31;

/// Words per classified node record.
const NODE_STRIDE: usize = 25;

/// The last answer, owned here between calls. WebAssembly is single-threaded
/// (no shared memory, no threads), so a plain static is safe; it is touched
/// only by `ksav_scan` and read through `ksav_result_ptr` before the next call.
static mut RESULT: Vec<u32> = Vec::new();

/// Input text, kept between calls so the editor can encode straight into the
/// module instead of allocating and copying a buffer per scan (#443).
static mut INPUT: Vec<u8> = Vec::new();

#[allow(static_mut_refs)]
fn result() -> &'static mut Vec<u32> {
    // SAFETY: the module is single-threaded; JS calls are synchronous and
    // never re-enter the module while a reference is held.
    unsafe { &mut *addr_of_mut!(RESULT) }
}

#[allow(static_mut_refs)]
fn input() -> &'static mut Vec<u8> {
    // SAFETY: as `result`.
    unsafe { &mut *addr_of_mut!(INPUT) }
}

/// The word offset of the next word to be pushed.
fn word_offset(words: &[u32]) -> u32 {
    words.len() as u32
}

/// Unique names, interned so a frame's name costs one table word and one
/// `TextDecoder` call per distinct command instead of one per frame.
struct Names {
    small: Vec<(String, u32)>,
    large: Option<HashMap<String, u32>>,
    offsets: Vec<u32>,
    blob: Vec<u8>,
}

impl Names {
    fn new() -> Self {
        Names {
            small: Vec::new(),
            large: None,
            offsets: Vec::new(),
            blob: Vec::new(),
        }
    }

    fn index(&mut self, name: &str) -> u32 {
        if let Some(map) = &self.large {
            if let Some(&index) = map.get(name) {
                return index;
            }
        } else {
            for (held, index) in &self.small {
                if held == name {
                    return *index;
                }
            }
        }
        let index = self.offsets.len() as u32;
        self.offsets.push(self.blob.len() as u32);
        self.blob.extend_from_slice(name.as_bytes());
        match &mut self.large {
            Some(map) => {
                map.insert(name.to_string(), index);
            }
            None => {
                self.small.push((name.to_string(), index));
                if self.small.len() > 32 {
                    let mut map = HashMap::with_capacity(64);
                    for (held, at) in self.small.drain(..) {
                        map.insert(held, at);
                    }
                    self.large = Some(map);
                }
            }
        }
        index
    }

    /// The count, the offsets plus the sentinel, and the blob.
    fn finish(mut self) -> (u32, Vec<u32>, Vec<u8>) {
        let count = self.offsets.len() as u32;
        self.offsets.push(self.blob.len() as u32);
        (count, self.offsets, self.blob)
    }
}

fn push_ranges(words: &mut Vec<u32>, items: &[ksav_lex::Range]) -> (u32, u32) {
    let offset = word_offset(words);
    for range in items {
        words.push(range.from as u32);
        let to = range.to as u32 | if range.unterminated { UNTERMINATED } else { 0 };
        words.push(to);
    }
    (items.len() as u32, offset)
}

fn encode(text: &str, words: &mut Vec<u32>) {
    let parts = ksav_lex::scan_parts(text);
    let strict = &parts.strict;
    let recovery = parts.recovery();
    let text_length = parts.text_length;

    words.clear();
    words.resize(HEADER_WORDS, 0);
    words[TEXT_LENGTH] = text_length as u32;
    words[PASSES] = 1 + u32::from(parts.recovery.is_some());

    let mut names = Names::new();

    words[FRAME_COUNT] = strict.frames.len() as u32;
    words[FRAME_OFFSET] = word_offset(words);
    for frame in &strict.frames {
        words.push(frame.open as u32);
        words.push(frame.close as u32);
        words.push(names.index(&frame.name));
        let ctx = u32::from(matches!(frame.ctx, ksav_lex::Context::Code));
        words.push(ctx);
    }

    // The closer half of the merged delimiter list (#384): from the recovery
    // pass, packed the way `delimits.ts` reads closers. The opener half is the
    // bracket frames above, so no delimiter records are emitted at all.
    words[CLOSER_OFFSET] = word_offset(words);
    let mut closer_count = 0u32;
    for delimiter in &recovery.delims {
        if !delimiter.opener {
            words.push((delimiter.pos as u32) * 2 + u32::from(delimiter.structural));
            closer_count += 1;
        }
    }
    words[CLOSER_COUNT] = closer_count;

    let (count, offset) = push_ranges(words, &recovery.comments);
    words[COMMENT_COUNT] = count;
    words[COMMENT_OFFSET] = offset;

    let (count, offset) = push_ranges(words, &strict.comments);
    words[STRICT_COMMENT_COUNT] = count;
    words[STRICT_COMMENT_OFFSET] = offset;

    let (count, offset) = push_ranges(words, &strict.raws);
    words[RAW_COUNT] = count;
    words[RAW_OFFSET] = offset;

    let (count, offset) = push_ranges(words, &strict.strings);
    words[STRING_COUNT] = count;
    words[STRING_OFFSET] = offset;

    let (count, offset) = push_ranges(words, &strict.content_groups);
    words[GROUP_COUNT] = count;
    words[GROUP_OFFSET] = offset;

    words[CLOSE_COUNT] = strict.closes.len() as u32;
    words[CLOSE_OFFSET] = word_offset(words);
    for &(open, close) in &strict.closes {
        words.push(open as u32);
        words.push(close as u32);
    }

    words[HEAD_COUNT] = strict.heads.len() as u32;
    words[HEAD_OFFSET] = word_offset(words);
    for head in &strict.heads {
        words.push(head.from as u32);
        words.push(head.name_from as u32);
        words.push(head.name_to as u32);
        let mut flags = u32::from(head.hash);
        if matches!(head.ctx, ksav_lex::Context::Code) {
            flags |= 2;
        }
        words.push(flags);
    }

    let nodes = ksav_lex::classify_nodes(text, strict);
    let mut node_words: Vec<u32> = Vec::with_capacity(nodes.len() * NODE_STRIDE);
    let mut group_words: Vec<u32> = Vec::new();
    let mut cell_words: Vec<u32> = Vec::new();
    let mut value_words: Vec<u32> = Vec::new();
    for node in &nodes {
        let bodies_start = group_words.len() / 2;
        for g in &node.bodies {
            group_words.push(g.from as u32);
            group_words.push(g.to as u32);
        }
        let titles_start = group_words.len() / 2;
        if let Some(titles) = &node.title_groups {
            for g in titles {
                group_words.push(g.from as u32);
                group_words.push(g.to as u32);
            }
        }
        let cells_start = cell_words.len();
        if let Some(cells) = &node.cells {
            for &cell in cells {
                cell_words.push(cell as u32);
            }
        }
        let options_start = value_words.len();
        if let Some(options) = &node.options {
            for option in options {
                value_words.push(names.index(option));
            }
        }
        let widths_start = value_words.len();
        if let Some(widths) = &node.widths {
            for width in widths {
                value_words.push(names.index(width));
            }
        }
        let mut meta = u32::from(node.hash);
        if matches!(node.ctx, ksav_lex::Context::Code) {
            meta |= 2;
        }
        meta |= u32::from(node.role.code()) << 4;
        node_words.push(node.from as u32);
        node_words.push(node.to as u32);
        node_words.push(node.name_from as u32);
        node_words.push(node.name_to as u32);
        node_words.push(meta);
        node_words.push(node.args.map_or(0, |g| g.from as u32 + 1));
        node_words.push(node.args.map_or(0, |g| g.to as u32));
        node_words.push(bodies_start as u32);
        node_words.push(node.bodies.len() as u32);
        node_words.push(titles_start as u32);
        node_words.push(node.title_groups.as_ref().map_or(0, Vec::len) as u32);
        node_words.push(cells_start as u32);
        node_words.push(node.cells.as_ref().map_or(0, Vec::len) as u32);
        node_words.push(options_start as u32);
        node_words.push(node.options.as_ref().map_or(0, Vec::len) as u32);
        node_words.push(widths_start as u32);
        node_words.push(node.widths.as_ref().map_or(0, Vec::len) as u32);
        node_words.push(node.cols.map_or(0, |v| v + 1));
        node_words.push(node.cols_arg.map_or(0, |g| g.from as u32 + 1));
        node_words.push(node.cols_arg.map_or(0, |g| g.to as u32));
        node_words.push(node.level.map_or(0, |v| v + 1));
        let mut flags2 = u32::from(node.level_fixed == Some(true));
        if let Some(kind) = node.list_kind {
            flags2 |= u32::from(kind.code()) << 1;
        }
        if node.header == Some(true) {
            flags2 |= 1 << 3;
        }
        node_words.push(flags2);
        node_words.push(node.span.map_or(0, |v| v + 1));
        node_words.push(node.depth as u32);
        node_words.push(node.parent.map_or(0, |v| v as u32 + 1));
    }
    words[NODE_COUNT] = nodes.len() as u32;
    words[NODE_OFFSET] = word_offset(words);
    words.extend_from_slice(&node_words);
    words[NODE_GROUP_COUNT] = (group_words.len() / 2) as u32;
    words[NODE_GROUP_OFFSET] = word_offset(words);
    words.extend_from_slice(&group_words);
    words[CELL_REF_COUNT] = cell_words.len() as u32;
    words[CELL_REF_OFFSET] = word_offset(words);
    words.extend_from_slice(&cell_words);
    words[VALUE_COUNT] = value_words.len() as u32;
    words[VALUE_OFFSET] = word_offset(words);
    words.extend_from_slice(&value_words);

    let (name_count, name_offsets, blob) = names.finish();
    words[NAME_COUNT] = name_count;
    words[NAME_OFFSET_OFFSET] = word_offset(words);
    words.extend_from_slice(&name_offsets);
    words[NAME_BLOB_LENGTH] = blob.len() as u32;
    words[NAME_BLOB_OFFSET] = word_offset(words);
    let mut at = 0;
    while at < blob.len() {
        let mut word = [0u8; 4];
        let take = (blob.len() - at).min(4);
        word[..take].copy_from_slice(&blob[at..at + take]);
        words.push(u32::from_le_bytes(word));
        at += 4;
    }
}

/// Reserve room for `len` bytes of UTF-8 input text and answer where to write
/// them. The buffer lives in the module until the next call; `ksav_scan` reads
/// the first `len` bytes of it.
///
/// A zero-length request still returns a unique non-null pointer, so the JS
/// side never has to special-case the empty document.
#[no_mangle]
pub extern "C" fn ksav_reserve(len: usize) -> *mut u8 {
    let buffer = input();
    buffer.reserve(len.max(1));
    buffer.as_mut_ptr()
}

/// Scan the first `len` bytes of the reserved input buffer and answer the
/// result buffer's byte length.
///
/// Returns `-1` when the bytes are not UTF-8, when `len` exceeds the reserved
/// input, or when the answer would not fit a 32-bit length. The answer lives in
/// the module until the next call.
///
/// # Safety
///
/// The first `len` bytes of the input buffer must have been written by the
/// caller after a `ksav_reserve` of at least `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn ksav_scan(len: usize) -> i32 {
    let buffer = input();
    if len > buffer.capacity() {
        return -1;
    }
    let bytes: &[u8] = if len == 0 {
        &[]
    } else {
        std::slice::from_raw_parts(buffer.as_ptr(), len)
    };
    let Ok(text) = std::str::from_utf8(bytes) else {
        return -1;
    };
    let out = result();
    encode(text, out);
    i32::try_from(out.len().saturating_mul(4)).unwrap_or(-1)
}

/// Whether a UTF-16 code unit may begin, or continue, a command name.
///
/// The one rule every reader of a command name asks (#304); it lives here so
/// the view has no second spelling of the name class.
#[no_mangle]
pub extern "C" fn ksav_is_name_start(c: u32) -> u32 {
    let ok = (0x41..=0x5a).contains(&c)
        || (0x61..=0x7a).contains(&c)
        || (0x0590..=0x05ff).contains(&c)
        || c == 0x5f;
    u32::from(ok)
}

#[no_mangle]
pub extern "C" fn ksav_is_name_ch(c: u32) -> u32 {
    let ok = ksav_is_name_start(c) == 1 || (0x30..=0x39).contains(&c) || c == 0x2d;
    u32::from(ok)
}

/// Whether the first character of a command name is Latin (English spelling).
#[no_mangle]
pub extern "C" fn ksav_lang_en(c: u32) -> u32 {
    u32::from((0x41..=0x5a).contains(&c) || (0x61..=0x7a).contains(&c))
}

/// One past the name starting at UTF-16 offset `at` in the reserved input.
///
/// # Safety
///
/// The first `len` bytes of the input buffer must be UTF-8 text written after
/// a `ksav_reserve` of at least `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn ksav_name_end(len: usize, at: usize) -> i32 {
    let buffer = input();
    if len > buffer.capacity() {
        return -1;
    }
    let bytes: &[u8] = if len == 0 {
        &[]
    } else {
        std::slice::from_raw_parts(buffer.as_ptr(), len)
    };
    let Ok(text) = std::str::from_utf8(bytes) else {
        return -1;
    };
    let units: Vec<u16> = text.encode_utf16().collect();
    if at >= units.len() || ksav_is_name_start(units[at] as u32) == 0 {
        return at as i32;
    }
    let mut end = at + 1;
    while end < units.len() && ksav_is_name_ch(units[end] as u32) == 1 {
        end += 1;
    }
    end as i32
}

/// The start of the name ending at UTF-16 offset `end` in the reserved input.
///
/// # Safety
///
/// The first `len` bytes of the input buffer must be UTF-8 text written after
/// a `ksav_reserve` of at least `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn ksav_name_start_before(len: usize, end: usize) -> i32 {
    let buffer = input();
    if len > buffer.capacity() {
        return -1;
    }
    let bytes: &[u8] = if len == 0 {
        &[]
    } else {
        std::slice::from_raw_parts(buffer.as_ptr(), len)
    };
    let Ok(text) = std::str::from_utf8(bytes) else {
        return -1;
    };
    let units: Vec<u16> = text.encode_utf16().collect();
    let end = end.min(units.len());
    let mut i = end;
    while i > 0 && ksav_is_name_ch(units[i - 1] as u32) == 1 {
        i -= 1;
    }
    if i < end && ksav_is_name_start(units[i] as u32) == 1 {
        i as i32
    } else {
        end as i32
    }
}

/// Split an argument list or find its top-level colon, using the text in the
/// reserved input buffer.
///
/// `mode` 0 = `splitArgs` (empty segments dropped), 1 = `splitArgsRaw`
/// (empty kept), 2 = `topLevelColon`. The answer is a word array in the result
/// buffer: for the two splits, `count` followed by `count` pairs of UTF-16
/// offsets; for the colon, one word `position + 1` (zero when there is none).
///
/// # Safety
///
/// The first `len` bytes of the input buffer must be UTF-8 text written after
/// a `ksav_reserve` of at least `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn ksav_args(len: usize, from: usize, to: usize, mode: u32) -> i32 {
    let buffer = input();
    if len > buffer.capacity() {
        return -1;
    }
    let bytes: &[u8] = if len == 0 {
        &[]
    } else {
        std::slice::from_raw_parts(buffer.as_ptr(), len)
    };
    let Ok(text) = std::str::from_utf8(bytes) else {
        return -1;
    };
    let units: Vec<u16> = text.encode_utf16().collect();
    let out = result();
    out.clear();
    match mode {
        2 => {
            let found = ksav_lex::top_level_colon(&units, from, to);
            out.push(found.map_or(0, |v| v as u32 + 1));
        }
        _ => {
            let parts = if mode == 1 {
                ksav_lex::split_args_raw(&units, from, to)
            } else {
                ksav_lex::split_args(&units, from, to)
            };
            out.push(parts.len() as u32);
            for (a, b) in parts {
                out.push(a as u32);
                out.push(b as u32);
            }
        }
    }
    i32::try_from(out.len().saturating_mul(4)).unwrap_or(-1)
}

/// Classify the calls of a packed request: text and the lexer facts a caller
/// already holds. The layout of the request is documented in `lexwasm.ts`
/// (`classifyWithWasm`); the answer is the same ABI-4 result header with only
/// the classified-node, group, cell-reference, value and name sections filled.
///
/// # Safety
///
/// The first `len` bytes of the reserved input buffer must contain the packed
/// request.
#[no_mangle]
pub unsafe extern "C" fn ksav_classify(len: usize) -> i32 {
    let buffer = input();
    if len > buffer.capacity() || len < 24 {
        return -1;
    }
    let bytes = std::slice::from_raw_parts(buffer.as_ptr(), len);
    let word = |at: usize| -> u32 {
        u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
    };
    let text_len = word(0) as usize;
    let head_count = word(4) as usize;
    let close_count = word(8) as usize;
    let comment_count = word(12) as usize;
    let raw_count = word(16) as usize;
    let string_count = word(20) as usize;
    let mut cursor = 24usize;
    if cursor + text_len > bytes.len() {
        return -1;
    }
    let Ok(text) = std::str::from_utf8(&bytes[cursor..cursor + text_len]) else {
        return -1;
    };
    cursor += (text_len + 3) & !3;
    let needed = cursor
        + head_count * 16
        + close_count * 8
        + comment_count * 8
        + raw_count * 8
        + string_count * 8;
    if needed > bytes.len() {
        return -1;
    }
    let mut facts = ksav_lex::Facts {
        text_length: text.encode_utf16().count(),
        comments: Vec::with_capacity(comment_count),
        raws: Vec::with_capacity(raw_count),
        strings: Vec::with_capacity(string_count),
        content_groups: Vec::new(),
        closes: Vec::with_capacity(close_count),
        heads: Vec::with_capacity(head_count),
        frames: Vec::new(),
        delims: Vec::new(),
        needs_recovery: false,
    };
    for _ in 0..head_count {
        let from = word(cursor) as usize;
        let name_from = word(cursor + 4) as usize;
        let name_to = word(cursor + 8) as usize;
        let flags = word(cursor + 12);
        facts.heads.push(ksav_lex::Head {
            from,
            name_from,
            name_to,
            hash: flags & 1 == 1,
            ctx: if flags & 2 == 2 {
                ksav_lex::Context::Code
            } else {
                ksav_lex::Context::Content
            },
        });
        cursor += 16;
    }
    for _ in 0..close_count {
        facts
            .closes
            .push((word(cursor) as usize, word(cursor + 4) as usize));
        cursor += 8;
    }
    for _ in 0..comment_count {
        let from = word(cursor) as usize;
        let raw = word(cursor + 4);
        facts.comments.push(ksav_lex::Range {
            from,
            to: (raw & 0x7fff_ffff) as usize,
            unterminated: raw & 0x8000_0000 != 0,
        });
        cursor += 8;
    }
    for _ in 0..raw_count {
        let from = word(cursor) as usize;
        let raw = word(cursor + 4);
        facts.raws.push(ksav_lex::Range {
            from,
            to: (raw & 0x7fff_ffff) as usize,
            unterminated: raw & 0x8000_0000 != 0,
        });
        cursor += 8;
    }
    for _ in 0..string_count {
        facts.strings.push(ksav_lex::Range {
            from: word(cursor) as usize,
            to: word(cursor + 4) as usize,
            unterminated: false,
        });
        cursor += 8;
    }
    let nodes = ksav_lex::classify_nodes(text, &facts);
    let out = result();
    out.clear();
    out.resize(HEADER_WORDS, 0);
    out[TEXT_LENGTH] = facts.text_length as u32;
    let mut names = Names::new();
    let mut node_words: Vec<u32> = Vec::with_capacity(nodes.len() * NODE_STRIDE);
    let mut group_words: Vec<u32> = Vec::new();
    let mut cell_words: Vec<u32> = Vec::new();
    let mut value_words: Vec<u32> = Vec::new();
    for node in &nodes {
        let bodies_start = group_words.len() / 2;
        for g in &node.bodies {
            group_words.push(g.from as u32);
            group_words.push(g.to as u32);
        }
        let titles_start = group_words.len() / 2;
        if let Some(titles) = &node.title_groups {
            for g in titles {
                group_words.push(g.from as u32);
                group_words.push(g.to as u32);
            }
        }
        let cells_start = cell_words.len();
        if let Some(cells) = &node.cells {
            for &cell in cells {
                cell_words.push(cell as u32);
            }
        }
        let options_start = value_words.len();
        if let Some(options) = &node.options {
            for option in options {
                value_words.push(names.index(option));
            }
        }
        let widths_start = value_words.len();
        if let Some(widths) = &node.widths {
            for width in widths {
                value_words.push(names.index(width));
            }
        }
        let mut meta = u32::from(node.hash);
        if matches!(node.ctx, ksav_lex::Context::Code) {
            meta |= 2;
        }
        meta |= u32::from(node.role.code()) << 4;
        node_words.push(node.from as u32);
        node_words.push(node.to as u32);
        node_words.push(node.name_from as u32);
        node_words.push(node.name_to as u32);
        node_words.push(meta);
        node_words.push(node.args.map_or(0, |g| g.from as u32 + 1));
        node_words.push(node.args.map_or(0, |g| g.to as u32));
        node_words.push(bodies_start as u32);
        node_words.push(node.bodies.len() as u32);
        node_words.push(titles_start as u32);
        node_words.push(node.title_groups.as_ref().map_or(0, Vec::len) as u32);
        node_words.push(cells_start as u32);
        node_words.push(node.cells.as_ref().map_or(0, Vec::len) as u32);
        node_words.push(options_start as u32);
        node_words.push(node.options.as_ref().map_or(0, Vec::len) as u32);
        node_words.push(widths_start as u32);
        node_words.push(node.widths.as_ref().map_or(0, Vec::len) as u32);
        node_words.push(node.cols.map_or(0, |v| v + 1));
        node_words.push(node.cols_arg.map_or(0, |g| g.from as u32 + 1));
        node_words.push(node.cols_arg.map_or(0, |g| g.to as u32));
        node_words.push(node.level.map_or(0, |v| v + 1));
        let mut flags2 = u32::from(node.level_fixed == Some(true));
        if let Some(kind) = node.list_kind {
            flags2 |= u32::from(kind.code()) << 1;
        }
        if node.header == Some(true) {
            flags2 |= 1 << 3;
        }
        node_words.push(flags2);
        node_words.push(node.span.map_or(0, |v| v + 1));
        node_words.push(node.depth as u32);
        node_words.push(node.parent.map_or(0, |v| v as u32 + 1));
    }
    out[NODE_COUNT] = nodes.len() as u32;
    out[NODE_OFFSET] = word_offset(out);
    out.extend_from_slice(&node_words);
    out[NODE_GROUP_COUNT] = (group_words.len() / 2) as u32;
    out[NODE_GROUP_OFFSET] = word_offset(out);
    out.extend_from_slice(&group_words);
    out[CELL_REF_COUNT] = cell_words.len() as u32;
    out[CELL_REF_OFFSET] = word_offset(out);
    out.extend_from_slice(&cell_words);
    out[VALUE_COUNT] = value_words.len() as u32;
    out[VALUE_OFFSET] = word_offset(out);
    out.extend_from_slice(&value_words);
    let (name_count, name_offsets, blob) = names.finish();
    out[NAME_COUNT] = name_count;
    out[NAME_OFFSET_OFFSET] = word_offset(out);
    out.extend_from_slice(&name_offsets);
    out[NAME_BLOB_LENGTH] = blob.len() as u32;
    out[NAME_BLOB_OFFSET] = word_offset(out);
    let mut at = 0;
    while at < blob.len() {
        let mut word = [0u8; 4];
        let take = (blob.len() - at).min(4);
        word[..take].copy_from_slice(&blob[at..at + take]);
        out.push(u32::from_le_bytes(word));
        at += 4;
    }
    i32::try_from(out.len().saturating_mul(4)).unwrap_or(-1)
}

/// Where the last answer's words start. Valid until the next `ksav_scan`.
#[no_mangle]
pub extern "C" fn ksav_result_ptr() -> *const u8 {
    result().as_ptr() as *const u8
}

/// The last note answer, owned here between calls.
static mut NOTE_RESULT: Vec<u8> = Vec::new();

#[allow(static_mut_refs)]
fn note_result() -> &'static mut Vec<u8> {
    // SAFETY: as `result`: the module is single-threaded.
    unsafe { &mut *addr_of_mut!(NOTE_RESULT) }
}

fn input_str<'a>(buffer: &'a [u8], off: usize, len: usize) -> Option<&'a str> {
    std::str::from_utf8(buffer.get(off..off + len)?).ok()
}

/// Read a note's arguments and answer the destination it names. The input
/// buffer holds the command then the argument text. The answer is the
/// destination id, a NUL, and the region name (empty when there is none).
///
/// # Safety
///
/// The first `cmd_len + args_len` bytes of the reserved input buffer must have
/// been written by the caller and be valid UTF-8.
#[no_mangle]
pub unsafe extern "C" fn ksav_note_dest(cmd_len: usize, args_len: usize) -> i32 {
    let buffer = input();
    if cmd_len.saturating_add(args_len) > buffer.capacity() {
        return -1;
    }
    let slice: &[u8] = if buffer.capacity() == 0 {
        &[]
    } else {
        std::slice::from_raw_parts(buffer.as_ptr(), cmd_len + args_len)
    };
    let (Some(command), Some(args)) = (
        input_str(slice, 0, cmd_len),
        input_str(slice, cmd_len, args_len),
    ) else {
        return -1;
    };
    let pick = ksav_note::pick_for(command, args);
    let out = note_result();
    out.clear();
    out.extend_from_slice(pick.dest.as_bytes());
    out.push(0);
    if let Some(region) = pick.region {
        out.extend_from_slice(region.as_bytes());
    }
    i32::try_from(out.len()).unwrap_or(-1)
}

/// Read a note's own arguments at `from` from the whole document text in the
/// input buffer. The answer has the same shape as `ksav_note_dest`.
///
/// # Safety
///
/// The first `text_len + cmd_len` bytes of the reserved input buffer must have
/// been written by the caller and be valid UTF-8.
#[no_mangle]
pub unsafe extern "C" fn ksav_note_destination(text_len: usize, from: u32, cmd_len: usize) -> i32 {
    let buffer = input();
    let total = text_len.saturating_add(cmd_len);
    if total > buffer.capacity() {
        return -1;
    }
    let slice: &[u8] = if total == 0 {
        &[]
    } else {
        std::slice::from_raw_parts(buffer.as_ptr(), total)
    };
    let (Some(text), Some(command)) = (
        input_str(slice, 0, text_len),
        input_str(slice, text_len, cmd_len),
    ) else {
        return -1;
    };
    let pick = ksav_note::note_destination(text, from as usize, command);
    let out = note_result();
    out.clear();
    out.extend_from_slice(pick.dest.as_bytes());
    out.push(0);
    if let Some(region) = pick.region {
        out.extend_from_slice(region.as_bytes());
    }
    i32::try_from(out.len()).unwrap_or(-1)
}

/// Where a new deferred body is filed. The input buffer holds the text, the
/// entry, the optional name, the companion name, then `heads_count` heading
/// records of three little-endian u32 (from, to, sectionEnd), all UTF-16.
///
/// The answer is a six-word little-endian header (`at`, `insertAt`,
/// `definitionFrom`, errand flag, errand file length, result text length),
/// then the errand file's bytes and the result text's bytes.
///
/// # Safety
///
/// The input buffer must hold the concatenated UTF-8 strings and heading
/// records described above, with the given lengths, after a reservation for
/// their total size.
#[allow(clippy::too_many_arguments)]
#[no_mangle]
pub unsafe extern "C" fn ksav_file_body(
    text_len: usize,
    entry_len: usize,
    name_len: usize,
    companion_len: usize,
    heads_count: usize,
    home_code: u32,
    grouped: u32,
    near: i32,
) -> i32 {
    let buffer = input();
    let heads_len = heads_count.saturating_mul(12);
    let total = text_len
        .saturating_add(entry_len)
        .saturating_add(name_len)
        .saturating_add(companion_len)
        .saturating_add(heads_len);
    if total > buffer.capacity() {
        return -1;
    }
    let slice: &[u8] = if total == 0 {
        &[]
    } else {
        std::slice::from_raw_parts(buffer.as_ptr(), total)
    };
    let mut at = 0usize;
    let Some(text) = input_str(slice, at, text_len) else {
        return -1;
    };
    at += text_len;
    let Some(entry) = input_str(slice, at, entry_len) else {
        return -1;
    };
    at += entry_len;
    let Some(name) = input_str(slice, at, name_len) else {
        return -1;
    };
    at += name_len;
    let Some(companion) = input_str(slice, at, companion_len) else {
        return -1;
    };
    at += companion_len;
    let mut heads = Vec::with_capacity(heads_count);
    for i in 0..heads_count {
        let p = at + i * 12;
        let word = |o: usize| {
            u32::from_le_bytes([
                slice[p + o],
                slice[p + o + 1],
                slice[p + o + 2],
                slice[p + o + 3],
            ])
        };
        heads.push(ksav_note::Heading {
            from: word(0) as usize,
            to: word(4) as usize,
            section_end: word(8) as usize,
        });
    }
    let home = match home_code {
        2 => "section",
        3 => "companion",
        _ => "file",
    };
    let filed = ksav_note::file_body(
        text,
        entry,
        if name_len == 0 { None } else { Some(name) },
        grouped != 0,
        home,
        i64::from(near),
        companion,
        &heads,
    );
    let out = note_result();
    out.clear();
    let missing = u32::MAX;
    let errand = filed.errand.as_ref();
    let errand_bytes = errand.map_or(0, |(file, _)| file.len());
    let fields = [
        filed.at as u32,
        filed.insert_at.map_or(missing, |v| v as u32),
        filed.definition_from.map_or(missing, |v| v as u32),
        u32::from(errand.is_some()),
        errand_bytes as u32,
        filed.text.len() as u32,
    ];
    for value in fields {
        out.extend_from_slice(&value.to_le_bytes());
    }
    if let Some((file, _)) = errand {
        out.extend_from_slice(file.as_bytes());
    }
    out.extend_from_slice(filed.text.as_bytes());
    i32::try_from(out.len()).unwrap_or(-1)
}

/// Where the last note answer's bytes start. Valid until the next note call.
#[no_mangle]
pub extern "C" fn ksav_note_ptr() -> *const u8 {
    note_result().as_ptr()
}

/// The module's ABI version, so the loader can refuse a stale artifact.
#[no_mangle]
pub extern "C" fn ksav_lex_abi() -> u32 {
    5
}
