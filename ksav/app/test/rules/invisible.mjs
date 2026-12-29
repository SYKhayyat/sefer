// Markup stays invisible (docs/markup-invisible.md): one document holding every
// construct, read back through everything that shows or hands out its words —
// the writing view, its outline and titles, a copy and a drag. No source
// punctuation the writer did not type may appear in any of them.
//
//   node test/rules/invisible.mjs      (needs `npm run build:wasm`)

import { openApp } from "../pageserve.mjs";

const results = [];
const record = (id, ok, detail = "") => {
  results.push(ok);
  console.log(`  ${ok ? "✓" : "✗"} invisible · ${id}${ok || !detail ? "" : `  — ${detail}`}`);
};

const app = await openApp({ wait: 1500 });
if (app.skip) {
  console.log(`✗ invisible: no app to open: ${app.skip}`);
  process.exit(1);
}

// The words are letters only, so any mark that turns up was the source's.
const DOC = [
  "#set text(\n  size: 12pt,\n)",
  "#let helper = 1",
  "#show heading: it => it",
  "#{ let other = 2 }",
  "= ראשית <opening>",
  "#כותרת2[שנית #הדגשה[מודגשת]]",
  "אלף *בולט* _נטוי_ #נטוי[אחר] @opening -- גימל --- דלת~הא ...",
  "- פריט\n- עוד\n  - פנימי",
  "+ ראשון\n+ שני",
  "#רשימה(פריט[תפוח], פריט[אגס])",
  "/ מונח: פירוש",
  "חשבון $x^2$ כאן #linebreak() שם",
  '#link("https://example.org")[קישור]',
  "```\nקוד\n``` ו `עוד קוד`",
  "// הערת מקור",
  "/* הערה נוספת */",
  'מלה#הערה[ביאור #הדגשה[חשוב]] ו#מקור_חי(מקור: "girsa:berakhot/2a")[ברכות ב]',
  "#טבלה(עמודות: 2, תא[ימין], תא[*שמאל*])",
  "#מרכז[אמצע]",
  "#פקודה_לא_ידועה(3)",
  "#תוכן()",
  "סוף",
].join("\n\n");

/** What only source has. Addresses and numbering dots are words, so not these. */
const SOURCE = /[#$@<>*_`\\{}[\]~]|--|\/\/|\/\*|girsa:|^\s*(=+|\+|\/)\s|size:|12pt|helper|other|=>/mu;
const leak = (text) => {
  // A footnote's number, as the copied HTML writes it, is not source.
  const s = text.replace(/\[\d+\]/g, "");
  const m = SOURCE.exec(s);
  return m ? JSON.stringify(s.slice(Math.max(0, m.index - 30), m.index + 30)) : "";
};
const clean = (id, text, mustHold = "ראשית") => {
  const found = leak(text);
  record(id, !found && text.includes(mustHold), found || `without ${mustHold}: ${JSON.stringify(text.slice(0, 80))}`);
};

try {
  const context = await app.browser.newContext({ viewport: { width: 1440, height: 1600 }, serviceWorkers: "block" });
  await context.grantPermissions(["clipboard-read", "clipboard-write"], { origin: app.origin });
  await context.addInitScript(() => {
    localStorage.setItem("ksav.onboarded", "1");
    const s = JSON.parse(localStorage.getItem("ksav.settings") || "{}");
    s.outline = true;
    localStorage.setItem("ksav.settings", JSON.stringify(s));
  });
  const page = await context.newPage();
  page.setDefaultTimeout(8000);
  await page.goto(app.origin, { waitUntil: "networkidle" });
  await page.waitForTimeout(1500);
  await page.locator("[data-pane] .cm-content").first().click();
  await page.evaluate((text) => {
    const view = document.querySelector("[data-pane] .cm-content").cmView.rootView.view;
    view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: text }, selection: { anchor: text.length } });
    view.focus();
  }, DOC);
  await page.waitForTimeout(4000);

  const content = page.locator("[data-pane] .cm-content").first();
  clean("the writing view", await content.innerText(), "סוף");
  const outline = page.locator("#outline-drawer");
  // It lists `#כותרת` headings; a shorthand one is not yet among them.
  clean("the outline", (await outline.count()) ? await outline.innerText() : "", "שנית");
  clean("the window title", await page.title());

  await page.keyboard.press("Control+a");
  await page.keyboard.press("Control+c");
  await page.waitForTimeout(3000);
  const copied = await page.evaluate(async () => {
    const out = {};
    for (const item of await navigator.clipboard.read()) {
      for (const type of item.types) out[type] = await (await item.getType(type)).text();
    }
    // The HTML is judged by what it shows; its tags and attributes are not words.
    const html = new DOMParser().parseFromString(out["text/html"] ?? "", "text/html");
    return { plain: (out["text/plain"] ?? "").replace(/\r\n/g, "\n"), html: html.body.textContent ?? "" };
  });
  clean("a copy, as plain text", copied.plain);
  clean("a copy, as HTML", copied.html);

  const dragged = await page.evaluate(() => {
    const data = new DataTransfer();
    const at = document.querySelector("[data-pane] .cm-content");
    at.dispatchEvent(new DragEvent("dragstart", { dataTransfer: data, bubbles: true, cancelable: true }));
    const html = new DOMParser().parseFromString(data.getData("text/html"), "text/html");
    const out = { plain: data.getData("text/plain"), html: html.body.textContent ?? "" };
    at.dispatchEvent(new DragEvent("dragend", { dataTransfer: data, bubbles: true }));
    return out;
  });
  clean("a drag, as plain text", dragged.plain);
  clean("a drag, as HTML", dragged.html);
  await context.close();
} catch (e) {
  record("the check ran", false, String(e.message).split("\n")[0]);
} finally {
  await app.browser.close();
  app.server.close();
}

const failed = results.filter((ok) => !ok).length;
console.log(`invisible: ${results.length - failed}/${results.length}`);
process.exit(failed ? 1 : 0);
