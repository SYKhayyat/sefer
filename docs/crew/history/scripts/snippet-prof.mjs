import { readFileSync } from "node:fs";
import { loadMany } from "~/.cache/ksav-crew/w-scan/ksav/app/tools/load.mjs";

const WASM = "~/.cache/ksav-crew/w-scan/ksav/app/src/lexpkg/ksav_lex_wasm.wasm";
const module = new WebAssembly.Module(readFileSync(WASM));
const app = await loadMany(["spans", "lexwasm", "plaintext"]);
const spans = app.spans, lex = app.lexwasm, plaintext = app.plaintext;
lex.installLexWasm(module);
const SNIPPET = `#כותרת1[סימן א]\nדברי הפוסקים בענין זה, ועיין ב#הדגשה[שולחן ערוך] סימן ג, ובמה שכתב שם (רש"י) בד"ה כך.#הערה[עיין שם].\n`;

function cpu(fn, runs, warmup = 50) {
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
const f = (r) => `${(r.median * 1000).toFixed(1)} us med, ${(r.min * 1000).toFixed(1)} us min`;

const text = SNIPPET;
const cases = {
  "readLexWasm noop": () => lex.readLexWasm(text, () => 0),
  "readLexWasm image only": () => lex.readLexWasm(text, (im) => im.textLength),
  "spans.scanLexed (clear)": () => { spans.clearScanCache(); spans.scanLexed(text); },
  "spans.scan (clear)": () => { spans.clearScanCache(); spans.scan(text); },
  "spans.scanFromScratch": () => spans.scanFromScratch(text),
  "plainText wasm": () => { spans.clearScanCache(); plaintext.plainText(text); },
};
for (let r = 0; r < 2; r++) {
  console.log("round", r);
  for (const [name, fn] of Object.entries(cases)) console.log(" ", name.padEnd(28), f(cpu(fn, 1500)));
}
