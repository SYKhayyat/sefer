// Save, undo and redo chips hand focus back to the text.
//
// They sit in the title bar like the rest of the shell, but pressing one is
// about the document: the writer's next keystroke belongs in the text, not on
// a button that stole focus.

import { ok } from "./harness.mjs";
import { openApp } from "./pageserve.mjs";

const DOC = "פסקה ראשונה עם טקסט.";
const SETUP = (doc) => {
  const c = document.querySelector(".cm-content");
  const v = c.cmView.rootView.view;
  v.focus();
  v.dispatch({ changes: { from: 0, to: v.state.doc.length, insert: doc }, selection: { anchor: 3 } });
};
const IN_EDITOR = () => !!document.activeElement?.closest?.(".cm-editor");

export async function run() {
  const app = await openApp({ wait: 1500, writerView: true });
  if (app.skip) {
    console.log(`SKIPPED chipfocus: ${app.skip}`);
    ok("chipfocus: the built application is absent — the skip names why", /dist\/|chrom|browser/iu.test(app.skip), app.skip);
    return;
  }
  const { page, close } = app;
  try {
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.evaluate(SETUP, DOC);
    await page.waitForTimeout(500);

    // Typing is an undo step to take back.
    await page.evaluate(() => document.querySelector(".cm-content").cmView.rootView.view.focus());
    await page.keyboard.type("אבג", { delay: 10 });
    await page.waitForTimeout(250);
    await page.click('[data-action="undo"]');
    await page.waitForTimeout(300);
    ok("focus is back in the editor after the undo chip", await page.evaluate(IN_EDITOR));
    await page.click('[data-action="redo"]');
    await page.waitForTimeout(300);
    ok("focus is back in the editor after the redo chip", await page.evaluate(IN_EDITOR));
    await page.click('[data-action="save"]');
    await page.waitForTimeout(300);
    ok("focus is back in the editor after the save chip", await page.evaluate(IN_EDITOR));
  } finally {
    await close();
  }

  // #157: the first run's welcome starts the keyboard on a choice, not on the ×.
  const first = await openApp({ wait: 1500, writerView: true, engine: true, init: ["localStorage.removeItem('ksav.onboarded')"] });
  if (first.skip) return;
  try {
    // The welcome is mounted after boot, later than a fixed wait on a slow machine.
    await first.page.waitForSelector(".welcome-tpl", { timeout: 30000 });
    ok(
      "the welcome dialog focuses the first template",
      await first.page.evaluate(() => document.activeElement === document.querySelector(".welcome-tpl")),
    );
  } finally {
    await first.close();
  }
}
