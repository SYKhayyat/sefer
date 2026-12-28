// A compile error inside a footnote body, in a notes-list pane.
//
// The notes-list pane draws its notes as a virtualized list of row editors
// (`noteslistview.ts`); the pane's own editor is a 1px hidden head that holds
// the box's state. A diagnostic names a line in the hidden head's document, so
// the test here is whether the writer sees the mark where the text is drawn
// (the row), and whether the problems region's go button puts them in the row
// holding the mistake.

import { check, ok } from "./harness.mjs";
import { ONE_SOURCE, openApp } from "./pageserve.mjs";

/** The document: one good note and one with a command that does not exist. */
const BODY = "פתיחה\n#הערה[הערה תקינה]\nהמשך\n";
const BAD_BODY = "#הערה[שורה ראשונה\nסוף #הדגשא שגוי]\n";

export async function run() {
  const app = await openApp({ panes: ONE_SOURCE, engine: true });
  if (app.skip) {
    console.log(`SKIPPED noteslistdiag: ${app.skip}`);
    ok("noteslistdiag: needs a built application and a browser", /no dist\/|chrom|browser/iu.test(app.skip), app.skip);
    return;
  }
  const { page, close } = app;
  const errors = [];
  page.on("pageerror", (e) => errors.push(String(e.message)));
  try {
    const doc = BODY + BAD_BODY;
    await page.evaluate(
      ([text]) => {
        const c = document.querySelector("[data-pane] .pane-host > .cm-editor .cm-content");
        const v = c.cmView.rootView.view;
        v.focus();
        v.dispatch({ changes: { from: 0, to: v.state.doc.length, insert: text }, selection: { anchor: 0 } });
      },
      [doc],
    );
    const id = await page.evaluate(
      () => document.querySelector("[data-pane] .pane-host > .cm-editor .cm-content").closest("[data-pane]").dataset.pane,
    );
    await page.click(`[data-pane="${id}"] [data-pane-act="open-box"]`);
    await page.click('[data-open-scope=\'{"part":"notes"}\']');
    await page.click('[data-open-mode="source"]');
    await page.waitForFunction(() => document.querySelectorAll("[data-pane] .nl-row").length > 0, null, { timeout: 5000 });

    // Wait for the engine's compile to answer with an error row.
    const row = page.locator("#diagnostics .problem[data-severity=error]", { hasText: "הדגשא" }).first();
    const got = await row.waitFor({ state: "attached", timeout: 30000 }).then(() => true, () => false);
    ok("the compile error inside the footnote body reaches the problems region", got);
    if (got) {
      // Is the mistake marked where it is drawn? Look at the row editor that
      // holds the offending text.
      const marked = await page.evaluate(() => {
        const out = [];
        for (const el of document.querySelectorAll(".nl-row")) {
          const text = el.querySelector(".cm-content")?.textContent ?? "";
          const marks = [...el.querySelectorAll(".cm-line.cm-error-line")].map((l) => l.textContent);
          out.push({ text, marks });
        }
        return out;
      });
      const badRow = marked.find((r) => r.text.includes("הדגשא"));
      ok("the offending note has a row in the list", !!badRow, JSON.stringify(marked));
      ok("the mistake is marked in its row editor", !!badRow && badRow.marks.some((m) => m.includes("הדגשא")), JSON.stringify(badRow));

      // The writer is in the notes list: put the keyboard in the bad row, as
      // a writer editing that note would have it.
      await page.evaluate(() => {
        for (const el of document.querySelectorAll(".nl-row")) {
          if ((el.querySelector(".cm-content")?.textContent ?? "").includes("הדגשא")) {
            const v = el.querySelector(".cm-content").cmView.rootView.view;
            v.focus();
            v.dispatch({ selection: { anchor: v.state.doc.length } });
            return true;
          }
        }
        return false;
      });
      // Click the go button and see where the caret lands.
      await row.locator(".diag-go").first().click({ timeout: 10000 });
      await page.waitForTimeout(400);
      const where = await page.evaluate(() => {
        const active = document.activeElement;
        const view = active?.cmView?.rootView?.view ?? null;
        return {
          row: active?.closest(".nl-row")?.dataset.row ?? null,
          inRowEditor: !!active?.closest(".nl-row"),
          inHead: !!active?.closest(".nl-head"),
          selection: view ? view.state.selection.main.head : null,
          text: view ? view.state.doc.lineAt(view.state.selection.main.head).text : null,
          activeTag: active?.tagName ?? null,
          activeClass: active?.className ?? null,
        };
      });
      ok("the go button puts the keyboard in a visible row", where.inRowEditor, JSON.stringify(where));
      ok("…with the caret on the mistake", where.text?.includes("הדגשא") ?? false, JSON.stringify(where));
    }
    check("no page errors", errors, []);
  } finally {
    await close();
  }
}
