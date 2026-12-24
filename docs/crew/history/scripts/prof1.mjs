import { readFileSync } from "node:fs";
import { SEFER_810 } from "~/.cache/ksav-crew/w-scan/ksav/app/tools/seferfixture.mjs";
import { loadMany } from "~/.cache/ksav-crew/w-scan/ksav/app/tools/load.mjs";

const WASM = "~/.cache/ksav-crew/w-scan/ksav/app/src/lexpkg/ksav_lex_wasm.wasm";
const module = new WebAssembly.Module(readFileSync(WASM));
const app = await loadMany(["spans", "lexwasm", "plaintext"]);
const spans = app.spans, lex = app.lexwasm;
lex.installLexWasm(module);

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

const text = SEFER_810;
const wire = lex.lexWire(text);
console.log("text chars", text.length, "utf8 bytes", Buffer.byteLength(text));
for (const k of ["delims", "comments", "strictComments", "raws", "strings", "contentGroups", "closes", "heads", "frames"]) {
  console.log(" ", k, wire[k].length);
}
const names = new Set(wire.frames.map((f) => f.name));
const dnames = new Set(wire.delims.map((d) => d.name));
console.log("  unique frame names", names.size, "unique delim names", dnames.size, "empty", names.has(""));
let nameBytes = 0;
for (const f of wire.frames) nameBytes += f.name.length;
for (const d of wire.delims) nameBytes += d.name.length;
console.log("  total name chars", nameBytes);

const r = (label, fn, runs = 5) => console.log(label.padEnd(42), fmt(cpu(fn, runs)));

r("TS scanFromScratch (lex+assemble)", () => spans.scanFromScratch(text));
r("TS scan (cached path, clear each)", () => { spans.clearScanCache(); spans.scan(text); });
r("TS scanWire", () => { spans.clearScanCache(); spans.scanWire(text); });
r("wasm lexWire", () => lex.lexWire(text));
r("installScan (validate+assemble+copy)", () => { spans.clearScanCache(); spans.installScan(text, wire, false); });
r("plainText TS-local scan(clear)", () => { spans.clearScanCache(); spans.scan(text); });
r("plainText wasm switched", () => { spans.clearScanCache(); app.plaintext.plainText(text); });
r("wasm+hydrate (scanBy wasm)", () => { spans.clearScanCache(); spans.scanLexed(text); }, 5);
