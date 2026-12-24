p = '~/.cache/ksav-crew/w-scan/ksav/app/src/spans.ts'
s = open(p).read()

s = s.replace('import { readLexWasm, type LexImage } from "./lexwasm";',
              'import { LEX_HEADER, readLexWasm, type LexImage } from "./lexwasm";')

# Replace the wasm decode helpers + scanFromImage block, keeping demandFrames/demandCloses/lazyWire.
start = s.index("// ------------------------------------------------- the wasm lexer's answer")
end = s.index("/** The frame objects from the module's frame records. */")
new_block = r'''// ------------------------------------------------- the wasm lexer's answer

/** The first word of a section, checked to lie inside the module's answer. */
function sectionAt(words: Int32Array, at: number, stride: number): number {
  const count = words[at];
  const offset = words[at + 1];
  if (count < 0 || offset < 0 || offset + count * stride > words.length) {
    throw new Error("lexwasm: section outside the answer");
  }
  return offset;
}

/** A range section of the wasm answer as comment objects (`to` bit 31: unterminated). */
function commentsFromLex(words: Int32Array, at: number, count: number, length: number): Comment[] {
  const out = new Array<Comment>(count);
  let previous = -1;
  for (let i = 0; i < count; i++) {
    const index = at + i * 2;
    const from = words[index];
    const raw = words[index + 1];
    const to = raw & 0x7fffffff;
    if (from < previous || to < from || to > length) {
      throw new Error("lexwasm: comment range out of bounds");
    }
    previous = from;
    out[i] = raw < 0 ? { from, to, unterminated: true } : { from, to };
  }
  return out;
}

/** A range section of the wasm answer as plain groups. */
function groupsFromLex(words: Int32Array, at: number, count: number, length: number): Group[] {
  const out = new Array<Group>(count);
  let previous = -1;
  for (let i = 0; i < count; i++) {
    const index = at + i * 2;
    const from = words[index];
    const to = words[index + 1];
    if (from < previous || to < from || to > length) {
      throw new Error("lexwasm: group range out of bounds");
    }
    previous = from;
    out[i] = { from, to };
  }
  return out;
}

/** The UTF-8 decoder for the module's interned names, made once. */
const NAME_DECODER = new TextDecoder();
const NO_BYTES = new Uint8Array(0);

/** A view of the module's name blob. */
function nameBytesOf(words: Int32Array, at: number, length: number): Uint8Array {
  if (length === 0) return NO_BYTES;
  return new Uint8Array(words.buffer, words.byteOffset + at * 4, length);
}

/**
 * The scan assembled straight from the wasm lexer's ABI-3 answer (#443).
 *
 * No intermediate wire objects and no second validating/copying pass: the
 * typed arrays the module wrote are read once into the scan's own facts, and
 * the node tree is built from the head records directly. The facts nobody
 * reads on the keystroke path -- the delimiter list, the frame list, the close
 * map, the node-start index, and the wire a splice splices -- are built on
 * first read out of small copied arrays, the way the TypeScript scanner built
 * its own delimiter list lazily (`delimits.ts`). A small document builds
 * everything eagerly: that is cheaper than dressing it in lazy accessors.
 */
function scanFromImage(text: string, image: LexImage): Scan {
  const length = text.length;
  const words = image.words;
  if (words[LEX_HEADER.textLength] !== length) throw new Error("lexwasm: text length does not match");
  const frameCount = words[LEX_HEADER.frameCount];
  const frameAt = sectionAt(words, LEX_HEADER.frameCount, 4);
  const closerCount = words[LEX_HEADER.closerCount];
  const closerAt = sectionAt(words, LEX_HEADER.closerCount, 1);
  const commentCount = words[LEX_HEADER.commentCount];
  const commentAt = sectionAt(words, LEX_HEADER.commentCount, 2);
  const strictCount = words[LEX_HEADER.strictCommentCount];
  const strictAt = sectionAt(words, LEX_HEADER.strictCommentCount, 2);
  const rawCount = words[LEX_HEADER.rawCount];
  const rawAt = sectionAt(words, LEX_HEADER.rawCount, 2);
  const stringCount = words[LEX_HEADER.stringCount];
  const stringAt = sectionAt(words, LEX_HEADER.stringCount, 2);
  const groupCount = words[LEX_HEADER.groupCount];
  const groupAt = sectionAt(words, LEX_HEADER.groupCount, 2);
  const closeCount = words[LEX_HEADER.closeCount];
  const closeAt = sectionAt(words, LEX_HEADER.closeCount, 2);
  const headCount = words[LEX_HEADER.headCount];
  const headAt = sectionAt(words, LEX_HEADER.headCount, 4);
  const nameCount = words[LEX_HEADER.nameCount];
  const nameOffsetsAt = words[LEX_HEADER.nameOffsetOffset];
  const blobLength = words[LEX_HEADER.nameBlobLength];
  const blobAt = words[LEX_HEADER.nameBlobOffset];
  if (nameCount < 0 || blobLength < 0 || nameOffsetsAt < 0 || blobAt < 0 ||
      nameOffsetsAt + nameCount + 1 > words.length || blobAt * 4 + blobLength > words.length * 4) {
    throw new Error("lexwasm: name table outside the answer");
  }

  const comments = commentsFromLex(words, commentAt, commentCount, length);
  const strictComments = commentsFromLex(words, strictAt, strictCount, length);
  const raws = commentsFromLex(words, rawAt, rawCount, length);
  const strings = groupsFromLex(words, stringAt, stringCount, length);
  const contentGroups = groupsFromLex(words, groupAt, groupCount, length);

  // Small documents are cheaper to build eagerly than to dress in four lazy
  // accessors and copy the sections out of the module's memory: a snippet has
  // a handful of facts (#443).
  const small = frameCount <= 256 && closeCount <= 256 && headCount <= 256 && closerCount <= 256;

  // The close pairs: a Map for a small document, a dense lookup for assembling
  // a big one (the Map is built only if somebody reads `scan.closes`).
  let closesMap: Map<number, number> | null = null;
  let closeLookup: Closes;
  let closeData: Int32Array | null = null;
  if (small) {
    closesMap = new Map<number, number>();
    for (let i = 0; i < closeCount; i++) {
      const open = words[closeAt + i * 2];
      const close = words[closeAt + i * 2 + 1];
      if (open < 0 || close <= open || close > length) {
        throw new Error("lexwasm: close pair out of bounds");
      }
      closesMap.set(open, close);
    }
    closeLookup = closesMap;
  } else {
    closeData = words.slice(closeAt, closeAt + closeCount * 2);
    const closeTable = new Int32Array(length + 1);
    for (let i = 0; i < closeData.length; i += 2) {
      const open = closeData[i];
      const close = closeData[i + 1];
      if (open < 0 || close <= open || close > length) {
        throw new Error("lexwasm: close pair out of bounds");
      }
      closeTable[open] = close;
    }
    closeLookup = {
      get(open: number): number | undefined {
        const close = closeTable[open];
        return close === 0 ? undefined : close;
      },
    };
  }

  let previousOpen = -1;
  for (let i = 0; i < frameCount; i++) {
    const at = frameAt + i * 4;
    const open = words[at];
    if (open <= previousOpen || words[at + 1] <= open || words[at + 1] > length) {
      throw new Error("lexwasm: frame out of bounds");
    }
    previousOpen = open;
  }
  for (let i = 0; i < closerCount; i++) {
    const packed = words[closerAt + i];
    if (packed < 0 || packed >> 1 >= length) throw new Error("lexwasm: closer out of bounds");
  }

  const argFacts = argumentFacts(
    { comments: strictComments, raws, strings, closes: closeLookup },
    length,
  );
  const nodes: Node[] = new Array(headCount);
  const byStart = small ? new Map<number, Node>() : null;
  let previousFrom = -1;
  for (let i = 0; i < headCount; i++) {
    const at = headAt + i * 4;
    const from = words[at];
    const nameFrom = words[at + 1];
    const nameTo = words[at + 2];
    const flags = words[at + 3];
    if (from <= previousFrom || nameFrom < from || nameTo <= nameFrom || nameTo > length) {
      throw new Error("lexwasm: head out of bounds");
    }
    previousFrom = from;
    const node = buildNode(
      text,
      from,
      nameFrom,
      nameTo,
      (flags & 1) === 1,
      (flags & 2) === 2 ? "code" : "content",
      closeLookup,
      argFacts,
    );
    nodes[i] = node;
    if (byStart !== null) byStart.set(node.from, node);
  }
  const roots: Node[] = [];
  contain(nodes, roots);
  tableParts(text, nodes, argFacts);

  if (small) {
    const nameOffsets = words.subarray(nameOffsetsAt, nameOffsetsAt + nameCount + 1);
    const nameBytes = nameBytesOf(words, blobAt, blobLength);
    const frames = framesFromLex(
      words.subarray(frameAt, frameAt + frameCount * 4),
      nameOffsets,
      nameBytes,
    );
    const closers = words.subarray(closerAt, closerAt + closerCount);
    const scan: Scan = {
      nodes,
      roots,
      comments: strictComments,
      recoveryComments: comments,
      delims: delimsOf({ frames, closers }, text),
      raws,
      strings,
      contentGroups,
      byStart: byStart as Map<number, Node>,
      closes: closesMap as Map<number, number>,
      frames,
      text,
    };
    WASM_SCAN.add(scan);
    return scan;
  }

  // The views die with the next scan, so the lazy facts keep copies.
  const frameData = words.slice(frameAt, frameAt + frameCount * 4);
  const nameOffsets = words.slice(nameOffsetsAt, nameOffsetsAt + nameCount + 1);
  const nameBytes = nameBytesOf(words, blobAt, blobLength).slice();
  const closerData = words.slice(closerAt, closerAt + closerCount);
  const scan: Scan = {
    nodes,
    roots,
    comments: strictComments,
    recoveryComments: comments,
    delims: [],
    raws,
    strings,
    contentGroups,
    byStart: new Map(),
    closes: new Map(),
    frames: [],
    text,
  };
  demandFrames(scan, frameData, nameOffsets, nameBytes);
  demandCloses(scan, closeData as Int32Array);
  demandByStart(scan);
  const bracketRecord = {
    get frames(): Frame[] {
      return scan.frames;
    },
    closers: closerData,
  } as RecordedBrackets;
  demandDelims(scan, bracketRecord, text);
  WASM_SCAN.add(scan);
  return scan;
}

'''
s = s[:start] + new_block + s[end:]

