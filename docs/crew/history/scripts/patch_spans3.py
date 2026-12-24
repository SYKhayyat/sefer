p = '~/.cache/ksav-crew/w-scan/ksav/app/src/spans.ts'
s = open(p).read()

# 1. Replace SOURCE_OF / wireOf block
old = '''/** The wasm facts a scan's wire projection is built from, on the first splice. */
interface LexWireSource {
  headData: Int32Array;
  closeData: Int32Array;
}
const SOURCE_OF = new WeakMap<Scan, LexWireSource>();

/** A scan's wire facts: the stored ones, or a wasm scan's built on first ask. */
function wireOf(scan: Scan): ScanWire | undefined {
  const held = WIRE_OF.get(scan);
  if (held !== undefined) return held;
  const source = SOURCE_OF.get(scan);
  if (source === undefined) return undefined;
  const built = lazyWire(scan.text, scan, source.headData, source.closeData);
  SOURCE_OF.delete(scan);
  WIRE_OF.set(scan, built);
  return built;
}'''
new = '''/** Scans the wasm lexer built: their wire projection is derived on first ask. */
const WASM_SCAN = new WeakSet<Scan>();

/** A scan's wire facts: the stored ones, or a wasm scan's built on first ask. */
function wireOf(scan: Scan): ScanWire | undefined {
  const held = WIRE_OF.get(scan);
  if (held !== undefined) return held;
  if (!WASM_SCAN.has(scan)) return undefined;
  const built = lazyWire(scan);
  WIRE_OF.set(scan, built);
  return built;
}'''
assert old in s
s = s.replace(old, new)

# 2. Replace scanFromImage + helpers block (from commentsFromLex helper start through demandCloses? keep demandFrames/demandCloses, replace scanFromImage and lazyWire).
start = s.index("function scanFromImage(text: string, image: LexImage): Scan {")
end = s.index("/** The frame objects from the module's frame records. */")
new_scan = r'''function scanFromImage(text: string, image: LexImage): Scan {
  const length = text.length;
  if (image.textLength !== length) throw new Error("lexwasm: text length does not match");
  const comments = commentsFromLex(image.comments, length);
  const strictComments = commentsFromLex(image.strictComments, length);
  const raws = commentsFromLex(image.raws, length);
  const strings = groupsFromLex(image.strings, length);
  const contentGroups = groupsFromLex(image.contentGroups, length);

  // Small documents are cheaper to build eagerly than to dress in four lazy
  // accessors and copy the sections out of the module's memory: a snippet has
  // a handful of facts (#443).
  const small =
    image.frames.length <= 1024 &&
    image.closes.length <= 512 &&
    image.heads.length <= 1024 &&
    image.closers.length <= 512;

  // The close pairs: a Map for a small document, a dense lookup for assembling
  // a big one (the Map is built only if somebody reads `scan.closes`).
  let closesMap: Map<number, number> | null = null;
  let closeLookup: Closes;
  let closeData: Int32Array | null = null;
  if (small) {
    closesMap = new Map<number, number>();
    const pairs = image.closes;
    for (let i = 0; i < pairs.length; i += 2) {
      const open = pairs[i];
      const close = pairs[i + 1];
      if (open < 0 || close <= open || close > length) {
        throw new Error("lexwasm: close pair out of bounds");
      }
      closesMap.set(open, close);
    }
    closeLookup = closesMap;
  } else {
    closeData = image.closes.slice();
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
  for (let i = 0; i < image.frames.length; i += 4) {
    const open = image.frames[i];
    if (open <= previousOpen || image.frames[i + 1] <= open || image.frames[i + 1] > length) {
      throw new Error("lexwasm: frame out of bounds");
    }
    previousOpen = open;
  }
  for (let i = 0; i < image.closers.length; i++) {
    const packed = image.closers[i];
    if (packed < 0 || packed >> 1 >= length) throw new Error("lexwasm: closer out of bounds");
  }

  const argFacts = argumentFacts(
    { comments: strictComments, raws, strings, closes: closeLookup },
    length,
  );
  const headData = image.heads;
  const headCount = headData.length >> 2;
  const nodes: Node[] = new Array(headCount);
  const byStart = small ? new Map<number, Node>() : null;
  let previousFrom = -1;
  for (let i = 0; i < headCount; i++) {
    const at = i * 4;
    const from = headData[at];
    const nameFrom = headData[at + 1];
    const nameTo = headData[at + 2];
    const flags = headData[at + 3];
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
    const frames = framesFromLex(image.frames, image.nameOffsets, image.nameBytes);
    const scan: Scan = {
      nodes,
      roots,
      comments: strictComments,
      recoveryComments: comments,
      delims: delimsOf({ frames, closers: image.closers }, text),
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
  const frameData = image.frames.slice();
  const nameOffsets = image.nameOffsets.slice();
  const nameBytes = image.nameBytes.slice();
  const closerData = image.closers.slice();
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
s = s[:start] + new_scan + s[end:]

# 3. Replace lazyWire
start = s.index("/** The wire projection a splice needs, built from a wasm scan's facts on first read. */")
end = s.index("function scanUncached(text: string): Scan {")
new_wire = r'''/** The wire projection a splice needs, built from a wasm scan's facts on first read. */
function lazyWire(scan: Scan): ScanWire {
  let delims: Delimiter[] | null = null;
  let heads: Head[] | null = null;
  let closes: [number, number][] | null = null;
  return {
    version: 1,
    text_length: scan.text.length,
    get delims(): Delimiter[] {
      return (delims ??= scan.delims);
    },
    comments: scan.recoveryComments,
    strictComments: scan.comments,
    raws: scan.raws,
    strings: scan.strings,
    contentGroups: scan.contentGroups,
    get closes(): [number, number][] {
      if (closes === null) closes = [...scan.closes];
      return closes;
    },
    get heads(): Head[] {
      if (heads === null) {
        // One node per head record, in the same order (`assembleScan`).
        heads = scan.nodes.map((node) => ({
          from: node.from,
          nameFrom: node.nameFrom,
          nameTo: node.nameTo,
          hash: node.hash,
          ctx: node.ctx,
        }));
      }
      return heads;
    },
    get frames(): Frame[] {
      return scan.frames;
    },
  };
}

'''
s = s[:start] + new_wire + s[end:]
open(p, 'w').write(s)
print("ok")
