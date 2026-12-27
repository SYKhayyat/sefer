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

export async function run() {
  await inMode("reserved");
  await inMode("floating");
}
