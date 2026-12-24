p = '~/.cache/ksav-crew/w-scan/ksav/app/src/spans.ts'
s = open(p).read()

# 1. scanBy: attempt the windowed rescan before a whole scan; restore RESUME
old = '''function scanBy(text: string): Scan {
  if (INSTALLED?.text === text) return INSTALLED;
  for (let i = 0; i < CACHE.length; i++) {
    if (CACHE[i].text === text) {
      // Most-recent last, so the eviction below drops the coldest entry.
      const hit = CACHE.splice(i, 1)[0];
      CACHE.push(hit);
      return hit;
    }
  }'''
new = '''function scanBy(text: string): Scan {
  if (INSTALLED?.text === text) {
    if (text.length >= INCREMENTAL_FROM) RESUME = INSTALLED;
    return INSTALLED;
  }
  for (let i = 0; i < CACHE.length; i++) {
    if (CACHE[i].text === text) {
      // Most-recent last, so the eviction below drops the coldest entry.
      const hit = CACHE.splice(i, 1)[0];
      CACHE.push(hit);
      if (text.length >= INCREMENTAL_FROM) RESUME = hit;
      return hit;
    }
  }'''
assert old in s
s = s.replace(old, new)

old = '''  // The engine's stateful scan owns the document's answer (#238): the mirror
  // installs what the engine answered (or the splice carried across the
  // keystroke). What is left for a text no answer is held for -- a snippet, a
  // title, the frame before the engine replied, a unit test with no backend --
  // is the engine's lexer compiled to wasm (#443).
  const fresh = scanThroughWasm(text);
  SCAN_MISSES++;
  CACHE.push(fresh);
  if (CACHE.length > CACHE_SIZE) CACHE.shift();
  return fresh;
}'''
new = '''  // The engine's stateful scan owns the document's answer (#238): the mirror
  // installs what the engine answered (or the splice carried across the
  // keystroke). What is left for a text no answer is held for -- a snippet, a
  // title, the frame before the engine replied, a unit test with no backend --
  // is the engine's lexer compiled to wasm (#443), with the same windowed
  // rescan the engine makes: an edit of a large document rescans the stretch
  // between two line boundaries its facts do not cross.
  const resumed = rescan(text);
  if (resumed === null) SCAN_MISSES++;
  const fresh = resumed ?? scanThroughWasm(text);
  CACHE.push(fresh);
  if (CACHE.length > CACHE_SIZE) CACHE.shift();
  if (text.length >= INCREMENTAL_FROM) RESUME = fresh;
  return fresh;
}

/**
 * The scan the next edit is scanned from: the last one asked for whose text is
 * long enough to be edited incrementally.
 *
 * Not simply the last one asked for. The memo above is shared with every
 * small string anything scans — a note's words for a pane, a title, a cell —
 * and one of those between two keystrokes would make the second keystroke an
 * "edit" of a title: the whole document scanned as the changed stretch.
 */
let RESUME: Scan | null = null;

/**
 * Below this a whole scan is cheaper than finding the edit. Measured at the
 * crossover: a 16 KB document scans in well under a millisecond.
 */
const INCREMENTAL_FROM = 16_384;'''
assert old in s
s = s.replace(old, new)

# 2. rememberScan: RESUME on installed large scans
s = s.replace('''function rememberScan(scan: Scan): void {
  INSTALLED = scan;
  CACHE.push(scan);
  if (CACHE.length > CACHE_SIZE) CACHE.shift();
}''', '''function rememberScan(scan: Scan): void {
  INSTALLED = scan;
  CACHE.push(scan);
  if (CACHE.length > CACHE_SIZE) CACHE.shift();
  if (scan.text.length >= INCREMENTAL_FROM) RESUME = scan;
}''')

# 3. clearScanCache: RESUME = null
s = s.replace('''  INSTALLED = null;
  KEYED = new WeakMap();''', '''  INSTALLED = null;
  RESUME = null;
  KEYED = new WeakMap();''')

# 4. insert rescan + windowWire before ScanEdit doc
anchor = '''/**
 * What an incremental scan is, said of the scan it was made from: the same
 * scan with the stretch `[head, tail)` of its text scanned again, and
 * everything from `tail` on moved by `delta`. Both ends are line starts, and no
 * call, comment or group crosses either.
 */'''
