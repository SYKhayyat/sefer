import { readFileSync } from "node:fs";
const WASM = "~/.cache/ksav-crew/w-scan/ksav/app/src/lexpkg/ksav_lex_wasm.wasm";
const ex = new WebAssembly.Instance(new WebAssembly.Module(readFileSync(WASM)), {}).exports;
const enc = new TextEncoder();
const text = `#כותרת1[סימן א]\nדברי הפוסקים בענין זה, ועיין ב#הדגשה[שולחן ערוך] סימן ג, ובמה שכתב שם (רש"י) בד"ה כך.#הערה[עיין שם].\n`;
const cap = text.length * 3 + 4;
const ptr = ex.ksav_reserve(cap);
const view = new Uint8Array(ex.memory.buffer, ptr, cap);
const encres = enc.encodeInto(text, view);
const written = encres.written;
function cpu(fn, runs=5000) {
  for (let i=0;i<500;i++) fn();
  const s=[];
  for(let i=0;i<runs;i++){const a=process.cpuUsage();fn();const b=process.cpuUsage(a);s.push((b.user+b.system)/1000);}
  s.sort((x,y)=>x-y);
  return `${(s[Math.floor(runs/2)]*1000).toFixed(2)} us med, ${(s[0]*1000).toFixed(2)} us min`;
}
console.log("reserve only", cpu(()=>ex.ksav_reserve(cap)));
console.log("scan only   ", cpu(()=>ex.ksav_scan(written)));
console.log("reserve+scan", cpu(()=>{const p=ex.ksav_reserve(cap); ex.ksav_scan(written); return p;}));
console.log("encodeInto  ", cpu(()=>enc.encodeInto(text, view)));
console.log("view create ", cpu(()=>new Uint8Array(ex.memory.buffer, ptr, cap)));
const len = ex.ksav_scan(written);
const base = ex.ksav_result_ptr();
console.log("result view ", cpu(()=>new Int32Array(ex.memory.buffer, base, len>>2)));
