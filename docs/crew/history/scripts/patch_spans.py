p = '~/.cache/ksav-crew/w-scan/ksav/app/src/spans.ts'
s = open(p).read()

s = s.replace('''interface ArgFacts {
  closes: Map<number, number>;''', '''/** What assembly asks of the close pairs: opener position to closer position. */
interface Closes {
  get(open: number): number | undefined;
}

interface ArgFacts {
  closes: Closes;''')

s = s.replace('''function argumentFacts(facts: Pick<AssemblyLex, "comments" | "raws" | "strings" | "closes">, length: number): ArgFacts {''',
'''function argumentFacts(
  facts: { comments: Comment[]; raws: Comment[]; strings: Group[]; closes: Closes },
  length: number,
): ArgFacts {''')
s = s.replace("function classify(text: string, node: Node, closes: Map<number, number>, facts?: ArgFacts): void {",
              "function classify(text: string, node: Node, closes: Closes, facts?: ArgFacts): void {")
s = s.replace("function readColumns(text: string, node: Node, closes: Map<number, number>, facts?: ArgFacts): void {",
              "function readColumns(text: string, node: Node, closes: Closes, facts?: ArgFacts): void {")
s = s.replace('''  hash: boolean,
  ctx: Ctx,
  closes: Map<number, number>,
  preparedArgs?: ArgFacts,
): Node {''', '''  hash: boolean,
  ctx: Ctx,
  closes: Closes,
  preparedArgs?: ArgFacts,
): Node {''')

