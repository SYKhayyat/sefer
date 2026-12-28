// Probe: switching documents in a window whose boxes keep the same shape while
// a notes-list row has focus.

import { check, ok } from "./harness.mjs";
import { openApp } from "./pageserve.mjs";
import { fileMenu } from "./rules/window.mjs";

const PICK_FILE = () => {
  window.showOpenFilePicker = async () => [
    {
      kind: "file",
      get name() {
        return window.__pick.name;
      },
      getFile: async () => new File([new Uint8Array(window.__pick.bytes)], window.__pick.name),
      queryPermission: async () => "granted",
      requestPermission: async () => "granted",
      isSameEntry: async (o) => o?.name === window.__pick.name,
    },
  ];
};

const within = (p, ms = 5000) =>
  Promise.race([p.then(() => true, () => false), new Promise((r) => setTimeout(() => r(false), ms))]);

async function openDerived(page, name, text, sentinel) {
  await page.evaluate(
    ([name, text]) => {
      window.__pick = { name, bytes: [...new TextEncoder().encode(text)] };
    },
    [name, text],
  );
  await fileMenu(page, "open");
  await page.waitForFunction(
    (needle) => {
      const views = [...document.querySelectorAll("[data-pane] .cm-content")]
        .map((c) => c.cmView?.rootView?.view)
        .filter(Boolean);
      return views.some((v) => v.state.doc.toString().includes(needle));
    },
    sentinel,
    { timeout: 20000 },
  );
  await page.evaluate(() => {
    const s = JSON.parse(localStorage.getItem("ksav.settings") || "{}");
    delete s.tabs;
    delete s.panes;
    localStorage.setItem("ksav.settings", JSON.stringify(s));
  });
  await page.reload({ waitUntil: "load" });
  await page.locator(".cm-content").first().waitFor();
  await page.waitForFunction(() => document.querySelector("[data-pane] .cm-content")?.cmView, null, { timeout: 30000 });
  await page.waitForFunction(() => document.querySelectorAll("[data-pane] .notes-box-head").length > 0, null, { timeout: 15000 }).catch(() => {});
  await page.waitForTimeout(900);
}

const NOTES_STATE = () => {
  const pane = [...document.querySelectorAll("[data-pane]")].find((p) => p.querySelector(".cm-notes-list"));
  const rows = [...(pane?.querySelectorAll(".nl-row .cm-content") ?? [])].map(
    (c) => c.cmView?.rootView?.view?.state.doc.toString() ?? null,
  );
  return {
    hasList: !!pane,
    rows,
    rowsHtml: [...(pane?.querySelectorAll(".nl-row") ?? [])].map((r) => r.textContent),
  };
};

export async function run() {
  const app = await openApp({ wait: 1500, engine: true, init: [PICK_FILE] });
  if (app.skip) {
    ok("docswitch: a built app and browser are needed", /no dist|chrom|browser/iu.test(app.skip), app.skip);
    return;
  }
  const { page, close } = app;
  const errors = [];
  page.on("pageerror", (e) => errors.push(String(e.message)));
  try {
    await openDerived(page, "a.ksav", "פתיחה #הערה[ראשונה] סוף.", "ראשונה");
    // Put the keyboard in a live row before switching documents.
    await page.evaluate(() => {
      const c = document.querySelector(".nl-row .cm-content");
      const v = c?.cmView?.rootView?.view;
      v?.focus();
      v?.dispatch({ selection: { anchor: v.state.doc.length } });
    });
    // Open a second document in the same window.
    await page.evaluate(() => {
      window.__pick = { name: "b.ksav", bytes: [...new TextEncoder().encode("פתיחה #הערה[אבגדהו] סוף.")] };
    });
    await fileMenu(page, "open");
    await page.waitForFunction(
      () => {
        const views = [...document.querySelectorAll("[data-pane] .cm-content")]
          .map((c) => c.cmView?.rootView?.view)
          .filter(Boolean);
        return views.some((v) => v.state.doc.toString().includes("אבגדהו"));
      },
      null,
      { timeout: 20000 },
    );
    await page.waitForTimeout(1500);
    const st = await page.evaluate(NOTES_STATE);
    check("after switching to a second document the notes list shows its note", st.rows, ["אבגדהו"]);
    // Type in the live row after the switch.
    await page.evaluate(() => {
      const c = document.querySelector(".nl-row .cm-content");
      const v = c?.cmView?.rootView?.view;
      v?.focus();
      v?.dispatch({ selection: { anchor: v.state.doc.length } });
    });
    await page.keyboard.insertText("Z");
    await page.waitForTimeout(300);
    const body = await page.evaluate(() => {
      const pane = [...document.querySelectorAll("[data-pane]")].find((p) => !p.querySelector(".cm-notes-list"));
      return pane?.querySelector(".cm-content")?.cmView?.rootView?.view?.state.doc.toString() ?? null;
    });
    check("typing in the row after switching documents lands in the new document's note", body, "פתיחה #הערה[אבגדהוZ] סוף.");
    check("no errors", errors, []);
  } finally {
    await within(close());
  }
}
