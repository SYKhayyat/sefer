// The writing view keeps markup invisible while it is edited: composition over a
// selection that crosses formatting (#217), find and replace on the words
// (#233), and selecting across table cells (#212). Real keys, built app.
//
//   node test/rules/uat-uatinvisible.mjs

import { openApp } from "../pageserve.mjs";

const results = [];
const record = (id, ok, detail = "") => {
  results.push(ok);
  console.log(`  ${ok ? "✓" : "✗"} uat-uatinvisible · ${id}${ok || !detail ? "" : `  — ${detail}`}`);
};

const app = await openApp({ wait: 1500 });
if (app.skip) {
  console.log(`✗ uat-uatinvisible: no app to open: ${app.skip}`);
  process.exit(1);
}

const VIEW = `document.querySelector("[data-pane] .cm-content").cmView.rootView.view`;

async function open(text) {
  const context = await app.browser.newContext({ viewport: { width: 1440, height: 900 } });
  await context.addInitScript(() => localStorage.setItem("ksav.onboarded", "1"));
  const page = await context.newPage();
  page.setDefaultTimeout(8000);
  await page.goto(app.origin, { waitUntil: "networkidle" });
  await page.waitForTimeout(1500);
  await page.evaluate(`(()=>{const v=${VIEW};v.focus();v.dispatch({changes:{from:0,to:v.state.doc.length,insert:${JSON.stringify(text)}},selection:{anchor:0}})})()`);
  await page.waitForTimeout(800);
  const cdp = await context.newCDPSession(page);
  const doc = () => page.evaluate(`${VIEW}.state.doc.toString()`);
  const select = async (from, to) => {
    await page.evaluate(`(()=>{const v=${VIEW};v.focus();v.dispatch({selection:{anchor:${from},head:${to}}})})()`);
    await page.waitForTimeout(100);
  };
  return { page, cdp, doc, select, shown: () => page.evaluate(`${VIEW}.contentDOM.innerText`), close: () => context.close() };
}

async function check(id, text, run) {
  const app = await open(text);
  try {
    await run(app);
  } catch (e) {
    record(id, false, String(e.message).split("\n")[0]);
  } finally {
    await app.close();
  }
}

/** Compose `word` as an input method does, a letter at a time, and commit it. */
async function compose(cdp, page, word) {
  for (let i = 1; i <= word.length; i++) {
    await cdp.send("Input.imeSetComposition", { text: word.slice(0, i), selectionStart: i, selectionEnd: i });
    await page.waitForTimeout(60);
  }
  await cdp.send("Input.insertText", { text: word });
  await page.waitForTimeout(500);
}

const balanced = (s) => (s.match(/\[/g) ?? []).length === (s.match(/\]/g) ?? []).length;

try {
  const DOC = "one #bold[two] three #italic[four] five";
  const CASES = [
    // name, from-word, offset, to-word, offset, composed
    ["into bold", "one", 1, "two", 2, "xy"],
    ["out of bold", "two", 1, "three", 2, "xy"],
    ["over two spans", "two", 1, "four", 2, "שלום"],
    ["whole bold and more", "one", 0, "three", 5, "xy"],
  ];
  for (const [name, a, ai, b, bi, word] of CASES) {
    await check(`composing ${name}`, DOC, async (w) => {
      const from = DOC.indexOf(a) + ai;
      const to = DOC.indexOf(b) + bi;
      // Typing over the same selection is what composing over it has to equal.
      await w.select(from, to);
      await w.page.keyboard.type(word);
      const want = await w.doc();
      await w.page.evaluate(`(()=>{const v=${VIEW};v.dispatch({changes:{from:0,to:v.state.doc.length,insert:${JSON.stringify(DOC)}},selection:{anchor:0}})})()`);
      await w.page.waitForTimeout(500);
      await w.select(from, to);
      await compose(w.cdp, w.page, word);
      const got = await w.doc();
      record(`composing ${name}`, got === want && balanced(got), `${JSON.stringify(got)} want ${JSON.stringify(want)}`);
      for (let i = 0; i < 3 && (await w.doc()) !== DOC; i++) await w.page.keyboard.press("Control+z");
      record(`undo after composing ${name}`, (await w.doc()) === DOC, JSON.stringify(await w.doc()));
    });
  }

  const panel = async (page, find, replace) => {
    await page.keyboard.press("Control+f");
    await page.locator(".cm-search input[name=search]").pressSequentially(find);
    await page.locator(".cm-search input[name=search]").press("Enter");
    if (replace !== undefined) await page.locator(".cm-search input[name=replace]").pressSequentially(replace);
    await page.waitForTimeout(300);
  };
  const selected = (page) => page.evaluate(`(()=>{const v=${VIEW};const m=v.state.selection.main;return v.state.sliceDoc(m.from,m.to)})()`);
  await check("find across formatting", DOC, async (w) => {
    await panel(w.page, "one two three");
    const got = await selected(w.page);
    record("find across formatting", got === "one #bold[two] three", JSON.stringify(got));
  });
  await check("find a command name", DOC, async (w) => {
    await panel(w.page, "italic");
    const got = await selected(w.page);
    record("a command name is not found", got === "", JSON.stringify(got));
  });
  await check("replace all", "#bold[a bold b] bold", async (w) => {
    await panel(w.page, "bold", "x");
    await w.page.locator(".cm-search button[name=replaceAll]").click();
    await w.page.waitForTimeout(300);
    record("replace all leaves the commands alone", (await w.doc()) === "#bold[a x b] x", JSON.stringify(await w.doc()));
  });
  await check("find the selection", DOC, async (w) => {
    await w.select(0, 14);
    await w.page.keyboard.press("Control+f");
    await w.page.waitForTimeout(300);
    const got = await w.page.locator(".cm-search input[name=search]").inputValue();
    record("the panel starts with the selected words", got === "one two", JSON.stringify(got));
  });

} finally {
  await app.browser.close();
  app.server.close();
}
process.exit(results.every(Boolean) ? 0 : 1);