start = s.index("// ------------------------------------------------- the wasm lexer's answer")
end = s.index("function scanUncached(text: string): Scan {")
new_block = r'''// ------------------------------------------------- the wasm lexer's answer

/** A range section of the wasm answer as comment objects (`to` bit 31: unterminated). */
function commentsFromLex(data: Int32Array, length: number): Comment[] {
  const count = data.length >> 1;
  const out = new Array<Comment>(count);
  let previous = -1;
  for (let i = 0; i < count; i++) {
    const from = data[i + i];
    const raw = data[i + i + 1];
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
function groupsFromLex(data: Int32Array, length: number): Group[] {
  const count = data.length >> 1;
  const out = new Array<Group>(count);
  let previous = -1;
  for (let i = 0; i < count; i++) {
    const from = data[i + i];
    const to = data[i + i + 1];
    if (from < previous || to < from || to > length) {
      throw new Error("lexwasm: group range out of bounds");
    }
    previous = from;
    out[i] = { from, to };
  }
  return out;
}

/**
 * The scan assembled straight from the wasm lexer's ABI-2 answer (#443).
 *
 * No intermediate wire objects and no second validating/copying pass: the
 * typed arrays the module wrote are read once into the scan's own facts, and
 * the node tree is built from the head records directly. The facts nobody
 * reads on the keystroke path -- the delimiter list, the frame list, the close
 * map, the node-start index, and the wire a splice splices -- are built on
 * first read out of small copied typed arrays, the way the TypeScript scanner
 * built its own delimiter list lazily (`delimits.ts`).
 */
function scanFromImage(text: string, image: LexImage): Scan {
  const length = text.length;
  if (image.textLength !== length) throw new Error("lexwasm: text length does not match");
  const comments = commentsFromLex(image.comments, length);
  const strictComments = commentsFromLex(image.strictComments, length);
  const raws = commentsFromLex(image.raws, length);
  const strings = groupsFromLex(image.strings, length);
  const contentGroups = groupsFromLex(image.contentGroups, length);

  // The close pairs, as a dense lookup for assembly and a copied pair list for
  // the map and the wire when a consumer asks.
  const closeData = image.closes.slice();
  const closeTable = new Int32Array(length + 1);
  for (let i = 0; i < closeData.length; i += 2) {
    const open = closeData[i];
    const close = closeData[i + 1];
    if (open < 0 || close <= open || close > length) {
      throw new Error("lexwasm: close pair out of bounds");
    }
    closeTable[open] = close;
  }
  const closeLookup: Closes = {
    get(open: number): number | undefined {
      const close = closeTable[open];
      return close === 0 ? undefined : close;
    },
  };

  // Validate the frame records now (cheap arithmetic) and build the objects
  // only if somebody reads `scan.frames`.
  const frameData = image.frames.slice();
  let previousOpen = -1;
  for (let i = 0; i < frameData.length; i += 4) {
    const open = frameData[i];
    if (open <= previousOpen || frameData[i + 1] <= open || frameData[i + 1] > length) {
      throw new Error("lexwasm: frame out of bounds");
    }
    previousOpen = open;
  }
  const nameOffsets = image.nameOffsets.slice();
  const nameBytes = image.nameBytes.slice();

  const argFacts = argumentFacts(
    { comments: strictComments, raws, strings, closes: closeLookup },
    length,
  );
  const headData = image.heads.slice();
  const headCount = headData.length >> 2;
  const nodes: Node[] = new Array(headCount);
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
    nodes[i] = buildNode(
      text,
      from,
      nameFrom,
      nameTo,
      (flags & 1) === 1,
      (flags & 2) === 2 ? "code" : "content",
      closeLookup,
      argFacts,
    );
  }
  const roots: Node[] = [];
  contain(nodes, roots);
  tableParts(text, nodes, argFacts);

  const closerData = image.closers.slice();
  for (let i = 0; i < closerData.length; i++) {
    const packed = closerData[i];
    if (packed < 0 || packed >> 1 >= length) throw new Error("lexwasm: closer out of bounds");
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
  WIRE_OF.set(scan, lazyWire(text, scan, headData, closeData));
  return scan;
}

/** Make `scan.frames` answer from the module's records on first read. */
function demandFrames(scan: Scan, data: Int32Array, nameOffsets: Int32Array, nameBytes: Uint8Array): void {
  Object.defineProperty(scan, "frames", {
    configurable: true,
    enumerable: true,
    get(this: Scan) {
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

/** Make `scan.closes` answer from the module's close pairs on first read. */
function demandCloses(scan: Scan, pairs: Int32Array): void {
  Object.defineProperty(scan, "closes", {
    configurable: true,
    enumerable: true,
    get(this: Scan) {
      const built = new Map<number, number>();
      for (let i = 0; i < pairs.length; i += 2) built.set(pairs[i], pairs[i + 1]);
      Object.defineProperty(this, "closes", {
        configurable: true,
        enumerable: true,
        writable: true,
        value: built,
      });
      return built;
    },
  });
}

/** The wire projection a splice needs, built from a wasm scan's facts on first read. */
function lazyWire(text: string, scan: Scan, headData: Int32Array, closeData: Int32Array): ScanWire {
  let delims: Delimiter[] | null = null;
  let heads: Head[] | null = null;
  let closes: [number, number][] | null = null;
  return {
    version: 1,
    text_length: text.length,
    get delims(): Delimiter[] {
      return (delims ??= scan.delims);
    },
    comments: scan.recoveryComments,
    strictComments: scan.comments,
    raws: scan.raws,
    strings: scan.strings,
    contentGroups: scan.contentGroups,
    get closes(): [number, number][] {
      if (closes === null) {
        closes = new Array(closeData.length >> 1);
        for (let i = 0; i < closes.length; i++) closes[i] = [closeData[i + i], closeData[i + i + 1]];
      }
      return closes;
    },
    get heads(): Head[] {
      if (heads === null) {
        const count = headData.length >> 2;
        heads = new Array<Head>(count);
        for (let i = 0; i < count; i++) {
          const at = i * 4;
          const flags = headData[at + 3];
          heads[i] = {
            from: headData[at],
            nameFrom: headData[at + 1],
            nameTo: headData[at + 2],
            hash: (flags & 1) === 1,
            ctx: (flags & 2) === 2 ? "code" : "content",
          };
        }
      }
      return heads;
    },
    get frames(): Frame[] {
      return scan.frames;
    },
  };
}

'''
s = s[:start] + new_block + s[end:]
open(p, 'w').write(s)
print("ok")
