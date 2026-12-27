// A box that shows a list of notes, driven in the real window.
//
// `narrowing.test.mjs` proves the pieces and `notelist.test.mjs` the virtual
// window; this file proves what a writer sees: "the notes" opens from the ⊞
// menu as the bodies under their headers and nothing else, typing in one lands
// in the document, the caret moving in the leader lights the note it is in, and
// linked `aligned` each note stands level with its marker.
//
// The box draws its notes as a virtualized list of single-range editors
// (noteslistview.ts): each row is its own `EditorView` holding just that note's
// body, under the note number as a row header. The pane's own view is the box's
// state, hidden behind the list — `VIEWS` below is that view, found the same way
// for every source pane.
//
// The engine is not needed — the box is the editor's own work — so this runs
// on either bundle.

import { check, ok, notOk } from "./harness.mjs";
import { ONE_SOURCE, openApp } from "./pageserve.mjs";

const DOC = "פתיחה #הערה[ראשונה] אמצע.\nשורה בלי הערות.\nועוד #הערה[שנייה] סוף.";

// The pane's own editor: the direct child editor of the pane host. A notes-list
// box's rows are nested inside `.nl-scroller` and are not this.
const VIEWS = () =>
  [...document.querySelectorAll("[data-pane] .pane-host > .cm-editor .cm-content")]
    .map((c) => c.cmView?.rootView?.view)
    .filter(Boolean);

const READ = (VIEWS_SRC) => {
  const views = new Function(`return (${VIEWS_SRC})()`)();
  return {
    docs: views.map((v) => v.state.doc.toString()),
    // What is drawn: the visible editors of each pane (a list's rows, or the
    // one source editor).
    shown: [...document.querySelectorAll("[data-pane]")].map((p) =>
      [...p.querySelectorAll(".cm-content")]
        .filter((c) => !c.closest(".nl-head"))
        .map((c) => c.textContent)
        .join("\n"),
    ),
    heads: [...document.querySelectorAll("[data-pane] .notes-box-head")].map((h) => h.textContent),
    lit: [...document.querySelectorAll("[data-pane] .notes-box-caret")].map((h) => h.textContent),
    crash: !!document.getElementById("crash-panel"),
    status: document.getElementById("status")?.textContent ?? "",
  };
};

/** The visible list of the notes box: its row editors' views. */
const ROWS = () =>
  [...document.querySelectorAll(".nl-row .cm-content")].map((c) => c.cmView?.rootView?.view).filter(Boolean);

