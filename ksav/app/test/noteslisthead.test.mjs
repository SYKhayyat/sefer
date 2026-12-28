// The hidden head editor of a notes-list pane, measured.
//
// The list draws its notes as virtualized row editors and keeps the pane's own
// editor as a 1px hidden head holding the box's state and the whole document.
// This file asks what that head costs on a large document (~600 KB of text)
// and whether the keyboard can reach it or type into it. The cost numbers are
// printed for the report; the checks here are the properties that must hold:
// the head is out of sight, Tab never lands in it, and asking the box's view to
// focus puts the keyboard in a visible row.

import { check, ok, notOk } from "./harness.mjs";
import { ONE_SOURCE, openApp } from "./pageserve.mjs";

/** A document of ~600 000 characters: long paragraphs and 850 notes. */
function bigDoc() {
  const para = "זהו טקסט ארוך לבדיקת הגודל של המסמך עם מילים רבות ושונות. ".repeat(10);
  const parts = [];
  for (let i = 0; i < 720; i++) {
    parts.push(`${para}#הערה[הערה מספר ${i} ${para.slice(0, 220)}]\n`);
  }
  return parts.join("\n");
}

/** The page's JS heap in MB, when the browser exposes it. */
const heap = (page) =>
  page.evaluate(() => (performance.memory ? Math.round(performance.memory.usedJSHeapSize / 1048576) : null));

export async function run() {
  const app = await openApp({ panes: ONE_SOURCE, engine: true, wait: 3000 });
  if (app.skip) {
    console.log(`SKIPPED noteslisthead: ${app.skip}`);
    ok("noteslisthead: needs a built application and a browser", /no dist\/|chrom|browser/iu.test(app.skip), app.skip);
    return;
  }
  const { page, close } = app;
  const errors = [];
  page.on("pageerror", (e) => errors.push(String(e.message)));
  try {
    const doc = bigDoc();
    const heapBefore = await heap(page);
    const loaded = await page.evaluate(([text]) => {
      const c = document.querySelector("[data-pane] .pane-host > .cm-editor .cm-content");
      const v = c.cmView.rootView.view;
      v.focus();
      const t0 = performance.now();
      v.dispatch({ changes: { from: 0, to: v.state.doc.length, insert: text }, selection: { anchor: 0 } });
      return { ms: performance.now() - t0, len: v.state.doc.length };
    }, [doc]);
    const heapLoaded = await heap(page);
    console.log(
      `  hidden head cost: doc ${doc.length} chars, load ${loaded.ms.toFixed(1)} ms, heap ${heapBefore} -> ${heapLoaded} MB before the notes list`,
    );

    const id = await page.evaluate(
      () => document.querySelector("[data-pane] .pane-host > .cm-editor .cm-content").closest("[data-pane]").dataset.pane,
    );
    const openStart = Date.now();
    await page.click(`[data-pane="${id}"] [data-pane-act="open-box"]`);
    await page.click('[data-open-scope=\'{"part":"notes"}\']');
    await page.click('[data-open-mode="source"]');
    await page.waitForFunction(() => document.querySelectorAll("[data-pane] .nl-row").length > 0, null, { timeout: 15000 });
    const openMs = Date.now() - openStart;
    const heapOpen = await heap(page);
    const metrics = await page.evaluate(() => {
      const head = document.querySelector(".cm-editor.nl-head");
      const headContent = head?.querySelector(".cm-content");
      const hv = headContent?.cmView?.rootView?.view ?? null;
      let headNodes = 0;
      if (head) {
        const walk = (n) => {
          headNodes += 1;
          for (const c of n.children) walk(c);
        };
        walk(head);
      }
      return {
        heads: document.querySelectorAll(".cm-editor.nl-head").length,
        allEditors: document.querySelectorAll(".cm-editor").length,
        rows: document.querySelectorAll(".nl-row").length,
        headDocLen: hv?.state.doc.length ?? null,
        headNodes,
        headRect: head ? (({ width, height }) => ({ width, height }))(head.getBoundingClientRect()) : null,
      };
    });
    console.log(
      `  hidden head cost: open ${openMs} ms, heap ${heapLoaded} -> ${heapOpen} MB, head ${JSON.stringify(metrics)}`,
    );

    check("there is one hidden head and it holds the whole document", metrics.heads, 1);
    check("…its document is the full text", metrics.headDocLen, doc.length);
    check("…its box is 1px square", metrics.headRect, { width: 1, height: 1 });
    ok("only a handful of row editors are live for a large list", metrics.rows > 0 && metrics.rows < 20, `${metrics.rows} live`);

    // Typing cost: 10 characters inserted one at a time, timed synchronously
    // through dispatch, in a visible row and in the body pane.
    const typing = await page.evaluate(async () => {
      const measure = async (v) => {
        v.focus();
        v.dispatch({ selection: { anchor: 0 } });
        const sync = [];
        for (let i = 0; i < 10; i++) {
          const t0 = performance.now();
          v.dispatch({ changes: { from: 0, insert: "א" }, selection: { anchor: 1 }, userEvent: "input.type" });
          sync.push(performance.now() - t0);
          await new Promise((r) => requestAnimationFrame(r));
        }
        return sync.map((t) => Math.round(t * 10) / 10);
      };
      const row = document.querySelector(".nl-row .cm-content")?.cmView?.rootView?.view;
      const body = document.querySelector(".cm-editor:not(.nl-head):not(.nl-row-editor) .cm-content")?.cmView?.rootView?.view;
      const out = {};
      if (row) out.rowSyncMs = await measure(row);
      if (body) out.bodySyncMs = await measure(body);
      return out;
    });
    console.log(`  hidden head cost: per-character dispatch ${JSON.stringify(typing)}`);

    // The keyboard: Tab from a row must never land in the hidden head.
    await page.evaluate(() => document.querySelector(".nl-row .cm-content")?.cmView?.rootView?.view?.focus());
    const stops = [];
    for (let i = 0; i < 16; i++) {
      await page.keyboard.press("Tab");
      stops.push(
        await page.evaluate(() => {
          const a = document.activeElement;
          return {
            inHead: !!a?.closest?.(".cm-editor.nl-head"),
            inRow: !!a?.closest?.(".nl-row"),
            tag: a?.tagName ?? null,
          };
        }),
      );
    }
    notOk("Tab never lands in the hidden head", stops.some((s) => s.inHead), JSON.stringify(stops.filter((s) => s.inHead)));
    ok("Tab does reach the visible row editors", stops.some((s) => s.inRow), JSON.stringify(stops.slice(0, 4)));

    // Asking the box's own view to focus is the path the application uses; it
    // must land in a visible row, never in the hidden head.
    const focused = await page.evaluate(() => {
      const head = document.querySelector(".cm-editor.nl-head .cm-content");
      const v = head?.cmView?.rootView?.view;
      if (!v) return { found: false };
      v.focus();
      return { found: true, activeInHead: !!document.activeElement?.closest?.(".cm-editor.nl-head"), activeInRow: !!document.activeElement?.closest?.(".nl-row") };
    });
    ok("the head exists", focused.found);
    notOk("head.focus() does not leave the keyboard in the hidden head", focused.activeInHead);
    ok("…it puts the keyboard in a visible row", focused.activeInRow, JSON.stringify(focused));

    check("no page errors", errors, []);
  } finally {
    await close();
  }
}
