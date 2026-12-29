// The context strip's two modes (work/kstrip).
//
// `reserved` (the default) keeps the strip's 39px band in the layout even while
// it is closed, so the text below never moves when the caret enters a list,
// table or heading (#345). `floating` removes that band and lets the open strip
// sit over the top of the page; because it is out of flow, the text still does
// not move. This checks both modes in the built application: the reserved band
// has height, the floating host does not, and opening the strip leaves the text
// at the same vertical position in either mode.

import { check, ok } from "./harness.mjs";
import { openApp } from "./pageserve.mjs";

const READ = () => {
  const bar = document.getElementById("context-bar");
  const host = document.getElementById("context-host");
  const editor = document.querySelector(".cm-content");
  return {
    mode: document.documentElement.dataset.contextStrip,
    textTop: editor ? Math.round(editor.getBoundingClientRect().top) : null,
    barHeight: bar ? Math.round(bar.getBoundingClientRect().height) : null,
    hostHeight: host ? Math.round(host.getBoundingClientRect().height) : null,
    position: bar ? getComputedStyle(bar).position : "",
    open: bar?.classList.contains("open") ?? false,
  };
};

async function inMode(setting) {
  const app = await openApp({ wait: 1200, writerView: true, settings: { contextStrip: setting } });
  if (app.skip) {
    console.log(`SKIPPED contextstrip: ${app.skip}`);
    ok("contextstrip: the built application is absent — the skip names why", /dist\//u.test(app.skip), app.skip);
    return;
  }
  const { page, close } = app;
  try {
    const closed = await page.evaluate(READ);
    check(`the ${setting} mode is on`, closed.mode, setting);
    const opened = await page.evaluate(() => {
      const bar = document.getElementById("context-bar");
      bar.classList.add("open");
      return true;
    });
    ok(`the ${setting} bar can be opened`, opened);
    const after = await page.evaluate(READ);
    check(`the text does not move when the ${setting} bar opens (#345)`, after.textTop, closed.textTop);
    if (setting === "reserved") {
      ok("the reserved mode keeps a non-zero band while closed", closed.barHeight >= 39, `${closed.barHeight}px`);
      check("and it does not change height when open", after.barHeight, closed.barHeight);
    } else {
      check("the floating mode reserves no band while closed", closed.hostHeight, 0);
      check("and the strip itself is out of flow", closed.position, "absolute");
      ok("which is why the text does not move", after.textTop === closed.textTop);
    }
  } finally {
    await close();
  }
}

// The same promise through the path a writer takes (#150): the caret goes into
// a list or a table and out again, the strip fills and empties, and no line of
// the text moves. A floating strip must also leave the caret's line uncovered,
// including when that line is the first of the page.
const STRUCTURES = {
  list: "#רשימה(\n  פריט[א],\n  פריט[ב],\n)\nסוף",
  table: "#טבלה(\n  עמודות: 2,\n  תא[א],\n  תא[ב],\n)\nסוף",
  // All on the first line, which is where a floating strip would sit on it.
  "first-line table": "#טבלה(עמודות: 2, תא[א], תא[ב])\nסוף",
};

const SET = ({ doc, anchor }) => {
  const v = document.querySelector(".cm-content").cmView.rootView.view;
  v.focus();
  v.dispatch({ changes: { from: 0, to: v.state.doc.length, insert: doc }, selection: { anchor } });
};

const MOVE = (anchor) => {
  document.querySelector(".cm-content").cmView.rootView.view.dispatch({ selection: { anchor } });
};

const PLACE = () => {
  const v = document.querySelector(".cm-content").cmView.rootView.view;
  const bar = document.getElementById("context-bar").getBoundingClientRect();
  const caret = v.coordsAtPos(v.state.selection.main.head);
  return {
    lineTop: Math.round(document.querySelector(".cm-content").getBoundingClientRect().top),
    covered: bar.top < caret.bottom - 1 && bar.bottom > caret.top + 1,
  };
};

async function withCaret(setting) {
  const app = await openApp({ wait: 1500, writerView: true, engine: true, settings: { contextStrip: setting } });
  if (app.skip) {
    console.log(`SKIPPED contextstrip caret: ${app.skip}`);
    ok("contextstrip caret: the built application is absent — the skip names why", /dist\/|chrom|browser|engine/iu.test(app.skip), app.skip);
    return;
  }
  const { page, close } = app;
  try {
    await page.setViewportSize({ width: 1440, height: 900 });
    for (const [name, doc] of Object.entries(STRUCTURES)) {
      const inside = doc.indexOf("[א") + 2;
      const outside = doc.length;
      await page.evaluate(SET, { doc, anchor: outside });
      await page.waitForSelector("#context-bar:not(.open)", { state: "attached", timeout: 5000 });
      await page.waitForTimeout(500);
      const before = await page.evaluate(PLACE);
      await page.evaluate(MOVE, inside);
      await page.waitForSelector("#context-bar.open", { timeout: 5000 });
      await page.waitForTimeout(500);
      const within = await page.evaluate(PLACE);
      check(`${setting}: entering a ${name} does not move the text (#150)`, within.lineTop, before.lineTop);
      ok(`${setting}: the strip in a ${name} does not cover the caret's line`, !within.covered);
      await page.evaluate(MOVE, outside);
      await page.waitForSelector("#context-bar:not(.open)", { state: "attached", timeout: 5000 });
      const after = await page.evaluate(PLACE);
      check(`${setting}: leaving a ${name} does not move the text (#150)`, after.lineTop, before.lineTop);
    }
  } finally {
    await close();
  }
}

export async function run() {
  await inMode("reserved");
  await inMode("floating");
  await withCaret("reserved");
  await withCaret("floating");
}
