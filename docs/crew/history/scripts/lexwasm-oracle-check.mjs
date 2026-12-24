import { readFileSync } from "node:fs";
import { isDeepStrictEqual } from "node:util";
import * as lex from "~/.cache/ksav-crew/w-scan/ksav/app/.tmp-test/lexwasm.mjs";
const fixture = JSON.parse(readFileSync("~/.cache/ksav-crew/w-scan/ksav/engine/tests/fixtures/scan-oracle.json", "utf8"));
lex.installLexWasm(readFileSync("~/.cache/ksav-crew/w-scan/ksav/app/src/lexpkg/ksav_lex_wasm.wasm"));
let bad = 0, checked = 0;
const byId = new Map();
for (const doc of fixture.docs) {
  if (!doc.service || typeof doc.text !== "string") continue;
  checked++;
  const got = lex.lexWire(doc.text);
  if (!isDeepStrictEqual(got, doc.service)) {
    bad++;
    if (bad <= 10) byId.set(doc.id, { got, want: doc.service });
  }
}
console.log({ checked, bad });
for (const [id, { got, want }] of byId) {
  const keys = Object.keys(want).filter((k) => JSON.stringify(got[k]) !== JSON.stringify(want[k]));
  console.log(id, "differs in:", keys.join(", "));
}
