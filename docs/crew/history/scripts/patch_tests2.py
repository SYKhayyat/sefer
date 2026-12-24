p = '~/.cache/ksav-crew/w-scan/ksav/app/test/scan-service.test.mjs'
s = open(p).read()
s = s.replace('''  lexPassCount,
  scan,
  scanWire,
} from "../.tmp-test/spans.mjs";''', '''  lexPassCount,
  scan,
  scanFromScratch,
} from "../.tmp-test/spans.mjs";
import { serviceOf } from "../tools/scanwire.mjs";''')
s = s.replace('  const wire = scanWire(malformed);', '  const wire = serviceOf(scanFromScratch(malformed));')
old = '''  clearScanCache();
  const bracketDoc = "#טבלה(עמודות: (1fr, 2fr),\\n  תא[א], תא[ב],\\n)";
  const scanned = scan(bracketDoc);
  check(
    "#182: a scan does not build its delimiter list until it is read",
    typeof Object.getOwnPropertyDescriptor(scanned, "delims").get,
    "function",
  );
  const listed = scanned.delims;
  ok("#182: …and then it has one", listed.length > 0, `${listed.length} delimiters`);
  check("#182: …the same array delimiters() answers with", listed, delimiters(bracketDoc).delims);'''
new = '''  clearScanCache();
  const bracketDoc = "#טבלה(עמודות: (1fr, 2fr),\\n  תא[א], תא[ב],\\n)";
  // A small document builds its facts eagerly (spans.ts::scanFromImage); the
  // lazily rebuilt delimiter list is for a document with many brackets.
  const bracketSefer = `${bracketDoc}\\n`.repeat(200);
  const scanned = scan(bracketSefer);
  check(
    "#182: a scan does not build its delimiter list until it is read",
    typeof Object.getOwnPropertyDescriptor(scanned, "delims").get,
    "function",
  );
  const listed = scanned.delims;
  ok("#182: …and then it has one", listed.length > 0, `${listed.length} delimiters`);
  check("#182: …the same array delimiters() answers with", listed, delimiters(bracketSefer).delims);'''
assert old in s
s = s.replace(old, new)
s = s.replace('''  const altered = scanWire("#f[x]");
  altered.closes = [];
  altered.contentGroups = [];
  const supplied = hydrateScan("#f[x]", altered);
  check("hydration assembles from supplied facts", supplied.nodes[0].bodies.length, 0);
  let rejected = false;
  try {
    hydrateScan("#f[x]", { ...scanWire("#f[x]"), delims: [{ ...scanWire("#f[x]").delims[0], pos: 99 }] });
  } catch {
    rejected = true;
  }''', '''  const goodWire = serviceOf(scanFromScratch("#f[x]"));
  const altered = { ...goodWire, closes: [], contentGroups: [] };
  const supplied = hydrateScan("#f[x]", altered);
  check("hydration assembles from supplied facts", supplied.nodes[0].bodies.length, 0);
  let rejected = false;
  try {
    hydrateScan("#f[x]", { ...goodWire, delims: [{ ...goodWire.delims[0], pos: 99 }] });
  } catch {
    rejected = true;
  }''')
s = s.replace('resolve({ ...scanWire("#f[x]"), scan: scan("#f[x]") });',
              'resolve({ ...serviceOf(scanFromScratch("#f[x]")), scan: scan("#f[x]") });')
open(p, 'w').write(s)

# scanincremental.test.mjs
p = '~/.cache/ksav-crew/w-scan/ksav/app/test/scanincremental.test.mjs'
s = open(p).read()
s = s.replace('''// The window answers here are produced by the TypeScript projection
// (`scanWire`) over the window text, exactly as the engine's `scandoc.rs`
// produces them over the same stretch; the splice under test is
// `spans.ts::applyScanEdit`/`carryScan`. That the engine's own splice equals a
// fresh scan is `engine/tests/scan_incremental.rs`'s property.''',
'''// The window answers here are the version-1 facts of the window text
// (`tools/scanwire.mjs::serviceOf` over a fresh scan), exactly as the engine's
// `scandoc.rs` produces them over the same stretch; the splice under test is
// `spans.ts::applyScanEdit`/`carryScan`. That the engine's own splice equals a
// fresh scan is `engine/tests/scan_incremental.rs`'s property.''')
s = s.replace('import { mirrorScan } from "../.tmp-test/scanmirror.mjs";',
              'import { mirrorScan } from "../.tmp-test/scanmirror.mjs";\nimport { serviceOf } from "../tools/scanwire.mjs";')
anchor = 'function rng(seed) {'
s = s.replace(anchor, '''/** The engine wire facts of a text, from a fresh scan of it. */
const wireOf = (text) => serviceOf(spans.scanFromScratch(text));

''' + anchor, 1)
s = s.replace('spans.scanWire(', 'wireOf(')
s = s.replace('/** A fake engine whose whole answers come from `scanWire` and whose window\n *  answers come from `engineAnswer`. */',
              '/** A fake engine whose whole answers come from `wireOf` and whose window\n *  answers come from `engineAnswer`. */')
open(p, 'w').write(s)
print("ok")
