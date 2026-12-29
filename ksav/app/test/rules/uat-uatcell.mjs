// What a writer does inside a table cell that is being edited in place (#209).
//
//   node test/rules/uat-uatcell.mjs
//
// A cell is a second small editor, so it is checked for what the writer view
// does: squiggles and their menu, a paste of several lines, undo, and keeping
// the keyboard when the grid under it goes away.

import { openApp } from "../pageserve.mjs";

const results = [];
const record = (id, ok, detail = "") => {
  results.push(ok);
  console.log(`  ${ok ? "✓" : "✗"} uat-uatcell · ${id}${ok || !detail ? "" : `  — ${detail}`}`);
};

const app = await openApp({ wait: 1500 });
if (app.skip) {
  console.log(`✗ uat-uatcell: no app to open: ${app.skip}`);
  process.exit(1);
}

const TABLE = "#טבלה(עמודות: 2, תא[hello wrold], תא[beta])";
const VIEW = `document.querySelector("[data-pane] .cm-content").cmView.rootView.view`;

async function inCell() {
  const context = await app.browser.newContext({ viewport: { width: 1440, height: 900 } });
  await context.addInitScript(() => localStorage.setItem("ksav.onboarded", "1"));
  const page = await context.newPage();
  page.setDefaultTimeout(8000);
  await page.goto(app.origin, { waitUntil: "networkidle" });
  await page.waitForTimeout(1500);
  await page.evaluate(`(()=>{const v=${VIEW};v.focus();v.dispatch({changes:{from:0,to:v.state.doc.length,insert:${JSON.stringify(`start\n\n${TABLE}\nend`)}},selection:{anchor:0}})})()`);
  await page.waitForTimeout(800);
  await page.evaluate(`(()=>{const v=${VIEW};v.dispatch({selection:{anchor:v.state.doc.toString().indexOf("wrold")}});v.focus()})()`);
  await page.waitForSelector(".pm-cell-editor .cm-focused, .pm-cell-editor .cm-content:focus");
  return { page, doc: () => page.evaluate(`${VIEW}.state.doc.toString()`), close: () => context.close() };
}

const paste = (page, text) =>
  page.evaluate((text) => {
    const data = new DataTransfer();
    data.setData("text/plain", text);
    const event = new ClipboardEvent("paste", { clipboardData: data, bubbles: true, cancelable: true });
    document.querySelector(".pm-cell-editor .cm-content").dispatchEvent(event);
  }, text);

async function check(id, run) {
  const cell = await inCell();
  try {
    await run(cell);
  } catch (e) {
    record(id, false, String(e.message).split("\n")[0]);
  } finally {
    await cell.close();
  }
}

try {
  await check("spelling", async ({ page, doc }) => {
    const squiggle = page.locator(".pm-cell-editor .cm-spell-error", { hasText: "wrold" });
    await squiggle.waitFor();
    await squiggle.click({ button: "right" });
    await page.locator(".spell-menu button.spell-item", { hasText: "world" }).click();
    await page.waitForTimeout(400);
    record("a misspelling in a cell is marked and corrected from its menu", (await doc()).includes("תא[hello world]"), await doc());
  });

  await check("paste", async ({ page, doc }) => {
    await paste(page, "one\ntwo\n");
    await page.waitForTimeout(400);
    record("pasted lines are line breaks in the cell", (await doc()).includes("תא[hello one\\\ntwowrold]"), await doc());
  });

  await check("undo", async ({ page, doc }) => {
    await page.keyboard.type("XY");
    await paste(page, "PASTED");
    await page.waitForTimeout(200);
    await page.keyboard.press("Control+z");
    await page.waitForTimeout(300);
    record("undo in a cell takes the paste and leaves what was typed", (await doc()).includes("תא[hello XYwrold]"), await doc());
  });

  await check("table gone", async ({ page, doc }) => {
    await page.evaluate(`(()=>{const v=${VIEW};const d=v.state.doc.toString();v.dispatch({changes:{from:d.indexOf("#"),to:d.indexOf("\\nend")}})})()`);
    await page.waitForTimeout(400);
    await page.keyboard.type("Z");
    await page.waitForTimeout(300);
    record("typing goes on in the document when the open table is taken away", (await doc()).includes("Z"), await doc());
  });
} finally {
  await app.close();
}

const failed = results.filter((ok) => !ok).length;
console.log(`  ${results.length - failed}/${results.length} passed`);
if (failed) process.exit(1);
