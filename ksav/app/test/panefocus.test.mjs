// Closing a note pane with its × puts focus back in the text.
//
// The note pane opens beside the body when a document has footnotes. Its close
// button is a DOM button, and closing the pane rebuilds the window without
// moving focus back to the box that remains: the writer's next keystroke went
// to the document body rather than into the editor.

import { check, ok } from "./harness.mjs";
import { openApp } from "./pageserve.mjs";

const DOC = `#כותרת1[פרק ראשון]\nטקסט עם הערה#הערה_בשם("1").\n#גוף_הערה("1")[הערת שוליים].\nפסקה אחרונה.`;
const SETUP = (doc) => {
  const c = document.querySelector(".cm-content");
  const v = c.cmView.rootView.view;
  v.focus();
  v.dispatch({ changes: { from: 0, to: v.state.doc.length, insert: doc }, selection: { anchor: 3 } });
};
const IN_EDITOR = () => !!document.activeElement?.closest?.(".cm-editor");
const DOC_NOW = () => document.querySelector(".cm-content").cmView.rootView.view.state.doc.toString();

export async function run() {
  const app = await openApp({ wait: 1500, writerView: true, engine: true });
  if (app.skip) {
    console.log(`SKIPPED panefocus: ${app.skip}`);
    ok("panefocus: the built application is absent — the skip names why", /dist\/|chrom|browser/iu.test(app.skip), app.skip);
    return;
  }
  const { page, close } = app;
  try {
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.evaluate(SETUP, DOC);
    await page.waitForFunction(() => document.querySelectorAll("[data-pane]").length >= 2, null, { timeout: 8000 });
    await page.waitForTimeout(400);

    await page.locator("[data-pane] [data-pane-act=close]").last().click();
    await page.waitForFunction(() => document.querySelectorAll("[data-pane]").length === 1, null, { timeout: 5000 });
    await page.waitForTimeout(300);
    check("the note pane closed", await page.locator("[data-pane]").count(), 1);
    ok("focus is back in the editor after closing the note pane", await page.evaluate(IN_EDITOR));

    const before = await page.evaluate(DOC_NOW);
    await page.keyboard.type("זזז", { delay: 10 });
    await page.waitForTimeout(250);
    const after = await page.evaluate(DOC_NOW);
    ok("the next keystroke lands in the document", after !== before && after.includes("זזז"));
  } finally {
    await close();
  }
}
