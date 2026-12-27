// The observer flush P4 removed, held in a real browser.
//
// `indent.test.mjs` holds where the width probe goes and when a measurement is
// owed; neither can see the thing P4 was about. CodeMirror watches its content
// element with a MutationObserver, and a probe span appended there is a
// mutation it did not make: it takes the record for the writer typing and reads
// the document back out of the DOM from the mutated place to the end. Only a
// browser runs that observer, so this file opens the built application, wraps
// `MutationObserver` before the app loads, types one character into the body's
// box and holds that no observer callback received a record of the probe span.
//
// The old probe was a `<span>` of 100 zeroes appended to `.cm-content` on every
// keystroke while the indent view was off. On that code the wrapped observer
// sees the span added and removed in the next flush and this file goes red.

import { check, ok } from "./harness.mjs";
import { existsSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { DIST, assertFreshBuild, baseOf, browser, serve, settingsBootFixture } from "./pageserve.mjs";

/** The document: a small body, so the test is about the observer and not size. */
const DOC = "#כותרת[שלום]\n\nטקסט עם מילה שגויה כאן.\n\n#הדגשה[עוד טקסט]\n";

export async function run() {
  if (!existsSync(join(DIST, "index.html"))) {
    console.log("SKIPPED observerflush: no dist/ — run `npm run build` first");
    ok("observerflush: no dist/ — the built application this file measures is absent", true);
    return;
  }
  if (!assertFreshBuild()) return;
  const { b, why } = await browser();
  if (!b) {
    console.log(`SKIPPED observerflush: ${why}`);
    ok("observerflush: no browser — the skip names what was absent", /chrom|browser|playwright/iu.test(why), why);
    return;
  }
  const { base } = baseOf(await readFile(join(DIST, "index.html"), "utf8"));
  const { server, origin } = await serve(base);
  try {
    for (const indentView of [false, true]) {
      const context = await b.newContext({ viewport: { width: 1440, height: 900 }, serviceWorkers: "block" });
      const boot = await settingsBootFixture();
      await context.addInitScript(
        ([doc, snapshot, indent]) => {
          localStorage.setItem("ksav.onboarded", "1");
          localStorage.setItem("ksav.doc", doc);
          if (indent) localStorage.setItem("ksav.settings", JSON.stringify({ indentView: true }));
          if (!window.__ksavSettings) window.__ksavSettings = snapshot;
          window.__probeRecords = [];
          const Real = window.MutationObserver;
          window.MutationObserver = class extends Real {
            constructor(cb) {
              super((records, obs) => {
                for (const r of records) {
                  const touched = [...(r.addedNodes || []), ...(r.removedNodes || [])];
                  for (const n of touched) {
                    if (n && n.nodeType === 1 && n.tagName === "SPAN" && n.textContent === "0".repeat(100)) {
                      window.__probeRecords.push({ type: r.type, target: String(r.target.className || r.target.tagName) });
                    }
                  }
                }
                return cb(records, obs);
              });
            }
          };
        },
        [DOC, boot, indentView],
      );
      const page = await context.newPage();
      try {
        await page.goto(origin, { waitUntil: "networkidle" });
        await page.waitForSelector(".cm-content", { timeout: 20_000 });
        await page.waitForTimeout(800);
        const typed = await page.evaluate(`(() => {
          const views = [...document.querySelectorAll(".cm-content")].map((el) => el.cmView?.view).filter(Boolean);
          const body = views.find((v) => !v.dom.closest("[data-scope-part='notes']") && !v.dom.querySelector(".notes-box-head")) ?? views[0];
          if (!body) return null;
          body.focus();
          const at = Math.min(8, body.state.doc.length);
          body.dispatch({ selection: { anchor: at } });
          window.__flushAt = window.__probeRecords.length;
          body.dispatch({ changes: { from: at, insert: "א" }, selection: { anchor: at + 1 }, userEvent: "input.type" });
          return body.state.doc.length;
        })()`);
        ok(`indent view ${indentView ? "on" : "off"}: the body's box took the keystroke`, typeof typed === "number" && typed > 0);
        await page.waitForTimeout(250);
        const flush = await page.evaluate("window.__probeRecords");
        const errors = await page.evaluate("window.__flushAt !== undefined");
        check(
          `indent view ${indentView ? "on" : "off"}: no observer flushed with a foreign probe record after a keystroke`,
          flush,
          [],
        );
        ok(`indent view ${indentView ? "on" : "off"}: the page ran the keystroke`, errors);
      } finally {
        await context.close();
      }
    }
  } finally {
    await b.close().catch(() => {});
    server.close();
  }
}
