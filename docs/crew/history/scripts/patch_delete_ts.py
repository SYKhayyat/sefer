p = '~/.cache/ksav-crew/w-scan/ksav/app/src/spans.ts'
s = open(p).read()

def cut(start_marker, end_marker, replacement, keep_end=True):
    global s
    a = s.index(start_marker)
    b = s.index(end_marker, a)
    s = s[:a] + replacement + (s[b:] if keep_end else s[b + len(end_marker):])

# 1. CODE_KEYWORDS block (lexer-only)
a = s.index("/**\n * Keywords after which Typst is in code mode")
b = s.index("/** Nothing runs up to this bracket. */", a)
s = s[:a] + s[b:]

# 2. Resume / LexOpts / lexCore / Lex cache / lexical / scanWire
a = s.index("/**\n * Lex again from a safe newline")
b = s.index("/** The wire facts each scan was assembled from", a)
s = s[:a] + '''/** Actual full lexer passes, including the exceptional recovery pass. */
let LEX_PASSES = 0;
export function lexPassCount(): number { return LEX_PASSES; }

''' + s[b:]

# 3. scan / scanLexed / scanBy / RESUME -> wasm-only
a = s.index("export function scan(text: string): Scan {")
b = s.index("const CACHE_SIZE = 4;", a)
new_scan = '''export function scan(text: string): Scan {
  return scanBy(text);
}

/** One whole-document scan through the wasm lexer, or a thrown error. */
function scanThroughWasm(text: string): Scan {
  const fresh = readLexWasm(text, (image) => scanFromImage(text, image));
  if (fresh === null) {
    throw new Error(`the lexer module could not scan the text: ${lexWasmError() ?? "not installed"}`);
  }
  return fresh;
}

function scanBy(text: string): Scan {
  if (INSTALLED?.text === text) return INSTALLED;
  for (let i = 0; i < CACHE.length; i++) {
    if (CACHE[i].text === text) {
      // Most-recent last, so the eviction below drops the coldest entry.
      const hit = CACHE.splice(i, 1)[0];
      CACHE.push(hit);
      return hit;
    }
  }
  // An edit of the text just held: carry the facts across the changed stretch
  // before falling back to a whole-document scan. The mirror does the same on
  // each update; doing it here as well keeps a reader that asks between the
  // keystroke and the plugin's update on the carried splice rather than on a
  // whole scan.
  if (INSTALLED && INSTALLED.text !== text) {
    const before = INSTALLED.text;
    const room = Math.min(before.length, text.length);
    let p = 0;
    while (p < room && before.charCodeAt(p) === text.charCodeAt(p)) p++;
    let q = 0;
    while (q < room - p && before.charCodeAt(before.length - 1 - q) === text.charCodeAt(text.length - 1 - q)) q++;
    const insert = text.slice(p, text.length - q);
    if (carryScan(before, [{ from: p, to: before.length - q, insert }], text)) {
      const carried = cachedScan(text);
      if (carried) return carried;
    }
  }
  // The engine's stateful scan owns the document's answer (#238): the mirror
  // installs what the engine answered (or the splice carried across the
  // keystroke). What is left for a text no answer is held for -- a snippet, a
  // title, the frame before the engine replied, a unit test with no backend --
  // is the engine's lexer compiled to wasm (#443).
  const fresh = scanThroughWasm(text);
  SCAN_MISSES++;
  CACHE.push(fresh);
  if (CACHE.length > CACHE_SIZE) CACHE.shift();
  return fresh;
}

'''
s = s[:a] + new_scan + s[b:]

# 4. assembleScan: remove dead closers branch and AssemblyLex fields
s = s.replace('''  /** Present when the lex came off the wire; the scanner's own lexes carry `closers`. */
  closers?: number[];
  /** Delimiters supplied *whole* by a caller that has them already (`hydrateScan`). */
  delims?: Delimiter[];
''', '')
s = s.replace('''  if (!suppliedDelims && lex.closers) demandDelims(scan, lex as { frames: Frame[]; closers: number[] }, text);
''', '')

# 5. lexPasses count from the wasm header in scanFromImage
s = s.replace('''  if (words[LEX_HEADER.textLength] !== length) throw new Error("lexwasm: text length does not match");
''', '''  if (words[LEX_HEADER.textLength] !== length) throw new Error("lexwasm: text length does not match");
  LEX_PASSES += words[LEX_HEADER.passes];
''')

# 6. scanUncached / scanFromScratch / recoveryLex and the edit comment + constants
a = s.index("function scanUncached(text: string): Scan {")
b = s.index("/** The first index whose key is at least `at`, in a list sorted by key. */", a)
new_from_scratch = '''/**
 * The scan of `text` from nothing, reading and writing no cache — the oracle
 * the splice is held to, and the scan of a string that is not a document
 * (`plaintext.ts::plainTextApart`).
 */
export function scanFromScratch(text: string): Scan {
  return scanThroughWasm(text);
}

// ---------------------------------------------------------------- an edit
//
// #238. The stateful engine scan answers each edit with the window it rescanned
// (`scandoc.rs`), and `applyScanEdit` below splices that answer onto the scan it
// was made from. A scan made here from nothing has no window to splice; an edit
// of it is scanned whole unless the engine holds the document.

'''
s = s[:a] + new_from_scratch + s[b:]

# 7. delete ident and splice / spliceLex / spliceFrames, keeping demandByStart
a = s.index("const ident = (n: number) => n;")
b = s.index("/**\n * `byStart`, built when first read:", a)
s = s[:a] + s[b:]

# 8. delete rescan, keeping ScanEdit
a = s.index("/**\n * The scan of `text`, from the most recent scan and a lex of only the part of")
b = s.index("/**\n * What an incremental scan is, said of the scan it was made from:", a)
s = s[:a] + s[b:]

# 9. rememberScan / clearScanCache: drop RESUME and LEX_CACHE
s = s.replace("  if (scan.text.length >= INCREMENTAL_FROM) RESUME = scan;\n", "")
s = s.replace("  LEX_CACHE.length = 0;\n", "")
s = s.replace("  RESUME = null;\n", "")

# 10. delimiters(text)
a = s.index("export function delimiters(text: string): Delimiters {")
b = s.index("/** The delimiters of a CodeMirror document, paying for its text at most once. */", a)
s = s[:a] + '''export function delimiters(text: string): Delimiters {
  const held = cachedScan(text) ?? scan(text);
  return { delims: held.delims, comments: held.recoveryComments };
}

''' + s[b:]

# 11. imports: delimsOfLex no longer used, lexWasmError needed
s = s.replace('import { delimsOf, delimsOfLex, demandDelims, type RecordedBrackets } from "./delimits";',
              'import { delimsOf, demandDelims, type RecordedBrackets } from "./delimits";')
s = s.replace('import { LEX_HEADER, readLexWasm, type LexImage } from "./lexwasm";',
              'import { LEX_HEADER, lexWasmError, readLexWasm, type LexImage } from "./lexwasm";')

open(p, 'w').write(s)
print("spans ok")