export async function run() {
  const app = await openApp({ panes: ONE_SOURCE, engine: true });
  if (app.skip) {
    console.log(`SKIPPED notesbox: ${app.skip}`);
    // A skip is not a pass: say what was absent, and check that is what it is.
    ok("notesbox: the window this file drives needs a built application and a browser — the skip names what was absent", /no dist\/|chrom|browser/iu.test(app.skip), app.skip);
    return;
  }
  const { page, close } = app;
  const errors = [];
  page.on("pageerror", (e) => errors.push(String(e.message)));
  const read = () => page.evaluate(READ, VIEWS.toString());
  const inView = (i, fn, arg) =>
    page.evaluate(
      ([src, i, fnSrc, arg]) => new Function("v", "arg", `return (${fnSrc})(v, arg)`)(new Function(`return (${src})()`)()[i], arg),
      [VIEWS.toString(), i, fn.toString(), arg],
    );
  try {
    await inView(0, (v, doc) => {
      v.focus();
      v.dispatch({ changes: { from: 0, to: v.state.doc.length, insert: doc }, selection: { anchor: 0 } });
    }, DOC);

    const id = await page.evaluate(
      () => document.querySelector("[data-pane] .pane-host > .cm-editor .cm-content").closest("[data-pane]").dataset.pane,
    );
    await page.click(`[data-pane="${id}"] [data-pane-act="open-box"]`);
    await page.click(`[data-open-scope='{"part":"notes"}']`);
    await page.click('[data-open-mode="source"]');
    await page.waitForFunction(() => document.querySelectorAll("[data-pane] .nl-row").length === 2, null, { timeout: 5000 });
    const opened = await read();
    check("both panes hold the same document", opened.docs[1], opened.docs[0]);
    check("the box has a header per note", opened.heads.length, 2);
    ok("the box shows both bodies", opened.shown[1].includes("ראשונה") && opened.shown[1].includes("שנייה"), opened.shown[1]);
    notOk("…and none of the text between them", /פתיחה|אמצע|שורה בלי|סוף/.test(opened.shown[1]), opened.shown[1]);
    check("the box has one live row editor per note", await page.evaluate((rowsSrc) => new Function(`return (${rowsSrc})()`)().length, ROWS.toString()), 2);

    // The row editors are single-range: each holds one note's body and nothing
    // else. An edit that reaches between two notes cannot be expressed in one
    // row, which is the guarantee the old hidden-range box kept by refusing.
    const rowDocs = await page.evaluate((rowsSrc) => new Function(`return (${rowsSrc})()`)().map((v) => v.state.doc.toString()), ROWS.toString());
    check("a row editor holds only its own note", rowDocs, ["ראשונה", "שנייה"]);

    // Typed in the second note, read in the primary.
    await page.evaluate((rowsSrc) => {
      const rows = new Function(`return (${rowsSrc})()`)();
      const v = rows[rows.length - 1];
      v.focus();
      v.dispatch({ selection: { anchor: 2 } });
    }, ROWS.toString());
    await page.keyboard.insertText("חדש");
    const typed = await read();
    ok("what is typed in the list lands inside that note", typed.docs[0].includes("#הערה[שנחדשייה]"), typed.docs[0]);

    // The leader's caret, in the first note: the list lights it.
    await inView(0, (v) => {
      v.focus();
      v.dispatch({ selection: { anchor: v.state.doc.toString().indexOf("ראשונה") + 1 } });
    });
    await page.waitForFunction(() => document.querySelectorAll("[data-pane] .notes-box-caret").length > 0, null, { timeout: 3000 }).catch(() => {});
    const lit = await read();
    check("the leader's caret lights its note in the list", lit.lit.join(""), "ראשונה");

    // Aligned: each note stands level with its marker, and the two scroll as
    // one page. Far apart, so the second header needs a pad to get there.
    const FAR = "פתיחה #הערה[ראשונה] אמצע.\n" + "שורה.\n".repeat(40) + "ועוד #הערה[שנייה] סוף.\n" + "שורה.\n".repeat(40);
    await inView(0, (v, doc) => v.dispatch({ changes: { from: 0, to: v.state.doc.length, insert: doc } }), FAR);
    const box = await page.evaluate(() => [...document.querySelectorAll("[data-pane]")].filter((p) => p.querySelector(".nl-scroller"))[0].dataset.pane);
    await page.click(`[data-pane="${box}"] [data-ml="link"]`);
    await page.click('[data-ml-link^="aligned:"]:not([disabled])');
    await page.waitForFunction(() => [...document.querySelectorAll(".notes-box-head")].some((h) => parseFloat(h.style.paddingTop) > 0), null, { timeout: 3000 }).catch(() => {});
    const level = await page.evaluate((far) => {
      const lead = document.querySelectorAll("[data-pane] .pane-host > .cm-editor .cm-content")[0].cmView.rootView.view;
      const scroller = document.querySelector(".nl-scroller");
      const heads = [...document.querySelectorAll(".notes-box-head")];
      // The list's content coordinates: its scroller's top, unrolled.
      const origin = scroller.getBoundingClientRect().top - scroller.scrollTop;
      const head = heads[1];
      return {
        head: head ? head.getBoundingClientRect().top - origin + parseFloat(head.style.paddingTop || "0") : null,
        marker: lead.lineBlockAt(far.indexOf("#הערה[ש")).top,
      };
    }, FAR);
    ok("aligned, the second note stands level with its marker", level.head !== null && Math.abs(level.head - level.marker) <= 8, level);
    await inView(0, (v) => { v.scrollDOM.scrollTop = 200; });
    await page.waitForFunction(() => {
      const lead = document.querySelectorAll("[data-pane] .pane-host > .cm-editor .cm-content")[0].cmView.rootView.view;
      const list = document.querySelector(".nl-scroller");
      return list && Math.abs(list.scrollTop - lead.scrollDOM.scrollTop) <= 1;
    }, null, { timeout: 3000 }).catch(() => {});
    const tops = await page.evaluate(() => {
      const lead = document.querySelectorAll("[data-pane] .pane-host > .cm-editor .cm-content")[0].cmView.rootView.view;
      return [lead.scrollDOM.scrollTop, document.querySelector(".nl-scroller").scrollTop];
    });
    ok("…and the two scroll pixel for pixel", tops[0] > 0 && Math.abs(tops[1] - tops[0]) <= 1, tops);

    notOk("nothing crashed", lit.crash);
    check("no page errors on the way", errors, []);
  } finally {
    await close();
  }
}
