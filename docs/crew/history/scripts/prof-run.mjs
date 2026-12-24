import { readFileSync } from "node:fs";
import { SEFER_810 } from "~/.cache/ksav-crew/w-scan/ksav/app/tools/seferfixture.mjs";
import { loadMany } from "~/.cache/ksav-crew/w-scan/ksav/app/tools/load.mjs";

const WASM = "~/.cache/ksav-crew/w-scan/ksav/app/src/lexpkg/ksav_lex_wasm.wasm";
const module = new WebAssembly.Module(readFileSync(WASM));
const app = await loadMany(["spans", "lexwasm", "plaintext"]);
const spans = app.spans, lex = app.lexwasm;
lex.installLexWasm(module);
const text = SEFER_810;
for (let i = 0; i < 12; i++) {
  spans.clearScanCache();
  spans.scanLexed(text);
}
spans.clearScanCache();
spans.scan(text);
