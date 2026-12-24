p = '~/.cache/ksav-crew/w-scan/ksav/app/test/lexwasm.test.mjs'
s = open(p).read()

s = s.replace('''import { sefer } from "../tools/seferfixture.mjs";''',
              '''import { sefer } from "../tools/seferfixture.mjs";''')

s = s.replace('''  ok("lexWire is null without an instance", lex.lexWire("#f[x]") === null);''',
              '''  ok("readLexWasm is null without an instance", lex.readLexWasm("#f[x]", () => 0) === null);''')

# Insert serviceOf helper after SNIPPETS definition
anchor = '''export async function run() {'''
helper = '''/** The version-1 facts a Scan carries, in the engine wire's shape. */
function serviceOf(scan) {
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
    heads: scan.nodes.map((n) => ({
      from: n.from,
      nameFrom: n.nameFrom,
      nameTo: n.nameTo,
      hash: n.hash,
      ctx: n.ctx,
    })),
    frames: scan.frames,
  };
}

'''
assert anchor in s
s = s.replace(anchor, helper + anchor, 1)

old = '''  // 2. Parity on the wire facts: the engine's Rust lexer and the TS projection
  // answer the same version-1 object.
  const documents = [...SNIPPETS, doc];
  for (const text of documents) {
    const engine = lex.lexWire(text);
    const local = spans.scanWire(text);
    assert.deepEqual(engine, local, `wire mismatch on ${JSON.stringify(text.slice(0, 40))}`);
  }
  ok("the wasm wire facts equal the TS projection on snippets and a sefer", true);

  // 2b. Parity against the engine's own oracle fixture: 4,503 documents whose
  // version-1 facts the engine's `scan` service and `scan_oracle.rs` hold. The
  // wasm module compiles the same `ksav-lex` crate the engine does, so it must
  // answer every one of them, not only the strings above.
  const oracle = path.join(APP, "..", "engine", "tests", "fixtures", "scan-oracle.json");
  const { docs } = JSON.parse(readFileSync(oracle, "utf8"));
  let checked = 0;
  for (const doc of docs) {
    if (!doc.service || typeof doc.text !== "string") continue;
    assert.deepEqual(lex.lexWire(doc.text), doc.service, `oracle document ${doc.id}`);
    checked++;
  }
  ok(
    "the wasm wire facts equal the engine scan oracle on every document",
    checked >= 4500,
    `${checked} documents`,
  );'''
new = '''  // 2. Parity on the facts: the wasm scan (`scanLexed` assembles the Scan
  // straight from the module's answer) equals the TS projection's version-1
  // object. A small document takes the eager assembly path, a large one the
  // lazy facts; both are covered.
  const large = sefer(120);
  const documents = [...SNIPPETS, doc, large];
  for (const text of documents) {
    spans.clearScanCache();
    const engine = serviceOf(spans.scanLexed(text));
    const local = spans.scanWire(text);
    assert.deepEqual(engine, local, `fact mismatch on ${JSON.stringify(text.slice(0, 40))}`);
  }
  ok("the wasm scan facts equal the TS projection on snippets and sefers", true);

  // 2b. Parity against the engine's own oracle fixture: 4,503 documents whose
  // version-1 facts the engine's `scan` service and `scan_oracle.rs` hold. The
  // wasm module compiles the same `ksav-lex` crate the engine does, so it must
  // answer every one of them, not only the strings above.
  const oracle = path.join(APP, "..", "engine", "tests", "fixtures", "scan-oracle.json");
  const { docs } = JSON.parse(readFileSync(oracle, "utf8"));
  let checked = 0;
  for (const doc of docs) {
    if (!doc.service || typeof doc.text !== "string") continue;
    spans.clearScanCache();
    assert.deepEqual(serviceOf(spans.scanLexed(doc.text)), doc.service, `oracle document ${doc.id}`);
    checked++;
  }
  ok(
    "the wasm scan facts equal the engine scan oracle on every document",
    checked >= 4500,
    `${checked} documents`,
  );'''
assert old in s
s = s.replace(old, new)
open(p, 'w').write(s)
print("ok")
