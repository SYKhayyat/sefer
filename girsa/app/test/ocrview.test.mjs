// The OCR queue drawer's own numbers (G9).
//
// Each row says how many of its pages have been read — `0 / 90` — as a bare
// numeric pair with no strong character to settle its direction. In the right-
// to-left window it was laid out `90 / 0`, the same defect the book page and
// the contents header had. The pair is isolated as left-to-right; the Hebrew
// sentence beside it is not.

import { readFileSync } from "node:fs";

import { ok } from "./harness.mjs";

export async function run() {
  const source = readFileSync(new URL("../src/ocrview.ts", import.meta.url), "utf8");
  const at = source.indexOf("private paintRows(): void {");
  const end = source.indexOf("const next = document.createElement", at);
  const row = at >= 0 && end > at ? source.slice(at, end) : "";
  ok("the OCR row's count is where this guard looks", row.includes('count.className = "ocr-row-count"'));
  ok("an OCR row's pages-read pair is left-to-right in a Hebrew window", /count\.setAttribute\("dir", "ltr"\)/.test(row));
}
