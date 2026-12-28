// A heading control in the context strip puts the writer back in the text.
//
// The strip is a row of buttons over the document, and clicking one of them
// moved DOM focus onto the button. The heading changed, and the writer's next
// keystroke went to a button rather than into the heading they had just
// changed. The insertion buttons already restore focus; the structural ones
// must too.

import { check, ok } from "./harness.mjs";
import { openApp } from "./pageserve.mjs";

const DOC = `#כותרת1[פרק ראשון]\nטקסט של הפרק הראשון.\n#כותרת1[פרק שני]\nטקסט של הפרק השני.`;

/** Put the caret inside the first heading and open its context strip. */
const SETUP = (doc) => {
  const c = document.querySelector(".cm-content");
  const v = c.cmView.rootView.view;
  v.focus();
  v.dispatch({ changes: { from: 0, to: v.state.doc.length, insert: doc }, selection: { anchor: 5 } });
};

const STATE = () => {
  const c = document.querySelector(".cm-content");
  const v = c?.cmView?.rootView?.view;
  return {
    doc: v ? v.state.doc.toString() : "",
    active: document.activeElement?.className ?? document.activeElement?.tagName ?? "",
    inEditor: !!document.activeElement?.closest?.(".cm-editor"),
  };
};

export async function run() {
  const app = await openApp({ wait: 1500, writerView: true, engine: true });
  if (app.skip) {
    console.log(`SKIPPED contextfocus: ${app.skip}`);
    ok("contextfocus: the built application is absent — the skip names why", /dist\/|chrom|browser/iu.test(app.skip), app.skip);
    return;
  }
  const { page, close } = app;
  try {
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.evaluate(SETUP, DOC);
    await page.waitForTimeout(700);
    await page.waitForSelector('[data-action="heading.demote"]', { timeout: 5000 });

    await page.click('[data-action="heading.demote"]');
    await page.waitForFunction(() => document.querySelector(".cm-content").cmView.rootView.view.state.doc.toString().startsWith("#כותרת2"), null, { timeout: 5000 });
    await page.waitForTimeout(200);
    const after = await page.evaluate(STATE);
    check("the heading became a second-level heading", after.doc.split("\n")[0], "#כותרת2[פרק ראשון]");
    ok("focus returned to the editor after the context-bar action", after.inEditor, after.active);

    await page.keyboard.type("זזז");
    await page.waitForTimeout(200);
    const typed = await page.evaluate(STATE);
    ok("the next keystroke lands in the document", typed.doc.includes("זזז"), typed.doc.split("\n")[0]);
  } finally {
    await close();
  }
}
