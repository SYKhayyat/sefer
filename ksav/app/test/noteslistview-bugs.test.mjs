// Focused reproductions for the virtualized notes list, driven in the real window.
//
// Each case is one of the hazards the list was landed with: editing a footnote
// while another pane edits the same document, undo/redo after editing in the
// list, deleting a footnote that is open in a row, nested footnotes, and very
// fast typing.

import { check, ok } from "./harness.mjs";
import { ONE_SOURCE, openApp } from "./pageserve.mjs";

const within = (promise, ms = 5000) =>
  Promise.race([
    promise.then(() => true, () => false),
    new Promise((resolve) => setTimeout(() => resolve(false), ms)),
  ]);

const BODY_VIEW = () => {
  const p = [...document.querySelectorAll("[data-pane]")].find((x) => !x.querySelector(".cm-notes-list"));
  const c = [...p.querySelectorAll(".cm-content")].find((c) => !c.closest(".nl-head"));
  return c.cmView.rootView.view;
};

const ROW_VIEWS = () =>
  [...document.querySelectorAll(".nl-row .cm-content")].map((c) => c.cmView?.rootView?.view).filter(Boolean);

/** A fresh window holding `doc`, with a notes-list box opened beside the body. */
async function openNotes(doc) {
  const app = await openApp({ panes: ONE_SOURCE, engine: true });
  if (app.skip) return { skip: app.skip };
  const { page } = app;
  await page.evaluate(([doc]) => {
    const c = document.querySelector("[data-pane] .pane-host > .cm-editor .cm-content");
    const v = c.cmView.rootView.view;
    v.focus();
    v.dispatch({ changes: { from: 0, to: v.state.doc.length, insert: doc }, selection: { anchor: 0 } });
  }, [doc]);
  const id = await page.evaluate(
    () => document.querySelector("[data-pane] .pane-host > .cm-editor .cm-content").closest("[data-pane]").dataset.pane,
  );
  await page.click(`[data-pane="${id}"] [data-pane-act="open-box"]`);
  await page.click(`[data-open-scope='{"part":"notes"}']`);
  await page.click('[data-open-mode="source"]');
  await page.waitForFunction(() => document.querySelectorAll("[data-pane] .nl-row").length > 0, null, { timeout: 5000 });
  await page.waitForTimeout(500);
  const errors = [];
  page.on("pageerror", (e) => errors.push(String(e.message)));
  return { ...app, errors };
}

const SKIP_RE = /no dist\/|chrom|browser/iu;

