import { readFileSync } from "node:fs";
import { performance } from "node:perf_hooks";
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

for (const [name, text, runs] of [["snippet", "#כותרת1[סימן א]\nדברי הפוסקים #הדגשה[שולחן ערוך] (רש\"י) #הערה[עיין שם].\n", 200], ["sefer", SEFER_810, 5]]) {
  const input = enc.encode(text);
  const ptr = ex.ksav_alloc(input.length);
  const copied = new Uint8Array(ex.memory.buffer, ptr, input.length);
  copied.set(input);
  const scanOnly = cpu(() => { ex.ksav_scan(ptr, input.length); }, runs);
  const encodeOnly = cpu(() => { enc.encode(text); }, runs);
  const allocCopyFree = cpu(() => {
    const p = ex.ksav_alloc(input.length);
    new Uint8Array(ex.memory.buffer, p, input.length).set(input);
    ex.ksav_free(p, input.length);
  }, runs);
  const copyOut = cpu(() => {
    ex.ksav_scan(ptr, input.length);
    const len = ex.ksav_scan(ptr, input.length);
    const at = ex.ksav_result_ptr();
    new Uint8Array(ex.memory.buffer, at, len).slice();
  }, runs);
  ex.ksav_free(ptr, input.length);
  console.log(`${name}: ${text.length} UTF-16 units, ${input.length} UTF-8 bytes`);
  console.log(`  wasm ksav_scan only: ${fmt(scanOnly)}`);
  console.log(`  TextEncoder.encode:  ${fmt(encodeOnly)}`);
  console.log(`  alloc+copy+free:     ${fmt(allocCopyFree)}`);
  console.log(`  2x scan+copy out:    ${fmt(copyOut)}`);
}
