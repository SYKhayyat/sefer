// A copy from the writer is formatted and clean text for any other
// application, and the source again when it is pasted into Ksav. Real keys and
// the real clipboard.
//
//   node test/rules/copypaste.mjs      (needs `npm run build:wasm`)

import { judge } from "./expected.mjs";
import { openApp } from "../pageserve.mjs";

const results = [];
const record = (id, ok, detail) => {
  results.push({ id: `copy · ${id}`, ok: !!ok, detail });
  console.log(`  ${ok ? "✓" : "✗"} copy · ${id}${ok || !detail ? "" : `  — ${detail}`}`);
};

const app = await openApp({ ribbon: true, wait: 1500 });
if (app.skip) {
  console.log(`✗ copy: no app to open: ${app.skip}`);
  process.exit(1);
}
const errors = [];

async function openPane(mode) {
  const context = await app.browser.newContext({ viewport: { width: 1440, height: 900 }, serviceWorkers: "block" });
  await context.grantPermissions(["clipboard-read", "clipboard-write"], { origin: app.origin });
  await context.addInitScript((mode) => {
    localStorage.setItem("ksav.onboarded", "1");
    localStorage.setItem("ksav.writerView", mode === "writer" ? "1" : "0");
    const s = JSON.parse(localStorage.getItem("ksav.settings") || "{}");
    delete s.tabs;
    s.panes = { kind: "leaf", id: "p1", view: { scope: { part: "file" }, mode }, link: { leader: null, mode: "unlinked" }, scrollTop: 0 };
    localStorage.setItem("ksav.settings", JSON.stringify(s));
  }, mode);
  const page = await context.newPage();
  page.on("pageerror", (e) => errors.push(String(e.message ?? e).split("\n")[0]));
  await page.goto(app.origin, { waitUntil: "networkidle" });
  await page.waitForTimeout(1500);
  return { context, page };
}

let { context, page } = await openPane("writer");

async function put(text, at = 0) {
  await page.locator("[data-pane] .cm-content").first().click();
  await page.evaluate(
    ({ text, at }) => {
      const view = document.querySelector("[data-pane] .cm-content").cmView.rootView.view;
      view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: text }, selection: { anchor: at } });
      view.focus();
    },
    { text, at },
  );
  await page.waitForTimeout(150);
}
const doc = () =>
  page.evaluate(() => document.querySelector("[data-pane] .cm-content").cmView.rootView.view.state.doc.toString());
const clipboard = () =>
  page.evaluate(async () => {
    const out = {};
    for (const item of await navigator.clipboard.read()) {
      for (const type of item.types) out[type] = await (await item.getType(type)).text();
    }
    if (out["text/plain"]) out["text/plain"] = out["text/plain"].replace(/\r\n/g, "\n");
    return out;
  });
