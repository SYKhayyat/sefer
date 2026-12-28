// The visible half of the virtualized notes list.
//
// `notelist.test.mjs` proves the model (rows, the window, both directions of
// editing). This file proves the renderer `noteslistview.ts` builds on it:
// the rows it makes from a narrowing span, and — in the real window — that the
// list keeps only the rows near the viewport live, that typing in a row lands
// in the document, that Ctrl+Z in a row undoes on the shared primary history,
// and that ArrowUp/ArrowDown cross from one row to the next at an edge.

import { fileURLToPath } from "node:url";
import { check, ok, notOk } from "./harness.mjs";
import * as noteslistview from "../.tmp-test/noteslistview.mjs";
import { ONE_SOURCE, openApp } from "./pageserve.mjs";
import { importFile, openWindow } from "./rules/window.mjs";

/** A real sefer whose notes rows are tall enough to be far from the 48px estimate. */
const TALL_NOTES = fileURLToPath(new URL("./rules/corpus/gittin-perek-1.org", import.meta.url));

/** Run a page call, answering false when the page does not come back to the event loop in time. */
const within = (promise, ms = 5000) =>
  Promise.race([
    promise.then(() => true, () => false),
    new Promise((resolve) => setTimeout(() => resolve(false), ms)),
  ]);

const ROWS = () =>
  [...document.querySelectorAll(".nl-row .cm-content")].map((c) => c.cmView?.rootView?.view).filter(Boolean);

const ROW_IDS = () => [...document.querySelectorAll(".nl-row")].map((r) => r.dataset.row);