rescan = '''/** A scan's facts in the version-one wire shape a splice works over. */
function windowWire(scan: Scan): ScanWire {
  return {
    version: 1,
    text_length: scan.text.length,
    delims: scan.delims,
    comments: scan.recoveryComments,
    strictComments: scan.comments,
    raws: scan.raws,
    strings: scan.strings,
    contentGroups: scan.contentGroups,
    closes: [...scan.closes],
    heads: scan.nodes.map((node) => ({
      from: node.from,
      nameFrom: node.nameFrom,
      nameTo: node.nameTo,
      hash: node.hash,
      ctx: node.ctx,
    })),
    frames: scan.frames,
  };
}

/**
 * The scan of `text`, from the most recent scan and a wasm scan of only the
 * stretch the edit touched — or null, to scan it whole.
 *
 * The same window the engine's stateful scan chooses (`scandoc.rs`): from the
 * line start before the edit to the line end after it, when no fact of the old
 * scan crosses either boundary and the window's own facts do not run off its
 * edge. The window's answer is spliced onto the previous scan by
 * `spliceScan`, the same client half the engine's window answers go through.
 */
function rescan(text: string): Scan | null {
  if (text.length < INCREMENTAL_FROM) return null;
  const was = RESUME;
  const oldWire = was && wireOf(was);
  if (!was || !oldWire) return null;
  const old = was.text;

  // The edit: what is left between the longest common prefix and suffix.
  const room = Math.min(old.length, text.length);
  const delta = text.length - old.length;
  let p = 0;
  while (p < room && old.charCodeAt(p) === text.charCodeAt(p)) p++;
  // The suffix by native comparison of ever longer tails first: a keystroke
  // near the top would otherwise walk the whole rest of the document in a
  // `charCodeAt` loop.
  let q = 0;
  for (let m = 16; ; m *= 2) {
    const a = p + m;
    const b = a + delta;
    if (a >= old.length || b >= text.length) break;
    if (b >= p && old.slice(a) === text.slice(b)) {
      q = old.length - a;
      break;
    }
  }
  while (q < room - p && old.charCodeAt(old.length - 1 - q) === text.charCodeAt(text.length - 1 - q)) q++;

  // From the last line start before the edit to the first line end after it.
  const oldEnd = old.length - q;
  const head = p === 0 ? 0 : old.lastIndexOf("\\n", p - 1) + 1;
  const newline = old.indexOf("\\n", oldEnd);
  const tail = newline < 0 ? old.length : newline + 1;
  const shift = delta;
  const insert = text.slice(p, text.length - q);
  const winText = old.slice(head, p) + insert + old.slice(oldEnd, tail);
  const reachesEnd = head + winText.length === text.length;

  const crosses = (a: number, b: number): boolean =>
    a < tail && b > head && !(a >= head && b <= tail);
  const unsafe =
    oldWire.frames.some((f) => crosses(f.open, f.close)) ||
    oldWire.comments.some((r) => crosses(r.from, r.to)) ||
    oldWire.strictComments.some((r) => crosses(r.from, r.to)) ||
    oldWire.raws.some((r) => crosses(r.from, r.to)) ||
    oldWire.strings.some((r) => crosses(r.from, r.to)) ||
    oldWire.contentGroups.some((r) => crosses(r.from, r.to)) ||
    oldWire.closes.some(([a, b]) => crosses(a, b)) ||
    oldWire.heads.some((h) => crosses(h.from, h.nameTo));
  if (unsafe) return null;

  const win = scanThroughWasm(winText);
  const winWire = windowWire(win);
  const openEnded =
    winWire.comments.some((c) => c.unterminated === true) ||
    winWire.raws.some((r) => r.unterminated === true) ||
    winWire.strings.some((s) => s.to >= winText.length) ||
    winWire.frames.some((f) => f.close >= winText.length);
  if (!reachesEnd && openEnded) return null;

  const answer: ScanChanged = {
    changed: true,
    version: 1,
    text_length: text.length,
    head,
    tail,
    shift,
    window: winWire,
  };
  return spliceScan(was, answer, text);
}

''' + anchor
assert anchor in s
s = s.replace(anchor, rescan, 1)
open(p, 'w').write(s)
print("ok")
