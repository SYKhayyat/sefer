# ---- lexwasm.ts: cached input view ----
p = '~/.cache/ksav-crew/w-scan/ksav/app/src/lexwasm.ts'
s = open(p).read()
s = s.replace('''let installed: LexExports | null = null;
let calls = 0;
let failures = 0;
let lastError: string | null = null;

const encoder = new TextEncoder();''', '''let installed: LexExports | null = null;
let calls = 0;
let failures = 0;
let lastError: string | null = null;

const encoder = new TextEncoder();

// The module's input buffer, cached between calls: a view into wasm memory
// stays valid until the memory grows, and `ksav_reserve` does not move it once
// the capacity is there.
let inputPtr = 0;
let inputCapacity = 0;
let inputView: Uint8Array | null = null;''')

old = '''    // Encode straight into the module's input buffer: a UTF-16 unit takes at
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
    }'''
new = '''    // Encode straight into the module's input buffer: a UTF-16 unit takes at
    // most three UTF-8 bytes, so `3 * length` always fits.
    let capacity = text.length * 3 + 4;
    let view: Uint8Array;
    if (inputView !== null && inputCapacity >= capacity) {
      view = inputView.buffer === ex.memory.buffer
        ? inputView
        : (inputView = new Uint8Array(ex.memory.buffer, inputPtr, inputCapacity));
    } else {
      capacity = Math.max(capacity, 4096);
      inputPtr = ex.ksav_reserve(capacity);
      if (!inputPtr) throw new Error("lexwasm: reservation failed");
      inputCapacity = capacity;
      view = inputView = new Uint8Array(ex.memory.buffer, inputPtr, capacity);
    }
    let encoded = encoder.encodeInto(text, view);
    if (encoded.read < text.length) {
      capacity = capacity * 2 + 64;
      inputPtr = ex.ksav_reserve(capacity);
      inputCapacity = capacity;
      view = inputView = new Uint8Array(ex.memory.buffer, inputPtr, capacity);
      encoded = encoder.encodeInto(text, view);
      if (encoded.read < text.length) throw new Error("lexwasm: input did not fit");
    }'''
assert old in s
s = s.replace(old, new)
# On reinstall, invalidate the cached input view.
s = s.replace('''  installed = exportsOf(instance);
  lastError = null;''', '''  installed = exportsOf(instance);
  inputPtr = 0;
  inputCapacity = 0;
  inputView = null;
  lastError = null;''')
open(p, 'w').write(s)

# ---- spans.ts: manual name decoding, frames from words, no argFacts for small ----
p = '~/.cache/ksav-crew/w-scan/ksav/app/src/spans.ts'
s = open(p).read()

old = '''/** The UTF-8 decoder for the module's interned names, made once. */
const NAME_DECODER = new TextDecoder();
const NO_BYTES = new Uint8Array(0);

/** A view of the module's name blob. */
function nameBytesOf(words: Int32Array, at: number, length: number): Uint8Array {
  if (length === 0) return NO_BYTES;
  return new Uint8Array(words.buffer, words.byteOffset + at * 4, length);
}'''
new = '''/** One UTF-8 name out of the module's name blob (packed little-endian words). */
function nameFromUtf8(blob: Int32Array, base: number, from: number, to: number): string {
  const byte = (at: number): number => (blob[base + (at >> 2)] >>> ((at & 3) * 8)) & 0xff;
  let out = "";
  let i = from;
  while (i < to) {
    const b0 = byte(i);
    if (b0 < 0x80) {
      out += String.fromCharCode(b0);
      i += 1;
    } else if (b0 < 0xe0) {
      out += String.fromCharCode(((b0 & 0x1f) << 6) | (byte(i + 1) & 0x3f));
      i += 2;
    } else if (b0 < 0xf0) {
      out += String.fromCharCode(
        ((b0 & 0x0f) << 12) | ((byte(i + 1) & 0x3f) << 6) | (byte(i + 2) & 0x3f),
      );
      i += 3;
    } else {
      const point =
        ((b0 & 0x07) << 18) |
        ((byte(i + 1) & 0x3f) << 12) |
        ((byte(i + 2) & 0x3f) << 6) |
        (byte(i + 3) & 0x3f);
      const v = point - 0x10000;
      out += String.fromCharCode(0xd800 + (v >> 10), 0xdc00 + (v & 0x3ff));
      i += 4;
    }
  }
  return out;
}'''
assert old in s
s = s.replace(old, new)

old = '''  const argFacts = argumentFacts(
    { comments: strictComments, raws, strings, closes: closeLookup },
    length,
  );
  const nodes: Node[] = new Array(headCount);'''
