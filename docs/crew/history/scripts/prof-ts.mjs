import { readFileSync } from "node:fs";
import { SEFER_810 } from "~/.cache/ksav-crew/w-scan/ksav/app/tools/seferfixture.mjs";
import { loadMany } from "~/.cache/ksav-crew/w-scan/ksav/app/tools/load.mjs";
const app = await loadMany(["spans"]);
const spans = app.spans;
const text = SEFER_810;
for (let i = 0; i < 8; i++) { spans.clearScanCache(); spans.scan(text); }
