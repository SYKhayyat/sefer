import { readFileSync } from "node:fs";
import { SEFER_810 } from "~/.cache/ksav-crew/w-scan/ksav/app/tools/seferfixture.mjs";
const WASM = "~/.cache/ksav-crew/w-scan/ksav/app/src/lexpkg/ksav_lex_wasm.wasm";
const ex = new WebAssembly.Instance(new WebAssembly.Module(readFileSync(WASM)), {}).exports;
const enc = new TextEncoder();
const input = enc.encode(SEFER_810);
const ptr = ex.ksav_alloc(input.length);
new Uint8Array(ex.memory.buffer, ptr, input.length).set(input);
function cpu(fn, runs=6) {
  for (let i=0;i<2;i++) fn();
  const s=[];
  for(let i=0;i<runs;i++){const a=process.cpuUsage();fn();const b=process.cpuUsage(a);s.push((b.user+b.system)/1000);}
  s.sort((a,b)=>a-b); return `${s[Math.floor(runs/2)].toFixed(1)} med, ${s[0].toFixed(1)} min`;
}
for (let r=0;r<2;r++) {
  console.log("pass only  ", cpu(()=>ex.ksav_t_pass(ptr, input.length)));
  console.log("pass+utf16 ", cpu(()=>ex.ksav_t_utf16(ptr, input.length)));
  console.log("scan_parts ", cpu(()=>ex.ksav_t_parts(ptr, input.length)));
  console.log("encode     ", cpu(()=>ex.ksav_t_encode(ptr, input.length)));
  console.log("ksav_scan  ", cpu(()=>ex.ksav_scan(ptr, input.length)));
}
