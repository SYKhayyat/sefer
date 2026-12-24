import { readFileSync } from "node:fs";
import { isDeepStrictEqual } from "node:util";
import { SEFER_810 } from "~/.cache/ksav-crew/w-scan/ksav/app/tools/seferfixture.mjs";
import { loadMany } from "~/.cache/ksav-crew/w-scan/ksav/app/tools/load.mjs";

const WASM = "~/.cache/ksav-crew/w-scan/ksav/app/src/lexpkg/ksav_lex_wasm.wasm";
const module = new WebAssembly.Module(readFileSync(WASM));
const app = await loadMany(["spans", "lexwasm", "plaintext"]);
const spans = app.spans, lex = app.lexwasm;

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

function cpu(fn, runs, warmup = 2) {
  for (let i = 0; i < warmup; i++) fn();
  const samples = [];
  for (let i = 0; i < runs; i++) {
    const before = process.cpuUsage();
    fn();
    const after = process.cpuUsage(before);
    samples.push((after.user + after.system) / 1000);
  }
  samples.sort((a, b) => a - b);
  return { median: samples[Math.floor(samples.length / 2)], min: samples[0] };
}
const fmt = (r) => `${r.median.toFixed(1)} med, ${r.min.toFixed(1)} min`;

const SNIPPET = `#כותרת1[סימן א]\nדברי הפוסקים בענין זה, ועיין ב#הדגשה[שולחן ערוך] סימן ג, ובמה שכתב שם (רש"י) בד"ה כך.#הערה[עיין שם].\n`;

// Parity before install (TS path) vs after install (wasm direct).
lex.installLexWasm(module);
for (const [name, text] of [["snippet", SNIPPET], ["sefer", SEFER_810]]) {
  spans.clearScanCache();
  const ts = spans.scan(text);
  const tsWire = { ...spans.scanWire(text) };
  spans.clearScanCache();
  const wasm = spans.scanLexed(text);
  const ours = serviceOf(wasm);
  console.log(`parity ${name} vs scanWire:`, isDeepStrictEqual(ours, tsWire) ? "equal" : "MISMATCH");
  if (!isDeepStrictEqual(ours, tsWire)) {
    for (const k of Object.keys(tsWire)) {
      if (!isDeepStrictEqual(ours[k], tsWire[k])) {
        console.log("  differs:", k, JSON.stringify(ours[k]).slice(0, 300), "!=", JSON.stringify(tsWire[k]).slice(0, 300));
      }
    }
  }
  console.log(`parity ${name} plainText:`, app.plaintext.plainText(text) === app.plaintext.plainTextIn(ts, 0, text.length) ? "equal" : "MISMATCH");
  console.log(`  wasm calls=${lex.lexWasmCalls()} failures=${lex.lexWasmFailures()} err=${lex.lexWasmError()}`);
}

const text = SEFER_810;
const r = (label, fn, runs = 5) => console.log(label.padEnd(40), fmt(cpu(fn, runs)));
for (let round = 0; round < 2; round++) {
  r("TS scan (clear each)", () => { spans.clearScanCache(); spans.scan(text); });
  r("wasm scanLexed (clear each)", () => { spans.clearScanCache(); spans.scanLexed(text); });
  r("TS scanFromScratch", () => spans.scanFromScratch(text));
  r("plainText TS local", () => { spans.clearScanCache(); app.plaintext.plainTextIn(spans.scan(text), 0, text.length); });
  r("plainText wasm switched", () => { spans.clearScanCache(); app.plaintext.plainText(text); });
}
