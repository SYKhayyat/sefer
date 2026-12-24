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

const decoder = new TextDecoder();
function ranges(data) {
  const count = data.length >> 1;
  const out = new Array(count);
  for (let i = 0; i < count; i++) {
    const from = data[i + i];
    const raw = data[i + i + 1];
    out[i] = raw < 0 ? { from, to: raw & 0x7fffffff, unterminated: true } : { from, to: raw };
  }
  return out;
}
function framesOf(image) {
  const fd = image.frames;
  const count = fd.length >> 2;
  const names = new Array(image.nameOffsets.length - 1);
  const nameOf = (i) => {
    let s = names[i];
    if (s === undefined) {
      const a = image.nameOffsets[i], b = image.nameOffsets[i + 1];
      s = b === a ? "" : decoder.decode(image.nameBytes.subarray(a, b));
      names[i] = s;
    }
    return s;
  };
  const frames = new Array(count);
  for (let i = 0; i < count; i++) {
    const at = i * 4;
    frames[i] = {
      open: fd[at], close: fd[at + 1],
      ctx: (fd[at + 3] & 1) === 1 ? "code" : "content",
      name: nameOf(fd[at + 2]),
    };
  }
  return frames;
}
function closesOf(image) {
  const d = image.closes;
  const m = new Map();
  for (let i = 0; i < d.length; i += 2) m.set(d[i], d[i + 1]);
  return m;
}
function nodesOf(image) {
  const hd = image.heads;
  const count = hd.length >> 2;
  const nodes = new Array(count);
  const byStart = new Map();
  for (let i = 0; i < count; i++) {
    const at = i * 4;
    const node = {
      from: hd[at], to: hd[at + 2], name: text.slice(hd[at + 1], hd[at + 2]),
      hash: (hd[at + 3] & 1) === 1, lang: "he", nameFrom: hd[at + 1], nameTo: hd[at + 2],
      args: null, bodies: [], ctx: "content", depth: 0, parent: null, children: [], role: "other",
    };
    nodes[i] = node;
    byStart.set(node.from, node);
  }
  return { nodes, byStart };
}

const cases = {
  "scan+encode+views only": () => lex.readLexWasm(text, () => 0),
  "+ ranges(14k groups)": () => lex.readLexWasm(text, (im) => ranges(im.contentGroups).length),
  "+ closes Map(20k)": () => lex.readLexWasm(text, (im) => closesOf(im).size),
  "+ frames(20k objs, 9 names)": () => lex.readLexWasm(text, (im) => framesOf(im).length),
  "+ nodes(15k objs) + byStart": () => lex.readLexWasm(text, (im) => nodesOf(im).nodes.length),
  "all decode stages together": () => lex.readLexWasm(text, (im) => {
    const g = ranges(im.contentGroups); const c = closesOf(im); const f = framesOf(im); const n = nodesOf(im);
    return g.length + c.size + f.length + n.nodes.length;
  }),
  "spans.scanLexed (full assembly)": () => { spans.clearScanCache(); return spans.scanLexed(text); },
  "spans.scan (TS)": () => { spans.clearScanCache(); return spans.scan(text); },
};
for (let round = 0; round < 2; round++) {
  console.log("round", round);
  for (const [name, fn] of Object.entries(cases)) console.log(" ", name.padEnd(34), fmt(cpu(fn, 4)));
}
