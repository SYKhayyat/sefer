# emit-scan-oracle.mjs
p = '~/.cache/ksav-crew/w-scan/ksav/app/tools/emit-scan-oracle.mjs'
s = open(p).read()
s = s.replace('import { ENGINE, SRC } from "./paths.mjs";', 'import { ENGINE, SRC } from "./paths.mjs";\nimport { serviceOf } from "./scanwire.mjs";')
s = s.replace('const { scan, scanWire, ctxAt } = await load("spans");', 'const { scan, ctxAt } = await load("spans");')
s = s.replace('    service: scanWire(text),', '    service: serviceOf(s),')
open(p, 'w').write(s)

# measure-lexwasm.mjs: rewrite for wasm-only measurement
p = '~/.cache/ksav-crew/w-scan/ksav/app/tools/measure-lexwasm.mjs'
s = open(p).read()
s = s.replace('''// Reports: module size (raw and gzip), compile + instantiate time on the main
// thread, and scan time for a snippet and a sefer-size document, for
//   - the raw wasm call (UTF-8 encode + scan + typed-array views)
//   - the full synchronous scan: TS `scan` vs the wasm answer assembled straight
//     into the Scan (`spans.scanLexed`)
//   - the switched caller end to end: `plainText` local vs through the module''',
'''// Reports: module size (raw and gzip), compile + instantiate time on the main
// thread, and scan time for a snippet and a sefer-size document, for
//   - the raw wasm call (UTF-8 encode + scan + typed-array views)
//   - a full synchronous `scan` (cache cleared)
//   - `plainText`, which scans and strips the markup
//
// The TypeScript scanner this was first measured against is gone (#443); the
// facts a scan carries are checked equal to a scan from nothing before any
// timing.''')
s = s.replace('import { SEFER_810 } from "./seferfixture.mjs";', 'import { SEFER_810 } from "./seferfixture.mjs";\nimport { serviceOf } from "./scanwire.mjs";')
a = s.index("/** The version-1 facts a Scan carries, in the engine wire's shape. */")
b = s.index('const bytes = readFileSync(WASM);')
s = s[:a] + s[b:]
a = s.index('const app = await loadMany(["spans", "lexwasm", "plaintext"]);')
new_tail = '''const app = await loadMany(["spans", "lexwasm", "plaintext"]);
const spans = app.spans;
const lex = app.lexwasm;
const plaintext = app.plaintext;

// Parity before timing: a cache miss and a scan from nothing must agree, and
// `plainText` must be the words of the scan it made.
for (const [name, text] of [["snippet", SNIPPET], ["sefer", SEFER_810]]) {
  spans.clearScanCache();
  const fresh = spans.scan(text);
  const scratch = spans.scanFromScratch(text);
  const factsSame = isDeepStrictEqual(serviceOf(fresh), serviceOf(scratch));
  const plainSame = plaintext.plainText(text) === plaintext.plainTextIn(scratch, 0, text.length);
  console.log(
    `parity ${name} (${text.length} UTF-16 units): ` +
      `facts ${factsSame ? "equal" : "MISMATCH"}, plainText ${plainSame ? "equal" : "MISMATCH"}`,
  );
  if (!factsSame || !plainSame) process.exitCode = 1;
}

for (const [name, text, runs, warmup] of [
  ["snippet", SNIPPET, 200, 10],
  ["sefer", SEFER_810, 5, 2],
]) {
  const wasmRaw = cpu(() => lex.readLexWasm(text, () => 0), runs, warmup);
  const wasmScan = cpu(() => {
    spans.clearScanCache();
    spans.scan(text);
  }, runs, warmup);
  const wasmPlain = cpu(() => {
    spans.clearScanCache();
    plaintext.plainText(text);
  }, runs, warmup);
  console.log(
    `\\n${name}: ${text.length} UTF-16 units, ${Buffer.byteLength(text)} UTF-8 bytes, ` +
      `CPU ms over ${runs} runs after ${warmup} warmup`,
  );
  console.log(`  wasm call only (encode + scan + views): ${fmt(wasmRaw.median)} median, ${fmt(wasmRaw.min)} min`);
  console.log(`  full scan (cache cleared):              ${fmt(wasmScan.median)} median, ${fmt(wasmScan.min)} min`);
  console.log(`  plainText:                              ${fmt(wasmPlain.median)} median, ${fmt(wasmPlain.min)} min`);
}
'''
s = s[:a] + new_tail
open(p, 'w').write(s)

# services.test.mjs
p = '~/.cache/ksav-crew/w-scan/ksav/app/test/services.test.mjs'
s = open(p).read()
s = s.replace('import { scanWire } from "../.tmp-test/spans.mjs";',
              'import { scanFromScratch } from "../.tmp-test/spans.mjs";\nimport { serviceOf } from "../tools/scanwire.mjs";')
s = s.replace('["scan", (b) => b.scan("abc#f[x]"), scanWire("abc#f[x]")],',
              '["scan", (b) => b.scan("abc#f[x]"), serviceOf(scanFromScratch("abc#f[x]"))],')
s = s.replace('["scan", (b) => b.scanDoc({ doc: "a", text: "abc#f[x]" }), scanWire("abc#f[x]")],',
              '["scan", (b) => b.scanDoc({ doc: "a", text: "abc#f[x]" }), serviceOf(scanFromScratch("abc#f[x]"))],')
open(p, 'w').write(s)

# framecost.test.mjs
p = '~/.cache/ksav-crew/w-scan/ksav/app/test/framecost.test.mjs'
s = open(p).read()
s = s.replace('import { scan, scanFromScratch, framesAt, ctxAt, frameParents, scanWire, hydrateScan } from "../.tmp-test/spans.mjs";',
              'import { scan, scanFromScratch, framesAt, ctxAt, frameParents, hydrateScan } from "../.tmp-test/spans.mjs";\nimport { serviceOf } from "../tools/scanwire.mjs";')
s = s.replace('hydrateScan(text, JSON.parse(JSON.stringify(scanWire(text))))',
              'hydrateScan(text, JSON.parse(JSON.stringify(serviceOf(scanFromScratch(text)))))')
open(p, 'w').write(s)

# compile.test.mjs
p = '~/.cache/ksav-crew/w-scan/ksav/app/test/compile.test.mjs'
s = open(p).read()
s = s.replace('import { scanWire, hydrateScan, clearScanCache, lexPassCount } from "../.tmp-test/spans.mjs";',
              'import { scanFromScratch, hydrateScan, clearScanCache, lexPassCount } from "../.tmp-test/spans.mjs";\nimport { serviceOf } from "../tools/scanwire.mjs";')
s = s.replace('''      const wire = scanWire(text);
      return { ...wire, scan: hydrateScan(text, wire) };''', '''      const wire = serviceOf(scanFromScratch(text));
      return { ...wire, scan: hydrateScan(text, wire) };''')
s = s.replace('      const wire = scanWire(doc);\n      clearScanCache();',
              '      const wire = serviceOf(scanFromScratch(doc));\n      clearScanCache();')
s = s.replace('      const wire = scanWire(doc);\n      let finish;',
              '      const wire = serviceOf(scanFromScratch(doc));\n      let finish;')
s = s.replace('check("successful scan does not run the TS lexer", lexPassCount(), 0);',
              'check("successful service scan is hydrated without running the lexer", lexPassCount(), 0);')
open(p, 'w').write(s)
print("ok")
