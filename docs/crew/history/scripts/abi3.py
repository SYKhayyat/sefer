import re

# ---------- Rust: word offsets ----------
p = '~/.cache/ksav-crew/w-scan/ksav/lexwasm/src/lib.rs'
s = open(p).read()
s = s.replace("//! field. All offsets in the header are **byte** offsets from the buffer start.",
              "//! field. All offsets in the header are **word** offsets from the buffer start.")
s = s.replace("//! | 1, 2 | frame count, byte offset |", "//! | 1, 2 | frame count, word offset |")
s = s.replace("//! | 3, 4 | closer count, byte offset |", "//! | 3, 4 | closer count, word offset |")
s = s.replace("//! | 5, 6 | recovery-comment count, byte offset |", "//! | 5, 6 | recovery-comment count, word offset |")
s = s.replace("//! | 7, 8 | strict-comment count, byte offset |", "//! | 7, 8 | strict-comment count, word offset |")
s = s.replace("//! | 9, 10 | raw count, byte offset |", "//! | 9, 10 | raw count, word offset |")
s = s.replace("//! | 11, 12 | string count, byte offset |", "//! | 11, 12 | string count, word offset |")
s = s.replace("//! | 13, 14 | content-group count, byte offset |", "//! | 13, 14 | content-group count, word offset |")
s = s.replace("//! | 15, 16 | close-pair count, byte offset |", "//! | 15, 16 | close-pair count, word offset |")
s = s.replace("//! | 17, 18 | head count, byte offset |", "//! | 17, 18 | head count, word offset |")
s = s.replace("//! | 20 | byte offset of the `name_count + 1` byte offsets into the name blob |",
              "//! | 20 | word offset of the `name_count + 1` byte offsets into the name blob |")
s = s.replace("//! | 22 | byte offset of the name blob (UTF-8, padded to whole words) |",
              "//! | 22 | word offset of the name blob (UTF-8, padded to whole words) |")
s = s.replace('''/// The byte offset of the next word to be pushed.
fn byte_offset(words: &[u32]) -> u32 {
    (words.len() * 4) as u32
}''', '''/// The word offset of the next word to be pushed.
fn word_offset(words: &[u32]) -> u32 {
    words.len() as u32
}''')
s = s.replace("byte_offset(", "word_offset(")
s = s.replace("fn word_offset(words: &[u32]) -> u32 {\n    words.len() as u32\n}", "fn word_offset(words: &[u32]) -> u32 {\n    words.len() as u32\n}")
open(p, 'w').write(s)

# ---------- lexwasm.ts: single words view ----------
p = '~/.cache/ksav-crew/w-scan/ksav/app/src/lexwasm.ts'
s = open(p).read()
start = s.index("/**\n * The lexer's answer as views over the module's memory (ABI 2).")
end = s.index("let installed: LexExports | null = null;")
new_image = '''/**
 * The lexer's answer as one word view over the module's memory (ABI 3).
 *
 * `words` is the whole result buffer: the 23-word header followed by every
 * section, all offsets in words (`LEX_HEADER`). The view is valid only inside
 * the `readLexWasm` callback: the next scan rewrites the result buffer. A
 * reader that keeps a fact copies it out there.
 *
 * Section shapes are documented in `ksav/lexwasm/src/lib.rs`; in short:
 * frames stride 4 (`open, close, name, flags`), closers stride 1
 * (`pos * 2 + structural`), ranges stride 2 (`from`, `to` with bit 31 marking
 * an unterminated comment/raw), closes stride 2 (`open, close`), heads stride 4
 * (`from, nameFrom, nameTo, flags`), names as byte offsets into a UTF-8 blob.
 */
export interface LexImage {
  words: Int32Array;
}

/** The header word indices of the ABI-3 result layout (`ksav/lexwasm/src/lib.rs`). */
export const LEX_HEADER = {
  textLength: 0,
  frameCount: 1,
  frameOffset: 2,
  closerCount: 3,
  closerOffset: 4,
  commentCount: 5,
  commentOffset: 6,
  strictCommentCount: 7,
  strictCommentOffset: 8,
  rawCount: 9,
  rawOffset: 10,
  stringCount: 11,
  stringOffset: 12,
  groupCount: 13,
  groupOffset: 14,
  closeCount: 15,
  closeOffset: 16,
  headCount: 17,
  headOffset: 18,
  nameCount: 19,
  nameOffsetOffset: 20,
  nameBlobLength: 21,
  nameBlobOffset: 22,
} as const;

/** The fixed header's length in words. */
export const LEX_HEADER_WORDS = 23;

'''
s = s[:start] + new_image + s[end:]
s = s.replace('''/** The fixed header's length in words (`ksav/lexwasm/src/lib.rs`). */
const HEADER_WORDS = 23;
const EMPTY_WORDS = new Int32Array(0);
const EMPTY_BYTES = new Uint8Array(0);

''', '')

# Replace the body of readLexWasm after ksav_scan
start = s.index("    const base = ex.ksav_result_ptr();")
end = s.index("    const answer = read(image);")
new_body = '''    const base = ex.ksav_result_ptr();
    const buffer = ex.memory.buffer;
    if ((base & 3) !== 0 || (length & 3) !== 0 || base + length > buffer.byteLength) {
      throw new Error("lexwasm: answer outside module memory");
    }
    const words = new Int32Array(buffer, base, length >> 2);
    if (words.length < LEX_HEADER_WORDS) throw new Error("lexwasm: answer shorter than its header");
    const image: LexImage = { words };
'''
s = s[:start] + new_body + s[end:]
open(p, 'w').write(s)

print("rust+lexwasm ok")