const clean = (s) => !!s && !/[#[\]]/u.test(s);
const press = async (k) => {
  await page.keyboard.press(k);
  await page.waitForTimeout(200);
};
/** A copy or cut, and the engine's answer, which replaces what went first. */
const take = async (k) => {
  await page.keyboard.press(k);
  await page.waitForTimeout(2500);
};

const SOURCE = "#כותרת1[פתיחה]\n\nאלף #הדגשה[בית] גימל#הערה[ביאור]\n\n#רשימה(פריט[אחד], פריט[שתים])";

try {
  // Real keys select: Ctrl+A here, Shift+arrows below.
  await put(SOURCE);
  await press("Control+a");
  await take("Control+c");
  let got = await clipboard();
  record("Ctrl+C: the plain text has no markup", clean(got["text/plain"]), JSON.stringify(got["text/plain"]));
  record("Ctrl+C: the HTML is formatted", /<h1[^>]*>.*פתיחה/u.test(got["text/html"]) && /<(b|strong)>בית/u.test(got["text/html"]) && /<li>/u.test(got["text/html"]), got["text/html"]);
  await put("");
  await press("Control+v");
  record("Ctrl+V back into Ksav restores the source", (await doc()) === SOURCE, JSON.stringify(await doc()));

  await put(SOURCE);
  await press("Control+a");
  await take("Control+x");
  got = await clipboard();
  record("Ctrl+X: the plain text has no markup", clean(got["text/plain"]) && got["text/plain"].includes("בית"), JSON.stringify(got["text/plain"]));
  record("Ctrl+X empties the selection", (await doc()).trim() === "", JSON.stringify(await doc()));
  await press("Control+v");
  record("…and Ctrl+V brings it back", (await doc()) === SOURCE, JSON.stringify(await doc()));

  // Before the engine has answered, the clipboard holds the source.
  await put(SOURCE);
  await press("Control+a");
  await page.keyboard.press("Control+x");
  await page.keyboard.press("Control+v");
  await page.waitForTimeout(500);
  record("a cut pasted at once is the source again", (await doc()) === SOURCE, JSON.stringify(await doc()));

  // Raw Typst a writer may type: none of it reaches another application.
  const RAW = "#set text(\n  size: 12pt,\n)\n#{ let a = 1 }\n\n= ראש\n\nאלף $x$ -- בית#linebreak()גימל <l>\n\n/ מונח: פירוש\n\n- אחד\n  - שתים\n";
  await put(RAW);
  await press("Control+a");
  await take("Control+c");
  got = await clipboard();
  record(
    "raw Typst leaks into neither form",
    !/size|let a|\$|--|#|<l>|\/ /u.test(got["text/plain"]) && !/size:|let a|#/u.test(got["text/html"]) && got["text/plain"].includes("שתים") && got["text/plain"].includes("פירוש"),
    JSON.stringify(got),
  );

  // Dragging out: the data is there when `dragstart` returns.
  await put(SOURCE);
  await press("Control+a");
  await page.waitForTimeout(2000);
  const dragged = await page.evaluate(() => {
    const data = new DataTransfer();
    const at = document.querySelector("[data-pane] .cm-content");
    at.dispatchEvent(new DragEvent("dragstart", { dataTransfer: data, bubbles: true, cancelable: true }));
    const out = { plain: data.getData("text/plain"), html: data.getData("text/html") };
    at.dispatchEvent(new DragEvent("dragend", { dataTransfer: data, bubbles: true }));
    return out;
  });
  record("a drag hands over words and formatting", clean(dragged.plain) && dragged.plain.includes("בית") && /<(b|strong)>/u.test(dragged.html), JSON.stringify(dragged));

  // The buttons, where the browser refuses `execCommand`.
  for (const how of ["Copy", "Cut"]) {
    await put(SOURCE);
    await press("Control+a");
    await page.evaluate(() => {
      document.execCommand = () => false;
      return navigator.clipboard.writeText("stale");
    });
    const label = await page.evaluate((how) => {
      const s = JSON.parse(localStorage.getItem("ksav.settings") || "{}");
      return { Copy: ["Copy", "העתקה"], Cut: ["Cut", "גזירה"] }[how][s.lang === "en" ? 0 : 1];
    }, how);
    await press("Control+k");
    await page.keyboard.type(label);
    await page.keyboard.press("Enter");
    await page.waitForTimeout(2500);
    got = await clipboard();
    record(`the ${how} button without execCommand: no markup`, clean(got["text/plain"]) && got["text/plain"].includes("בית"), JSON.stringify(got["text/plain"]));
    if (how === "Cut") record("…and it cut", (await doc()).trim() === "", JSON.stringify(await doc()));
    await page.evaluate(() => delete document.execCommand);
  }

  // Part of a mark, through the keys.
  const half = "א #הדגשה[בית] ג";
  await put(half);
  for (let i = 0; i < 4; i++) await press("Shift+ArrowLeft");
  await take("Control+c");
  got = await clipboard();
  record("a selection into a bold word keeps it bold", got["text/plain"] === "א ב" && /<(b|strong)>ב</u.test(got["text/html"]), JSON.stringify(got));

  // The commands, from the palette.
  for (const [name, id, want] of [
    ["plain text", "copyPlain", (t) => clean(t) && t.includes("בית")],
    ["Org", "copyOrg", (t) => t.includes("* פתיחה") && t.includes("*בית*")],
    ["Markdown", "copyMarkdown", (t) => t.includes("# פתיחה") && t.includes("**בית**")],
    ["with formatting", "copyForWord", (t) => clean(t) && t.includes("בית")],
  ]) {
    await put(SOURCE);
    await press("Control+a");
    await page.evaluate(() => navigator.clipboard.writeText("stale"));
    const label = await page.evaluate((id) => {
      const s = JSON.parse(localStorage.getItem("ksav.settings") || "{}");
      return { copyPlain: ["Copy as plain text", "העתקה כטקסט נקי"], copyOrg: ["Copy as Org", "העתקה כ‑Org"], copyMarkdown: ["Copy as Markdown", "העתקה כ‑Markdown"], copyForWord: ["Copy with formatting", "העתקה עם עיצוב"] }[id][s.lang === "en" ? 0 : 1];
    }, id);
    await press("Control+k");
    await page.keyboard.type(label);
    await press("Enter");
    await page.waitForTimeout(id === "copyForWord" ? 8000 : 1500);
    const out = await clipboard();
    record(`Copy ${name}`, want(out["text/plain"] ?? ""), JSON.stringify(out["text/plain"]));
  }

  // A table cell, which has an editor of its own.
  const table = "#טבלה(עמודות: 2, תא[#הדגשה[תוך]], תא[שני])\n\nסוף";
  await put(table, table.length);
  await page.locator("[data-pane] .cm-content td").first().click();
  await page.waitForTimeout(400);
  await press("Control+a");
  await page.evaluate(() => navigator.clipboard.writeText("stale"));
  await take("Control+c");
  got = await clipboard();
  record("a table cell copies clean, formatted text", got["text/plain"] === "תוך" && /<(b|strong)>תוך/u.test(got["text/html"] ?? ""), JSON.stringify(got));

  // The code view keeps copying source.
  await context.close();
  ({ context, page } = await openPane("source"));
  await put(half);
  await press("Control+a");
  await press("Control+c");
  got = await clipboard();
  record("the code view copies source", got["text/plain"] === half, JSON.stringify(got["text/plain"]));
} catch (e) {
  record("the run finished", false, String(e?.message ?? e).split("\n")[0]);
}

record("nothing threw", errors.length === 0, errors.slice(0, 3).join(" | "));
await context.close();
await app.close();
const red = judge("copy", results, { complete: true });
process.exit(red ? 1 : 0);
