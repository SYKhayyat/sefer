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

  // --- a progress repaint keeps keyboard focus on the control pressed ------
  //
  // Every emit repaints the drawer and replaces the controls and rows. A reader
  // who tabbed to Pause or to a scan's Read now button lost the keyboard to the
  // page on the next tick and had to tab back.
  const paintAt = source.indexOf("private paint(): void {");
  const paintBody = paintAt >= 0 ? source.slice(paintAt, source.indexOf("\n  }", paintAt)) : "";
  ok("the OCR drawer's paint is where this guard looks", paintBody.length > 0);
  ok("paint remembers which control had focus", paintBody.includes("const held ="));
  ok("the toggle and row actions carry keys to find them again", /dataset\.ocrKey = "toggle"/.test(source) && /dataset\.ocrKey = `row:\$\{row\.slug\}`/.test(source));
  ok(
    "and the repaint returns focus to that control",
    paintBody.includes("data-ocr-key") && paintBody.includes(".focus({ preventScroll: true })"),
  );
}