new = '''  const argFacts: ArgFacts | undefined = small
    ? undefined
    : argumentFacts({ comments: strictComments, raws, strings, closes: closeLookup }, length);
  const nodes: Node[] = new Array(headCount);'''
assert old in s
s = s.replace(old, new)

old = '''  if (small) {
    const nameOffsets = words.subarray(nameOffsetsAt, nameOffsetsAt + nameCount + 1);
    const nameBytes = nameBytesOf(words, blobAt, blobLength);
    const frames = framesFromLex(
      words.subarray(frameAt, frameAt + frameCount * 4),
      nameOffsets,
      nameBytes,
    );
    const closers = words.subarray(closerAt, closerAt + closerCount);'''
new = '''  if (small) {
    const frames = framesFromLex(
      words,
      frameAt,
      frameCount,
      words,
      nameOffsetsAt,
      nameCount,
      words,
      blobAt,
      blobLength,
    );
    const closers = words.subarray(closerAt, closerAt + closerCount);'''
assert old in s
s = s.replace(old, new)

old = '''  const frameData = words.slice(frameAt, frameAt + frameCount * 4);
  const nameOffsets = words.slice(nameOffsetsAt, nameOffsetsAt + nameCount + 1);
  const nameBytes = nameBytesOf(words, blobAt, blobLength).slice();
  const closerData = words.slice(closerAt, closerAt + closerCount);'''
new = '''  const frameData = words.slice(frameAt, frameAt + frameCount * 4);
  const nameOffsets = words.slice(nameOffsetsAt, nameOffsetsAt + nameCount + 1);
  const blobWords = words.slice(blobAt, blobAt + ((blobLength + 3) >> 2));
  const closerData = words.slice(closerAt, closerAt + closerCount);'''
assert old in s
s = s.replace(old, new)

s = s.replace('''  demandFrames(scan, frameData, nameOffsets, nameBytes);''',
              '''  demandFrames(scan, frameData, nameOffsets, blobWords, blobLength);''')

# Replace framesFromLex and demandFrames
start = s.index("/** The frame objects from the module's frame records. */")
end = s.index("/** The close map from the module's close pairs. */")
new_frames = '''/** The frame objects from the module's frame records. */
function framesFromLex(
  data: Int32Array,
  dataAt: number,
  count: number,
  nameOffsets: Int32Array,
  offsetsAt: number,
  nameCount: number,
  blob: Int32Array,
  blobAt: number,
  blobLength: number,
): Frame[] {
  const names: (string | undefined)[] = new Array(nameCount);
  const nameOf = (index: number): string => {
    if (index < 0 || index >= nameCount) throw new Error("lexwasm: name index out of bounds");
    const held = names[index];
    if (held !== undefined) return held;
    const from = nameOffsets[offsetsAt + index];
    const to = nameOffsets[offsetsAt + index + 1];
    if (from < 0 || to < from || to > blobLength) {
      throw new Error("lexwasm: name slice out of bounds");
    }
    const value = to === from ? "" : nameFromUtf8(blob, blobAt, from, to);
    names[index] = value;
    return value;
  };
  const out: Frame[] = new Array(count);
  for (let i = 0; i < count; i++) {
    const at = dataAt + i * 4;
    out[i] = {
      open: data[at],
      close: data[at + 1],
      ctx: (data[at + 3] & 1) === 1 ? "code" : "content",
      name: nameOf(data[at + 2]),
    };
  }
  return out;
}

'''
s = s[:start] + new_frames + s[end:]

old = '''/** Make `scan.frames` answer from the module's records on first read. */
function demandFrames(scan: Scan, data: Int32Array, nameOffsets: Int32Array, nameBytes: Uint8Array): void {
  Object.defineProperty(scan, "frames", {
    configurable: true,
    enumerable: true,
    get(this: Scan) {
      const out = framesFromLex(data, nameOffsets, nameBytes);
      Object.defineProperty(this, "frames", {'''
new = '''/** Make `scan.frames` answer from the module's records on first read. */
function demandFrames(
  scan: Scan,
  data: Int32Array,
  nameOffsets: Int32Array,
  blob: Int32Array,
  blobLength: number,
): void {
  Object.defineProperty(scan, "frames", {
    configurable: true,
    enumerable: true,
    get(this: Scan) {
      const out = framesFromLex(
        data,
        0,
        data.length >> 2,
        nameOffsets,
        0,
        nameOffsets.length - 1,
        blob,
        0,
        blobLength,
      );
      Object.defineProperty(this, "frames", {'''
assert old in s
s = s.replace(old, new)
open(p, 'w').write(s)
print("ok")
