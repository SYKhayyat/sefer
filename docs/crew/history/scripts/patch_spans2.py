p = '~/.cache/ksav-crew/w-scan/ksav/app/src/spans.ts'
s = open(p).read()

s = s.replace('import { delimsOfLex, demandDelims, type RecordedBrackets } from "./delimits";',
              'import { delimsOf, delimsOfLex, demandDelims, type RecordedBrackets } from "./delimits";')

s = s.replace('''/** The wire facts each scan was assembled from, when the engine supplied them. */
const WIRE_OF = new WeakMap<Scan, ScanWire>();''', '''/** The wire facts each scan was assembled from, when the engine supplied them. */
const WIRE_OF = new WeakMap<Scan, ScanWire>();

/** The wasm facts a scan's wire projection is built from, on the first splice. */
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
}''')

s = s.replace('''function spliceScan(old: Scan, answer: ScanChanged, newText: string): Scan | null {
  const oldWire = WIRE_OF.get(old);''', '''function spliceScan(old: Scan, answer: ScanChanged, newText: string): Scan | null {
  const oldWire = wireOf(old);''')
s = s.replace('''    const wire = WIRE_OF.get(scan);
    if (!wire || editTouchesMarkup(wire, scan.nodes, a, b)) return false;''', '''    const wire = wireOf(scan);
    if (!wire || editTouchesMarkup(wire, scan.nodes, a, b)) return false;''')

# Replace from the argFacts line through the end of scanFromImage and the demandFrames helper.
start = s.index("  const argFacts = argumentFacts(")
end = s.index("/** Make `scan.closes` answer from the module's close pairs on first read. */")
new = r'''  const argFacts = argumentFacts(
    { comments: strictComments, raws, strings, closes: closeLookup },
    length,
  );
  const headData = image.heads.slice();
  const headCount = headData.length >> 2;
  const closerData = image.closers.slice();
  for (let i = 0; i < closerData.length; i++) {
    const packed = closerData[i];
    if (packed < 0 || packed >> 1 >= length) throw new Error("lexwasm: closer out of bounds");
  }
  // Small documents are cheaper to build eagerly than to dress in four lazy
  // accessors: `Object.defineProperty` costs more than the handful of facts a
  // snippet has (#443).
  const small =
    frameData.length <= 1024 &&
    closeData.length <= 512 &&
    headData.length <= 1024 &&
    closerData.length <= 512;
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
    const frames = framesFromLex(frameData, nameOffsets, nameBytes);
    const closes = closesFromPairs(closeData);
    const scan: Scan = {
      nodes,
      roots,
      comments: strictComments,
      recoveryComments: comments,
      delims: delimsOf({ frames, closers: closerData }, text),
      raws,
      strings,
      contentGroups,
      byStart: byStart as Map<number, Node>,
      closes,
      frames,
      text,
    };
    SOURCE_OF.set(scan, { headData, closeData });
    return scan;
  }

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
  demandCloses(scan, closeData);
  demandByStart(scan);
  const bracketRecord = {
    get frames(): Frame[] {
      return scan.frames;
    },
    closers: closerData,
  } as RecordedBrackets;
  demandDelims(scan, bracketRecord, text);
  SOURCE_OF.set(scan, { headData, closeData });
  return scan;
}

/** The frame objects from the module's frame records. */
function framesFromLex(data: Int32Array, nameOffsets: Int32Array, nameBytes: Uint8Array): Frame[] {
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
  };
  const out: Frame[] = new Array(count);
  for (let i = 0; i < count; i++) {
    const at = i * 4;
    out[i] = {
      open: data[at],
      close: data[at + 1],
      ctx: (data[at + 3] & 1) === 1 ? "code" : "content",
      name: nameOf(data[at + 2]),
    };
  }
  return out;
}

/** The close map from the module's close pairs. */
function closesFromPairs(pairs: Int32Array): Map<number, number> {
  const built = new Map<number, number>();
  for (let i = 0; i < pairs.length; i += 2) built.set(pairs[i], pairs[i + 1]);
  return built;
}

/** Make `scan.frames` answer from the module's records on first read. */
function demandFrames(scan: Scan, data: Int32Array, nameOffsets: Int32Array, nameBytes: Uint8Array): void {
  Object.defineProperty(scan, "frames", {
    configurable: true,
    enumerable: true,
    get(this: Scan) {
      const out = framesFromLex(data, nameOffsets, nameBytes);
      Object.defineProperty(this, "frames", {
        configurable: true,
        enumerable: true,
        writable: true,
        value: out,
      });
      return out;
    },
  });
}

'''
s = s[:start] + new + s[end:]

s = s.replace('''function demandCloses(scan: Scan, pairs: Int32Array): void {
  Object.defineProperty(scan, "closes", {
    configurable: true,
    enumerable: true,
    get(this: Scan) {
      const built = new Map<number, number>();
      for (let i = 0; i < pairs.length; i += 2) built.set(pairs[i], pairs[i + 1]);
      Object.defineProperty(this, "closes", {''', '''function demandCloses(scan: Scan, pairs: Int32Array): void {
  Object.defineProperty(scan, "closes", {
    configurable: true,
    enumerable: true,
    get(this: Scan) {
      const built = closesFromPairs(pairs);
      Object.defineProperty(this, "closes", {''')

open(p, 'w').write(s)
print("ok")
