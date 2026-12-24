import { readFileSync } from "node:fs";
import { isDeepStrictEqual } from "node:util";
import path from "node:path";
import { loadMany } from "~/.cache/ksav-crew/w-scan/ksav/app/tools/load.mjs";

const APP = "~/.cache/ksav-crew/w-scan/ksav/app";
const WASM = path.join(APP, "src/lexpkg/ksav_lex_wasm.wasm");
const module = new WebAssembly.Module(readFileSync(WASM));
const app = await loadMany(["spans", "lexwasm"]);
const spans = app.spans, lex = app.lexwasm;
lex.installLexWasm(module);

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
    heads: scan.nodes.map((n) => ({ from: n.from, nameFrom: n.nameFrom, nameTo: n.nameTo, hash: n.hash, ctx: n.ctx })),
    frames: scan.frames,
  };
}

const oracle = path.join(APP, "../engine/tests/fixtures/scan-oracle.json");
const { docs } = JSON.parse(readFileSync(oracle, "utf8"));
let checked = 0, mismatched = 0;
for (const doc of docs) {
  if (!doc.service || typeof doc.text !== "string") continue;
  spans.clearScanCache();
  const scan = spans.scanLexed(doc.text);
  const ours = serviceOf(scan);
  checked++;
  if (!isDeepStrictEqual(ours, doc.service)) {
    mismatched++;
    if (mismatched <= 3) {
      console.log("MISMATCH", doc.id, JSON.stringify(doc.text.slice(0, 80)));
      for (const k of Object.keys(doc.service)) {
        if (!isDeepStrictEqual(ours[k], doc.service[k])) {
          console.log("  ", k, "ours:", JSON.stringify(ours[k]).slice(0, 200));
          console.log("  ", k, "want:", JSON.stringify(doc.service[k]).slice(0, 200));
        }
      }
    }
  }
}
console.log(`oracle: checked ${checked}, mismatched ${mismatched}, failures=${lex.lexWasmFailures()}, err=${lex.lexWasmError()}`);
