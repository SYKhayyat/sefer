import { readFileSync } from "node:fs";
import { SEFER_810 } from "~/.cache/ksav-crew/w-scan/ksav/app/tools/seferfixture.mjs";

const WASM = "~/.cache/ksav-crew/w-scan/ksav/app/src/lexpkg/ksav_lex_wasm.wasm";
const module = new WebAssembly.Module(readFileSync(WASM));
const ex = new WebAssembly.Instance(module, {}).exports;
const enc = new TextEncoder();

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
const fmt = (r) => `${r.median.toFixed(1)} ms median, ${r.min.toFixed(1)} ms min`;

const text = SEFER_810;
const input = enc.encode(text);
const ptr = ex.ksav_alloc(input.length);
new Uint8Array(ex.memory.buffer, ptr, input.length).set(input);
const len = ex.ksav_scan(ptr, input.length);
const base = ex.ksav_result_ptr();
const header = new Int32Array(ex.memory.buffer, base, 23);
console.log("abi", ex.ksav_lex_abi(), "bytes", len, "text_length", header[0]);
const names = ["frames", "closers", "comments", "strictComments", "raws", "strings", "contentGroups", "closes", "heads"];
for (let k = 0; k < 9; k++) console.log(" ", names[k], header[1 + k * 2], "@", header[2 + k * 2]);
console.log("  names", header[19], "@", header[20], "blob", header[21], "@", header[22]);

for (let round = 0; round < 3; round++) {
  const scanOnly = cpu(() => { ex.ksav_scan(ptr, input.length); }, 5);
  const encodeOnly = cpu(() => enc.encode(text), 5);
  const full = cpu(() => {
    const p = ex.ksav_alloc(input.length);
    new Uint8Array(ex.memory.buffer, p, input.length).set(enc.encode(text));
    const l = ex.ksav_scan(p, input.length);
    const rp = ex.ksav_result_ptr();
    const h = new Int32Array(ex.memory.buffer, rp, 23);
    ex.ksav_free(p, input.length);
    return h[0] + l;
  }, 5);
  console.log(`round ${round}: scan ${fmt(scanOnly)} | encode ${fmt(encodeOnly)} | full ${fmt(full)}`);
}
ex.ksav_free(ptr, input.length);