# framesFromLex: use shared decoder and no local decoder allocation
old_frames = '''function framesFromLex(data: Int32Array, nameOffsets: Int32Array, nameBytes: Uint8Array): Frame[] {
  const count = data.length >> 2;
  const names: (string | undefined)[] = new Array(nameOffsets.length - 1);
  let decoder: TextDecoder | null = null;
  const nameOf = (index: number): string => {
    if (index < 0 || index >= names.length) throw new Error("lexwasm: name index out of bounds");
    const held = names[index];
    if (held !== undefined) return held;
    const from = nameOffsets[index];
    const to = nameOffsets[index + 1];
    if (from < 0 || to < from || to > nameBytes.length) {
      throw new Error("lexwasm: name slice out of bounds");
    }
    const value = to === from ? "" : (decoder ??= new TextDecoder()).decode(nameBytes.subarray(from, to));
    names[index] = value;
    return value;
  };'''
new_frames = '''function framesFromLex(data: Int32Array, nameOffsets: Int32Array, nameBytes: Uint8Array): Frame[] {
  const count = data.length >> 2;
  const names: (string | undefined)[] = new Array(nameOffsets.length - 1);
  const nameOf = (index: number): string => {
    if (index < 0 || index >= names.length) throw new Error("lexwasm: name index out of bounds");
    const held = names[index];
    if (held !== undefined) return held;
    const from = nameOffsets[index];
    const to = nameOffsets[index + 1];
    if (from < 0 || to < from || to > nameBytes.length) {
      throw new Error("lexwasm: name slice out of bounds");
    }
    const value = to === from ? "" : NAME_DECODER.decode(nameBytes.subarray(from, to));
    names[index] = value;
    return value;
  };'''
assert old_frames in s
s = s.replace(old_frames, new_frames)
open(p, 'w').write(s)
print("ok")
