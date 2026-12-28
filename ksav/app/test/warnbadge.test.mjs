// Warnings are a count on the status bar until the writer asks for them (#149).
//
// The list took a fifth of a 768px window and came up after every compile. An
// error still does, because there is no page to look at until it is fixed.

import { check, ok } from "./harness.mjs";
import { ONE_SOURCE, openApp } from "./pageserve.mjs";

/** A character no font can draw: the engine lays the page out and warns. */
const WARNS = "שלום 中\n";
/** A command that does not exist: no page is made. */
const FAILS = "#הדגשא שלום\n";

export async function run() {
  const app = await openApp({ panes: ONE_SOURCE, engine: true });
  if (app.skip) {
    console.log(`SKIPPED warnbadge: ${app.skip}`);
    ok("warnbadge: needs a built application and a browser", /no dist\/|chrom|browser/iu.test(app.skip), app.skip);
    return;
  }
  const { page, close } = app;
  const errors = [];
  page.on("pageerror", (e) => errors.push(String(e.message)));
  const write = (text) =>
    page.evaluate((body) => {
      const v = document.querySelector("[data-pane] .pane-host > .cm-editor .cm-content").cmView.rootView.view;
      v.dispatch({ changes: { from: 0, to: v.state.doc.length, insert: body } });
    }, text);
  /** What takes room: the list, the panes above it and the bar below. */
  const measure = () =>
    page.evaluate(() => {
      const height = (sel) => document.querySelector(sel).getBoundingClientRect().height;
      return { list: height("#diagnostics"), panes: height("main"), bar: height(".statusbar") };
    });
  const badge = page.locator("#diag-badge");
  const warnings = page.locator("#diagnostics .problem[data-severity=warning]");
  const came = (locator, state) => locator.waitFor({ state, timeout: 30000 }).then(() => true, () => false);
  try {
    await page.setViewportSize({ width: 1366, height: 768 });
    await write("שלום\n");
    await page.waitForTimeout(1500);
    const clean = await measure();

    await write(WARNS);
    ok("a warning puts its count on the status bar", await came(badge, "visible"));
    const closed = await measure();
    check("…with no list", await warnings.count(), 0);
    check("…taking no room from the text", [closed.list, closed.panes], [0, clean.panes]);
    check("…and no taller a status bar", closed.bar, clean.bar);

    await badge.click();
    ok("pressing the count opens the list", await came(warnings.first(), "visible"));
    check("…and says it is open", await badge.getAttribute("aria-expanded"), "true");

    await badge.click();
    check("pressing it again closes the list", await warnings.count(), 0);

    await write(FAILS);
    const row = page.locator("#diagnostics .problem[data-severity=error]").first();
    ok("an error is on screen without a press", await came(row, "visible"));
    ok("…and the warning count is gone", await came(badge, "hidden"));

    check("no page errors", errors, []);
  } finally {
    await close();
  }
}
