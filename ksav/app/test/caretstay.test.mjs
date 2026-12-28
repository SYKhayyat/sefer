// The caret stays in view when the text around it changes shape.
//
// Two ways the box around a writer's caret changes without the writer touching
// anything: the window is resized, and a note pane opens beside the body. On a
// long document the lines reflow under the caret; the scroller's saved pixel
// offset is no longer the line the writer was looking at, and the caret lands
// hundreds of pixels below the viewport. The next keystroke goes somewhere off
// screen. Both are measured here in the built application.

import { check, ok } from "./harness.mjs";
import { openApp } from "./pageserve.mjs";

/** A document long enough that the caret can be a screenful from either end. */
const LONG = (() => {
  const lines = [];
  for (let i = 0; i < 120; i++) {
    lines.push(`#כותרת1[פרק ${i + 1}]`);
    lines.push(
      `זהו טקסט ארוך בעברית עם #הדגשה[הדגשה] ו#נטוי[נטוי] ועוד מילים רבות כדי למלא את השורה ותיבה של ממש. פסקה מספר ${i + 1}.`,
    );
    lines.push(`#רשימה(פריט[אחד], פריט[שניים])`);
    lines.push("");
  }
  return lines.join("\n");
})();

const LOAD = (doc) => {
  const c = document.querySelector(".cm-content");
  const v = c.cmView.rootView.view;
  v.focus();
  v.dispatch({ changes: { from: 0, to: v.state.doc.length, insert: doc }, selection: { anchor: 0 } });
};

/** Is the caret within the editor's visible scroll box? */
const CARET = () => {
  const c = document.querySelector(".cm-content");
  const v = c?.cmView?.rootView?.view;
  if (!v) return null;
  const sc = v.scrollDOM;
  const co = v.coordsAtPos(v.state.selection.main.head);
  const r = sc.getBoundingClientRect();
  return {
    visible: !!co && co.top >= r.top - 1 && co.bottom <= r.bottom + 1,
    top: co ? Math.round(co.top) : null,
    bottom: co ? Math.round(co.bottom) : null,
    scTop: Math.round(r.top),
    scBot: Math.round(r.bottom),
    line: v.state.doc.lineAt(v.state.selection.main.head).number,
  };
};

/** Put the caret on a line far down the document, scrolled into the viewport. */
const CARET_ON_LINE = (n) => {
  const c = document.querySelector(".cm-content");
  const v = c.cmView.rootView.view;
  const line = v.state.doc.line(n);
  v.dispatch({ selection: { anchor: line.from + 6 }, scrollIntoView: true });
  v.focus();
};

export async function run() {
  const app = await openApp({ wait: 1500, writerView: true, engine: true });
  if (app.skip) {
    console.log(`SKIPPED caretstay: ${app.skip}`);
    ok("caretstay: the built application is absent — the skip names why", /dist\/|chrom|browser/iu.test(app.skip), app.skip);
    return;
  }
  const { page, close } = app;
  try {
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.evaluate(LOAD, LONG);
    await page.waitForTimeout(900);

    // ----------------------------------------------------------- resize
    await page.evaluate(CARET_ON_LINE, 300);
    await page.waitForTimeout(250);
    const before = await page.evaluate(CARET);
    ok("the caret starts in view", before?.visible, JSON.stringify(before));

    await page.setViewportSize({ width: 1000, height: 800 });
    await page.waitForTimeout(500);
    const shrunk = await page.evaluate(CARET);
    ok("the caret is still in view after the window is narrowed and shortened", shrunk?.visible, JSON.stringify(shrunk));

    await page.setViewportSize({ width: 1440, height: 520 });
    await page.waitForTimeout(500);
    const shortWide = await page.evaluate(CARET);
    ok("…and after the window is made short", shortWide?.visible, JSON.stringify(shortWide));

    // ------------------------------------------------ a pane opens beside it
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.waitForTimeout(400);
    await page.evaluate(CARET_ON_LINE, 300);
    await page.waitForTimeout(250);
    const beforePane = await page.evaluate(CARET);
    ok("the caret is in view before the note", beforePane?.visible, JSON.stringify(beforePane));
    await page.click('[data-action="footnote"]');
    await page.waitForFunction(() => document.querySelectorAll("[data-pane]").length >= 2, null, { timeout: 8000 });
    await page.waitForTimeout(500);
    const afterPane = await page.evaluate(CARET);
    check("the note opened a second pane", await page.locator("[data-pane]").count(), 2);
    ok("the caret is still in view after the note pane reflows the body", afterPane?.visible, JSON.stringify(afterPane));
  } finally {
    await close();
  }
}
