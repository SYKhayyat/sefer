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

  const TABLE = "start\n\n#טבלה(עמודות: 2, תא[alpha], תא[beta], תא[gamma], תא[delta])\n\nend";
  const middle = async (page, i) => {
    const b = await page.locator(".pm-table-wrap > table > tbody > tr > *").nth(i).boundingBox();
    return [b.x + b.width / 2, b.y + b.height / 2];
  };
  const drag = async (page, a, b) => {
    await page.mouse.move(...(await middle(page, a)));
    await page.mouse.down();
    await page.mouse.move(...(await middle(page, b)), { steps: 8 });
    await page.mouse.up();
    await page.waitForTimeout(400);
  };
  const marked = (page) => page.evaluate(`[...document.querySelectorAll(".pm-cell-selected")].map((c) => c.textContent).join()`);
  for (const [name, editing] of [["a drawn table", false], ["the cell being edited", true]]) {
    await check(`drag from ${name}`, TABLE, async (w) => {
      if (editing) {
        await w.page.mouse.click(...(await middle(w.page, 1)));
        await w.page.waitForSelector(".pm-cell-editor");
      }
      await drag(w.page, 1, 3);
      record(`drag from ${name} selects whole cells`, (await marked(w.page)) === "beta,delta", await marked(w.page));
      const shown = await w.shown();
      record(`drag from ${name} shows no source`, !/[#\[]/u.test(shown), JSON.stringify(shown));
      await w.page.keyboard.press("Delete");
      await w.page.waitForTimeout(300);
      const got = await w.doc();
      record(`Delete empties the cells dragged over (${name})`, got === TABLE.replace("beta", "").replace("delta", ""), JSON.stringify(got));
    });
  }
  await check("Shift+click", TABLE, async (w) => {
    await w.page.mouse.click(...(await middle(w.page, 0)));
    await w.page.waitForSelector(".pm-cell-editor");
    await w.page.keyboard.down("Shift");
    await w.page.mouse.click(...(await middle(w.page, 1)));
    await w.page.keyboard.up("Shift");
    await w.page.waitForTimeout(400);
    record("Shift+click selects the cells between", (await marked(w.page)) === "alpha,beta", await marked(w.page));
    await w.page.context().grantPermissions(["clipboard-read", "clipboard-write"]);
    await w.page.keyboard.press("Control+c");
    const clip = await w.page.evaluate("navigator.clipboard.readText()");
    record("copying cells gives their words", clip.replace(/\r/g, "") === "alpha\tbeta", JSON.stringify(clip));
    await w.page.keyboard.type("x");
    await w.page.waitForTimeout(300);
    record("typing goes into the first cell", (await w.doc()) === TABLE.replace("alpha", "x"), JSON.stringify(await w.doc()));
  });
} finally {
  await app.browser.close();
  app.server.close();
}
process.exit(results.every(Boolean) ? 0 : 1);