export async function run() {
  // ------------------------------------------------- the rows of a span

  {
    const doc = "אב#הערה[ראשונה]גד#הערה[שנייה]הו";
    const first = doc.indexOf("ראשונה");
    const second = doc.indexOf("שנייה");
    const span = {
      pieces: [
        { from: first, to: first + "ראשונה".length, marker: 2, label: "1" },
        { from: second, to: second + "שנייה".length, marker: doc.indexOf("#הערה", 3), label: "2" },
      ],
    };
    const rows = noteslistview.NotesListView.rowsOfSpan(doc, span);
    check("a span's pieces become one row each", rows.length, 2);
    check("a row holds only its own note's body text", rows.map((r) => r.text), ["ראשונה", "שנייה"]);
    check("a row carries the piece's range", rows[0].range, { from: first, to: first + 6 });
    check("…and the note's own label", rows.map((r) => r.label), ["1", "2"]);
    check("…and a unique id built from its marker and start", new Set(rows.map((r) => r.id)).size, 2);
    notOk("the two rows do not share an id", rows[0].id === rows[1].id);
  }

  for (const [what, span] of [
    ["null", null],
    ["gone", { gone: true, pieces: [] }],
    ["empty", { empty: true, pieces: [] }],
    ["away", { away: true, pieces: [] }],
  ]) {
    check(`a ${what} span has no rows`, noteslistview.NotesListView.rowsOfSpan("x", span), []);
  }

  {
    const rows = noteslistview.NotesListView.rowsOfSpan("x", {
      pieces: [{ from: 0, to: 1, marker: 0, label: "" }],
    });
    check("a piece without a label numbers itself from one", rows[0].label, "1");
  }

  // ------------------------------------------------- the list in the window

  const app = await openApp({ panes: ONE_SOURCE, engine: true });
  if (app.skip) {
    console.log(`SKIPPED noteslistview: ${app.skip}`);
    ok(
      "noteslistview: the window this file drives needs a built application and a browser — the skip names what was absent",
      /no dist\/|chrom|browser/iu.test(app.skip),
      app.skip,
    );
    return;
  }
  const { page, close } = app;
  const errors = [];
  page.on("pageerror", (e) => errors.push(String(e.message)));
  try {
    // Enough notes to be taller than the viewport, so only part of the list is
    // live at once.
    const DOC = Array.from({ length: 60 }, (_, i) => `#הערה[הערה ${i} בגוף הטקסט]`).join("\n");
    await page.evaluate(
      ([doc]) => {
        const c = document.querySelector("[data-pane] .pane-host > .cm-editor .cm-content");
        const v = c.cmView.rootView.view;
        v.focus();
        v.dispatch({ changes: { from: 0, to: v.state.doc.length, insert: doc }, selection: { anchor: 0 } });
      },
      [DOC],
    );
    const id = await page.evaluate(
      () => document.querySelector("[data-pane] .pane-host > .cm-editor .cm-content").closest("[data-pane]").dataset.pane,
    );
    await page.click(`[data-pane="${id}"] [data-pane-act="open-box"]`);
    await page.click(`[data-open-scope='{"part":"notes"}']`);
    await page.click('[data-open-mode="source"]');
    await page.waitForFunction(() => document.querySelectorAll("[data-pane] .nl-row").length > 0, null, { timeout: 5000 });

    // Virtualization: sixty notes, only the rows near the viewport are live.
    const before = await page.evaluate(ROW_IDS);
    ok("only the rows near the viewport are live", before.length > 0 && before.length < 60, `${before.length} live`);
    const spacers = await page.evaluate(() =>
      [...document.querySelectorAll(".nl-spacer")].map((s) => parseFloat(s.style.height) || 0),
    );
    ok("the spacers account for the rows outside the window", spacers.reduce((a, b) => a + b, 0) > 0, spacers);
    await page.evaluate(() => {
      const s = document.querySelector(".nl-scroller");
      s.scrollTop = s.scrollHeight;
      s.dispatchEvent(new Event("scroll"));
    });
    await page.waitForFunction((first) => document.querySelector(".nl-row")?.dataset.row !== first, before[0], { timeout: 3000 }).catch(() => {});
    const after = await page.evaluate(ROW_IDS);
    notOk("scrolling down swaps the live rows", after.length === 0 || after[0] === before[0]);

    // Typing in a row lands in the primary document.
    const typedText = "תוספת";
    await page.evaluate(
      ([rowsSrc]) => {
        const rows = new Function(`return (${rowsSrc})()`)();
        const v = rows[0];
        v.focus();
        v.dispatch({ selection: { anchor: v.state.doc.length } });
      },
      [ROWS.toString()],
    );
    await page.keyboard.insertText(typedText);
    await page.waitForFunction(
      ([text]) => document.querySelector("[data-pane] .pane-host > .cm-editor .cm-content")?.cmView?.rootView?.view.state.doc.toString().includes(text),
      [typedText],
      { timeout: 3000 },
    ).catch(() => {});
    const docAfterTyping = await page.evaluate(
      () => document.querySelector("[data-pane] .pane-host > .cm-editor .cm-content").cmView.rootView.view.state.doc.toString(),
    );
    ok("typing in a row lands in the primary document", docAfterTyping.includes(typedText), docAfterTyping.slice(0, 120));

    // Ctrl+Z in the row undoes on the primary's one history.
    await page.keyboard.press("Control+z");
    await page.waitForFunction(
      ([text]) => !document.querySelector("[data-pane] .pane-host > .cm-editor .cm-content")?.cmView?.rootView?.view.state.doc.toString().includes(text),
      [typedText],
      { timeout: 3000 },
    ).catch(() => {});
    const docAfterUndo = await page.evaluate(
      () => document.querySelector("[data-pane] .pane-host > .cm-editor .cm-content").cmView.rootView.view.state.doc.toString(),
    );
    notOk("Ctrl+Z in a row undoes that edit on the primary history", docAfterUndo.includes(typedText));

    // Arrow crossing: from the end of a row down into the start of the next.
    const pair = await page.evaluate((rowsSrc) => {
      const rows = new Function(`return (${rowsSrc})()`)();
      const rowEls = [...document.querySelectorAll(".nl-row")];
      const index = rows.map((v) => rowEls.findIndex((r) => r.contains(v.dom))).findIndex((i) => i >= 0 && i + 1 < rowEls.length);
      const a = rows.find((v) => rowEls[index].contains(v.dom));
      const b = rows.find((v) => rowEls[index + 1].contains(v.dom));
      if (!a || !b) return null;
      a.focus();
      a.dispatch({ selection: { anchor: a.state.doc.length } });
      return { ids: [rowEls[index].dataset.row, rowEls[index + 1].dataset.row], next: rowEls[index + 1].dataset.row };
    }, ROWS.toString());
    ok("two consecutive live rows are available to cross between", pair !== null);
    if (pair) {
      await page.keyboard.press("ArrowDown");
      await page.waitForFunction(
        ([next]) => document.activeElement?.closest(".nl-row")?.dataset.row === next,
        [pair.next],
        { timeout: 3000 },
      ).catch(() => {});
      const active = await page.evaluate(() => ({
        row: document.activeElement?.closest(".nl-row")?.dataset.row ?? null,
        head: document.activeElement?.cmView?.rootView?.view?.state.selection.main.head ?? null,
      }));
      check("ArrowDown at a row's end moves into the next row", active.row, pair.next);
      check("…at its start", active.head, 0);

      // And at the start of a row, ArrowUp crosses to the end of the previous.
      await page.keyboard.press("ArrowUp");
      await page.waitForFunction(
        ([prev]) => document.activeElement?.closest(".nl-row")?.dataset.row === prev,
        [pair.ids[0]],
        { timeout: 3000 },
      ).catch(() => {});
      const up = await page.evaluate(() => ({
        row: document.activeElement?.closest(".nl-row")?.dataset.row ?? null,
        head: document.activeElement?.cmView?.rootView?.view?.state.selection.main.head ?? null,
        len: document.activeElement?.cmView?.rootView?.view?.state.doc.length ?? null,
      }));
      check("ArrowUp at a row's start moves into the previous row", up.row, pair.ids[0]);
      check("…at its end", up.head, up.len);
    }

    // The window recomputed after a measurement must settle. With tall rows,
    // rebuilding the window rewrites the spacers above the viewport; the
    // browser's scroll anchoring then shifts `scrollTop`, which changes the
    // window again. If every measurement recomputes the window unconditionally
    // — and every recompute makes fresh row editors whose microtask measures
    // again — the list alternates between two windows and never yields a frame.
    {
      const { page: tall, errors: tallErrors, close: closeTall } = await openWindow(app);
      try {
        const failed = await importFile(tall, TALL_NOTES, "importOrg");
        check("the tall-notes document imports", failed, null);
        await tall.waitForTimeout(1500);
        const scrolled = await within(
          tall.evaluate(() => {
            const s = document.querySelector(".nl-scroller");
            s.scrollTop = s.scrollHeight;
            s.dispatchEvent(new Event("scroll"));
          }),
        );
        ok("the tall notes list scrolls to its end", scrolled);
        const alive =
          scrolled &&
          (await within(
            tall.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(() => r(true))))),
          ));
        ok("the list settles after measuring tall rows (a frame still runs)", alive);
        if (alive) {
          const rows = await tall.evaluate(() => [...document.querySelectorAll(".nl-row")].map((r) => r.dataset.row));
          await tall.waitForTimeout(300);
          const later = await tall.evaluate(() => [...document.querySelectorAll(".nl-row")].map((r) => r.dataset.row));
          check("…and the live rows stop churning", later, rows);
        }
        check("no page errors in the tall-notes window", tallErrors, []);
      } finally {
        await within(closeTall(), 5000);
      }
    }

    check("no page errors on the way", errors, []);
  } finally {
    await close();
  }
}