export async function run() {
  // 1. A row edit, then another pane edits the same document, then the row is
  //    typed in again. The row's text must never diverge from the primary.
  {
    const app = await openNotes("פתיחה #הערה[אבג] אמצע #הערה[דהו] סוף.");
    if (app.skip) {
      ok("noteslistview-bugs: a built app and a browser are needed", SKIP_RE.test(app.skip), app.skip);
      return;
    }
    const { page, errors, close } = app;
    try {
      await page.evaluate((src) => {
        const v = new Function(`return (${src})()`)()[0];
        v.focus();
        v.dispatch({ selection: { anchor: 1 } });
      }, ROW_VIEWS.toString());
      // Another pane (the body) inserts a letter at the end of the same note.
      await page.evaluate((src) => {
        const v = new Function(`return (${src})()`)();
        const at = v.state.doc.toString().indexOf("אבג") + 3;
        v.dispatch({ changes: { from: at, insert: "W" } });
      }, BODY_VIEW.toString());
      await page.waitForTimeout(350);
      const state1 = await page.evaluate((src) => {
        const v = new Function(`return (${src})()`)();
        const rowEl = document.querySelector(".nl-row .cm-content");
        const rv = rowEl?.cmView?.rootView?.view;
        const m = rv?.state.selection.main;
        return { doc: v.state.doc.toString(), row: rv?.state.doc.toString() ?? null, from: m?.from ?? null, to: m?.to ?? null };
      }, BODY_VIEW.toString());
      check("another pane's edit inside the note reaches the row", state1.doc, "פתיחה #הערה[אבגW] אמצע #הערה[דהו] סוף.");
      check("the live row shows the changed note text", state1.row, "אבגW");
      check("the focused row's caret stays where it was in the note", [state1.from, state1.to], [1, 1]);
      // Type again in the row without moving the caret: the edit must land where
      // the writer was, not at the start of the row.
      await page.keyboard.insertText("Z");
      await page.waitForTimeout(250);
      const state2 = await page.evaluate((src) => {
        const v = new Function(`return (${src})()`)();
        return { doc: v.state.doc.toString() };
      }, BODY_VIEW.toString());
      check("typing in the row after the other pane's edit keeps the caret in the note", state2.doc, "פתיחה #הערה[אZבגW] אמצע #הערה[דהו] סוף.");
      check("editing with another pane on the document: nothing threw", errors, []);
    } finally {
      await within(close(), 5000);
    }
  }

  // 2. Undo and redo after editing in the list.
  {
    const app = await openNotes("פתיחה #הערה[אבג] סוף.");
    if (app.skip) return;
    const { page, errors, close } = app;
    try {
      await page.evaluate((src) => {
        const v = new Function(`return (${src})()`)()[0];
        v.focus();
        v.dispatch({ selection: { anchor: v.state.doc.length } });
      }, ROW_VIEWS.toString());
      await page.keyboard.insertText("XY");
      await page.waitForTimeout(250);
      const typed = await page.evaluate((src) => {
        const v = new Function(`return (${src})()`)();
        return v.state.doc.toString();
      }, BODY_VIEW.toString());
      check("typing in the row appends to its note", typed, "פתיחה #הערה[אבגXY] סוף.");
      await page.keyboard.press("Control+z");
      await page.waitForTimeout(250);
      const undo = await page.evaluate((src) => {
        const v = new Function(`return (${src})()`)();
        return v.state.doc.toString();
      }, BODY_VIEW.toString());
      check("Ctrl+Z in the row undoes the row edit on the shared history", undo, "פתיחה #הערה[אבג] סוף.");
      await page.keyboard.press("Control+y");
      await page.waitForTimeout(250);
      const redo = await page.evaluate((src) => {
        const v = new Function(`return (${src})()`)();
        return v.state.doc.toString();
      }, BODY_VIEW.toString());
      check("Ctrl+Y in the row redoes it", redo, "פתיחה #הערה[אבגXY] סוף.");
      check("undo/redo in the list: nothing threw", errors, []);
    } finally {
      await within(close(), 5000);
    }
  }

  // 3. Deleting a footnote that is open (live) in a row.
  {
    const app = await openNotes("פתיחה #הערה[אבג] אמצע #הערה[דהו] סוף.");
    if (app.skip) return;
    const { page, errors, close } = app;
    try {
      const before = await page.evaluate(() => [...document.querySelectorAll(".nl-row")].map((r) => r.dataset.row));
      ok("two note rows are live before the deletion", before.length >= 2, before);
      // Focus the first row, then delete the whole first footnote in the body.
      await page.evaluate((src) => {
        const v = new Function(`return (${src})()`)()[0];
        v.focus();
        v.dispatch({ selection: { anchor: v.state.doc.length } });
      }, ROW_VIEWS.toString());
      await page.evaluate((src) => {
        const v = new Function(`return (${src})()`)();
        const s = v.state.doc.toString();
        const from = s.indexOf("#הערה[אבג]");
        v.dispatch({ changes: { from, to: from + "#הערה[אבג]".length, insert: "" } });
      }, BODY_VIEW.toString());
      await page.waitForTimeout(700);
      const afterDelete = await page.evaluate(
        ([bodySrc, rowsSrc]) => {
          const v = new Function(`return (${bodySrc})()`)();
          const rows = new Function(`return (${rowsSrc})()`)();
          return { doc: v.state.doc.toString(), rowTexts: rows.map((r) => r.state.doc.toString()) };
        },
        [BODY_VIEW.toString(), ROW_VIEWS.toString()],
      );
      check("deleting a footnote on screen removes it from the document", afterDelete.doc, "פתיחה  אמצע #הערה[דהו] סוף.");
      check("the remaining live row is the second note", afterDelete.rowTexts, ["דהו"]);
      // Typing in the remaining row still works.
      await page.evaluate((src) => {
        const v = new Function(`return (${src})()`)()[0];
        v.focus();
        v.dispatch({ selection: { anchor: v.state.doc.length } });
      }, ROW_VIEWS.toString());
      await page.keyboard.insertText("K");
      await page.waitForTimeout(250);
      const afterType = await page.evaluate((src) => {
        const v = new Function(`return (${src})()`)();
        return v.state.doc.toString();
      }, BODY_VIEW.toString());
      check("typing in the remaining row after a note was deleted still lands", afterType, "פתיחה  אמצע #הערה[דהוK] סוף.");
      check("deleting a row's footnote: nothing threw", errors, []);
    } finally {
      await within(close(), 5000);
    }
  }

  // 4. Nested footnotes: one outer row, shown whole, typing in it stays inside.
  {
    const app = await openNotes("פתיחה #הערה[חיצונה #הערה_ב[פנימית] סוף] סוף.");
    if (app.skip) return;
    const { page, errors, close } = app;
    try {
      const rows = await page.evaluate(() =>
        [...document.querySelectorAll(".nl-row")].map(
          (r) => r.querySelector(".cm-content")?.cmView?.rootView?.view?.state.doc.toString() ?? null,
        ),
      );
      check("a nested footnote is one row, shown whole", rows, ["חיצונה #הערה_ב[פנימית] סוף"]);
      await page.evaluate((src) => {
        const v = new Function(`return (${src})()`)()[0];
        v.focus();
        v.dispatch({ selection: { anchor: v.state.doc.length } });
      }, ROW_VIEWS.toString());
      await page.keyboard.insertText("Q");
      await page.waitForTimeout(250);
      const nestedDoc = await page.evaluate((src) => {
        const v = new Function(`return (${src})()`)();
        return v.state.doc.toString();
      }, BODY_VIEW.toString());
      check("typing at the end of a nested outer note keeps the nested note intact", nestedDoc, "פתיחה #הערה[חיצונה #הערה_ב[פנימית] סוףQ] סוף.");
      check("nested footnotes: nothing threw", errors, []);
    } finally {
      await within(close(), 5000);
    }
  }

  // 5. Very fast typing in a row.
  {
    const app = await openNotes("פתיחה #הערה[אבג] סוף.");
    if (app.skip) return;
    const { page, errors, close } = app;
    try {
      await page.evaluate((src) => {
        const v = new Function(`return (${src})()`)()[0];
        v.focus();
        v.dispatch({ selection: { anchor: v.state.doc.length } });
      }, ROW_VIEWS.toString());
      await page.keyboard.type("מאדמהר123");
      await page.waitForTimeout(800);
      const fast = await page.evaluate((src) => {
        const v = new Function(`return (${src})()`)();
        return v.state.doc.toString();
      }, BODY_VIEW.toString());
      check("very fast typing in a row keeps every character in order", fast, "פתיחה #הערה[אבגמאדמהר123] סוף.");
      check("very fast typing: nothing threw", errors, []);
    } finally {
      await within(close(), 5000);
    }
  }

  // 6. Switching layouts while a row has focus: close the body pane under it.
  {
    const app = await openNotes("פתיחה #הערה[אבג] סוף.");
    if (app.skip) return;
    const { page, errors, close } = app;
    try {
      await page.evaluate((src) => {
        const v = new Function(`return (${src})()`)()[0];
        v.focus();
        v.dispatch({ selection: { anchor: v.state.doc.length } });
      }, ROW_VIEWS.toString());
      const bid = await page.evaluate(
        () => [...document.querySelectorAll("[data-pane]")].find((p) => !p.querySelector(".cm-notes-list"))?.dataset.pane,
      );
      await page.click(`[data-pane="${bid}"] [data-pane-act="close"]`);
      await page.waitForTimeout(700);
      const after = await page.evaluate(() => ({
        panes: document.querySelectorAll("[data-pane]").length,
        rows: [...document.querySelectorAll(".nl-row .cm-content")].map(
          (c) => c.cmView?.rootView?.view?.state.doc.toString() ?? null,
        ),
      }));
      check("closing the body pane leaves the notes list with its row", after, { panes: 1, rows: ["אבג"] });
      await page.evaluate((src) => {
        const v = new Function(`return (${src})()`)()[0];
        v.focus();
        v.dispatch({ selection: { anchor: v.state.doc.length } });
      }, ROW_VIEWS.toString());
      await page.keyboard.insertText("Z");
      await page.waitForTimeout(250);
      const rowText = await page.evaluate((src) => new Function(`return (${src})()`)()[0]?.state?.doc?.toString?.(), ROW_VIEWS.toString());
      check("the row still takes typing after the layout changed", rowText, "אבגZ");
      check("switching layouts: nothing threw", errors, []);
    } finally {
      await within(close(), 5000);
    }
  }

  // 7. A wholesale replacement of the document whose notes land at the same
  //    offsets and labels (another pane replacing the whole text, or a switch
  //    putting same-shaped text in place): the notes rows must survive.
  {
    const app = await openNotes("פתיחה #הערה[ראשונה] סוף.");
    if (app.skip) return;
    const { page, errors, close } = app;
    try {
      await page.evaluate((src) => {
        const v = new Function(`return (${src})()`)();
        const doc = "פתיחה #הערה[אבגדהו] סוף.";
        v.dispatch({ changes: { from: 0, to: v.state.doc.length, insert: doc } });
      }, BODY_VIEW.toString());
      await page.waitForTimeout(1200);
      const after = await page.evaluate((src) => new Function(`return (${src})()`)()?.map((r) => r.state.doc.toString()), ROW_VIEWS.toString());
      check("a wholesale same-shaped replacement keeps the notes row", after, ["אבגדהו"]);
      await page.evaluate((src) => {
        const v = new Function(`return (${src})()`)()[0];
        v.focus();
        v.dispatch({ selection: { anchor: v.state.doc.length } });
      }, ROW_VIEWS.toString());
      await page.keyboard.insertText("Z");
      await page.waitForTimeout(250);
      const doc = await page.evaluate((src) => new Function(`return (${src})()`)()?.state?.doc?.toString?.(), BODY_VIEW.toString());
      check("typing in the row after the replacement lands in the new note", doc, "פתיחה #הערה[אבגדהוZ] סוף.");
      check("wholesale replacement: nothing threw", errors, []);
    } finally {
      await within(close(), 5000);
    }
  }

  // #152: Ctrl+A twice selects every note; they copy together, and deleting
  // them all is one undo step.
  {
    const start = "פתיחה #הערה[ראשונה] אמצע #הערה[שנייה] סוף.";
    const app = await openNotes(start);
    if (app.skip) return;
    const { page, errors, close } = app;
    const bodyDoc = () => page.evaluate((src) => new Function(`return (${src})()`)().state.doc.toString(), BODY_VIEW.toString());
    const allOn = () => page.evaluate(() => !!document.querySelector(".nl-rows.nl-all"));
    try {
      await page.evaluate((src) => {
        const v = new Function(`return (${src})()`)()[0];
        v.focus();
        v.dispatch({ selection: { anchor: 1 } });
      }, ROW_VIEWS.toString());
      await page.keyboard.press("Control+a");
      check("the first Ctrl+A keeps to its note", await allOn(), false);
      await page.keyboard.press("Control+a");
      check("the second Ctrl+A selects all the notes", await allOn(), true);
      const copied = await page.evaluate(() => {
        const data = new DataTransfer();
        document.activeElement.dispatchEvent(
          new ClipboardEvent("copy", { clipboardData: data, bubbles: true, cancelable: true }),
        );
        return data.getData("text/plain");
      });
      check("copying takes every note's text", copied, "ראשונה\nשנייה");
      await page.keyboard.press("Delete");
      await page.waitForTimeout(500);
      check("Delete removes every note, markers and all", await bodyDoc(), "פתיחה  אמצע  סוף.");
      await page.keyboard.press("Control+z");
      await page.waitForTimeout(800);
      check("one undo brings all of them back", await bodyDoc(), start);
      check("select-all of notes: nothing threw", errors, []);
    } finally {
      await within(close(), 5000);
    }
  }

  // …and a formatting key goes round every note, once, and off again.
  {
    const app = await openNotes("פתיחה #הערה[ראשונה] אמצע #הערה[שנייה] סוף.");
    if (app.skip) return;
    const { page, errors, close } = app;
    const bodyDoc = () => page.evaluate((src) => new Function(`return (${src})()`)().state.doc.toString(), BODY_VIEW.toString());
    try {
      await page.evaluate((src) => {
        const v = new Function(`return (${src})()`)()[0];
        v.focus();
        v.dispatch({ selection: { anchor: 0, head: v.state.doc.length } });
      }, ROW_VIEWS.toString());
      await page.keyboard.press("Control+a");
      await page.keyboard.press("Control+b");
      await page.waitForTimeout(800);
      check(
        "bold wraps every note",
        await bodyDoc(),
        "פתיחה #הערה[#הדגשה[ראשונה]] אמצע #הערה[#הדגשה[שנייה]] סוף.",
      );
      await page.keyboard.press("Control+b");
      await page.waitForTimeout(800);
      check("…and a second press takes it off", await bodyDoc(), "פתיחה #הערה[ראשונה] אמצע #הערה[שנייה] סוף.");
      check("formatting all notes: nothing threw", errors, []);
    } finally {
      await within(close(), 5000);
    }
  }

  // Undo in a row puts the row's caret where the undone edit was.
  {
    const app = await openNotes("פתיחה #הערה[אבג] אמצע #הערה[דהו] סוף.");
    if (app.skip) return;
    const { page, errors, close } = app;
    try {
      await page.evaluate((src) => {
        const v = new Function(`return (${src})()`)()[0];
        v.focus();
        v.dispatch({ selection: { anchor: v.state.doc.length } });
      }, ROW_VIEWS.toString());
      await page.keyboard.press("Backspace");
      await page.waitForTimeout(700);
      await page.keyboard.press("Control+z");
      await page.waitForTimeout(700);
      await page.keyboard.insertText("X");
      await page.waitForTimeout(300);
      const doc = await page.evaluate((src) => new Function(`return (${src})()`)().state.doc.toString(), BODY_VIEW.toString());
      check("typing after an undo in a row lands after the restored text", doc, "פתיחה #הערה[אבגX] אמצע #הערה[דהו] סוף.");
      check("typing after an undo in a row: nothing threw", errors, []);
    } finally {
      await within(close(), 5000);
    }
  }
}
