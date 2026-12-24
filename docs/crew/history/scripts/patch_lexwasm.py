p = '~/.cache/ksav-crew/w-scan/ksav/app/src/lexwasm.ts'
s = open(p).read()
s = s.replace('''//   ksav_alloc(len) -> ptr          input buffer for the UTF-8 text
//   ksav_scan(ptr, len) -> out_len  scan into the static result buffer
//   ksav_result_ptr() -> ptr        the last answer's bytes
//   ksav_free(ptr, len)             release the input buffer
//   ksav_lex_abi() -> 2             refuse a stale artifact''', '''//   ksav_reserve(len) -> ptr        room for the UTF-8 input text
//   ksav_scan(len) -> out_len       scan the first len bytes of that buffer
//   ksav_result_ptr() -> ptr        the last answer's bytes
//   ksav_lex_abi() -> 3             refuse a stale artifact''')
s = s.replace('''interface LexExports {
  memory: WebAssembly.Memory;
  ksav_alloc(len: number): number;
  ksav_free(ptr: number, len: number): void;
  ksav_scan(ptr: number, len: number): number;
  ksav_result_ptr(): number;
  ksav_lex_abi(): number;
}''', '''interface LexExports {
  memory: WebAssembly.Memory;
  ksav_reserve(len: number): number;
  ksav_scan(len: number): number;
  ksav_result_ptr(): number;
  ksav_lex_abi(): number;
}''')
s = s.replace('''  const ex = instance.exports as unknown as Partial<LexExports>;
  if (typeof ex.ksav_alloc !== "function" || typeof ex.ksav_free !== "function" ||
      typeof ex.ksav_scan !== "function" || typeof ex.ksav_result_ptr !== "function" ||
      !(ex.memory instanceof WebAssembly.Memory)) {
    throw new Error("lexwasm: the module does not export the ksav_lex ABI");
  }
  if (ex.ksav_lex_abi?.() !== 2) throw new Error("lexwasm: unexpected lexer ABI version");''', '''  const ex = instance.exports as unknown as Partial<LexExports>;
  if (typeof ex.ksav_reserve !== "function" || typeof ex.ksav_scan !== "function" ||
      typeof ex.ksav_result_ptr !== "function" ||
      !(ex.memory instanceof WebAssembly.Memory)) {
    throw new Error("lexwasm: the module does not export the ksav_lex ABI");
  }
  if (ex.ksav_lex_abi?.() !== 3) throw new Error("lexwasm: unexpected lexer ABI version");''')

start = s.index("export function readLexWasm<T>")
end = s.index("/** The URL the dev server and a bundled app serve the module at. */")
new = '''export function readLexWasm<T>(text: string, read: (image: LexImage) => T): T | null {
  const ex = installed;
  if (!ex) return null;
  try {
    // Encode straight into the module's input buffer: a UTF-16 unit takes at
    // most three UTF-8 bytes, so `3 * length` always fits.
    let capacity = text.length * 3 + 4;
    let ptr = ex.ksav_reserve(capacity);
    if (!ptr) throw new Error("lexwasm: reservation failed");
    let encoded = encoder.encodeInto(text, new Uint8Array(ex.memory.buffer, ptr, capacity));
    if (encoded.read < text.length) {
      capacity = capacity * 2 + 64;
      ptr = ex.ksav_reserve(capacity);
      encoded = encoder.encodeInto(text, new Uint8Array(ex.memory.buffer, ptr, capacity));
      if (encoded.read < text.length) throw new Error("lexwasm: input did not fit");
    }
    const length = ex.ksav_scan(encoded.written);
    if (length < 0) throw new Error("lexwasm: scan refused the input");
    const base = ex.ksav_result_ptr();
    const buffer = ex.memory.buffer;
    if (base + length > buffer.byteLength) throw new Error("lexwasm: answer outside module memory");
    const header = new Int32Array(buffer, base, HEADER_WORDS);
    const section = (countWord: number, offsetWord: number, stride: number): Int32Array => {
      const count = header[countWord];
      const offset = header[offsetWord] >>> 0;
      if (count < 0 || (offset & 3) !== 0 || offset + count * stride * 4 > length) {
        throw new Error("lexwasm: section outside the answer");
      }
      return count === 0 ? EMPTY_WORDS : new Int32Array(buffer, base + offset, count * stride);
    };
    const nameCount = header[19];
    const nameOffset = header[20] >>> 0;
    const blobLength = header[21];
    const blobOffset = header[22] >>> 0;
    if (nameCount < 0 || blobLength < 0 || (nameOffset & 3) !== 0 ||
        nameOffset + (nameCount + 1) * 4 > length || blobOffset + blobLength > length) {
      throw new Error("lexwasm: name table outside the answer");
    }
    const image: LexImage = {
      textLength: header[0],
      frames: section(1, 2, 4),
      closers: section(3, 4, 1),
      comments: section(5, 6, 2),
      strictComments: section(7, 8, 2),
      raws: section(9, 10, 2),
      strings: section(11, 12, 2),
      contentGroups: section(13, 14, 2),
      closes: section(15, 16, 2),
      heads: section(17, 18, 4),
      nameOffsets: new Int32Array(buffer, base + nameOffset, nameCount + 1),
      nameBytes: blobLength === 0 ? EMPTY_BYTES : new Uint8Array(buffer, base + blobOffset, blobLength),
    };
    const answer = read(image);
    calls++;
    return answer;
  } catch (err) {
    failures++;
    lastError = err instanceof Error ? err.message : String(err);
    return null;
  }
}

'''
s = s[:start] + new + s[end:]
open(p, 'w').write(s)
print("ok")
