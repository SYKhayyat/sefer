import { readFileSync } from "node:fs";
import { loadMany } from "~/.cache/ksav-crew/w-scan/ksav/app/tools/load.mjs";
const WASM = "~/.cache/ksav-crew/w-scan/ksav/app/src/lexpkg/ksav_lex_wasm.wasm";
const module = new WebAssembly.Module(readFileSync(WASM));
const app = await loadMany(["spans", "lexwasm"]);
const spans = app.spans, lex = app.lexwasm;
lex.installLexWasm(module);
const text = `#כותרת1[סימן א]\nדברי הפוסקים בענין זה, ועיין ב#הדגשה[שולחן ערוך] סימן ג, ובמה שכתב שם (רש"י) בד"ה כך.#הערה[עיין שם].\n`;
for (let i = 0; i < 20000; i++) { spans.clearScanCache(); spans.scanLexed(text); }
