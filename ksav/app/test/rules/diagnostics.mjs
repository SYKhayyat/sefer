// 2 E, the writer can see what went wrong: each error shows, and shows where.
//
// For every corpus document, imported through File ▸ Import from Org, one
// mistake is put in at a known line: a command that does not exist, written at
// the start of a paragraph (a seeded pick, so a red names the same line every
// run). Twice per document, once in Hebrew letters and once in Latin ones. After
// the compile:
//
//   - a row in the problems region (`#diagnostics`) names the mistake, and it
//     is on screen and not covered;
//   - the row says the line the mistake is on;
//   - that line, and no line the document did not already have marked, carries
//     the error mark (`cm-error-line`);
//   - clicking the row puts the caret on that line.
//
// Expected reds are in `expected.mjs` under `diagnostics`, by document.
//
// # mutants: `diagnostics-line-off-by-one`

import { judge } from "./expected.mjs";
import { corpus } from "./corpus.mjs";
import { openApp } from "../pageserve.mjs";
import { openWindow, importFile } from "./window.mjs";

const FILTER = process.argv[2];
const DOCS = corpus().filter((d) => !FILTER || d.name.includes(FILTER));

/** The mistakes: a command name one letter off a real one, and a Latin one. */
const MISTAKES = [
  { script: "Hebrew", name: "הדגשא" },
  { script: "Latin", name: "boldface" },
];

const results = [];
const record = (id, ok, detail) => {
  results.push({ id: `diagnostics · ${id}`, ok: !!ok, detail });
  console.log(`  ${ok ? "✓" : "✗"} diagnostics · ${id}${ok || !detail ? "" : `  — ${detail}`}`);
};

/** Say what this run is about to do, so a hang names the document and the step. */
const about = (doc, step) => console.log(`  … diagnostics · ${doc} · ${step}`);

/** A small stable hash, so the line picked for a document is the same each run. */
const seed = (s) => [...s].reduce((h, c) => (h * 31 + c.codePointAt(0)) >>> 0, 7);

/**
 * Lines a paragraph starts on: a letter first, a blank line before. A command
 * written there is in markup, not inside code or a raw block. A document with
 * none gets one paragraph added at its end. Run in the page.
 */
const STARTS = () => {
  const v = document.querySelector("[data-pane] .cm-content")?.cmView?.rootView?.view;
  if (!v) return null;
  const out = [];
  for (let n = 2; n <= v.state.doc.lines; n++) {
    if (/^\p{L}/u.test(v.state.doc.line(n).text) && v.state.doc.line(n - 1).text.trim() === "") out.push(n);
  }
  if (out.length) return out;
  // A document of tables or lists only: a paragraph of its own at the end.
  v.dispatch({ changes: { from: v.state.doc.length, insert: "\n\nסוף.\n" } });
  return [v.state.doc.lines - 1];
};

/** Put `text` at the start of line `n` (or take it away again). Run in the page. */
const WRITE = ([n, text, away]) => {
  const v = document.querySelector("[data-pane] .cm-content")?.cmView?.rootView?.view;
  const from = v.state.doc.line(n).from;
  v.dispatch(away ? { changes: { from, to: from + text.length } } : { changes: { from, insert: text } });
};

// Where a row's text sits in the document. The same note can be quoted twice, so
// of all the places holding that text, the one nearest the position in the row's
// id (`note:<marker>:<from>`) is the row's own.
const ROW_START = `window.rowStart = (text, row, id) => {
  const want = Number(id.split(":").pop());
  let best = -1;
  for (let at = text.indexOf(row); at >= 0; at = text.indexOf(row, at + 1)) {
    if (best < 0 || Math.abs(at - want) < Math.abs(best - want)) best = at;
  }
  return best;
};`;

/**
 * The error rows, and the lines carrying the error mark. A mark is read off
 * the editor's DOM after scrolling each line in, so a line counts only if the
 * writer could see it marked. Run in the page.
 */
const SEEN = async (lines) => {
  // Rows of a notes list number their own lines; they are searched apart, below.
  const views = [...document.querySelectorAll("[data-pane] .cm-content")].filter((el) => !el.closest(".nl-row")).map((el) => el.cmView?.rootView?.view).filter(Boolean);
  const rows = [...document.querySelectorAll("#diagnostics .problem[data-severity=error]")].map((row) => {
    const r = row.getBoundingClientRect();
    const hit = document.elementFromPoint(r.left + Math.min(r.width / 2, 40), r.top + r.height / 2);
    const onScreen = r.width > 0 && r.height > 0 && r.top >= 0 && r.bottom <= innerHeight && r.left >= 0 && r.right <= innerWidth;
    return { text: row.textContent ?? "", onScreen, covered: !!hit && !row.contains(hit) };
  });
  const marked = [];
  for (const n of lines) {
    // The note may be shown in the notes box pane while the leader pane folds
    // its lines away, so a line counts as marked if a pane that actually draws
    // it carries the mark (#464).
    //
    // Looked at again for a few seconds: on a loaded machine two frames are not
    // always enough for a long document to be drawn where it was scrolled to.
    look: for (let tries = 0; tries < 30; tries++) {
      for (const v of views) {
        if (n < 1 || n > v.state.doc.lines) continue;
        v.dispatch({ effects: EditorViewScroll(v, n) });
        await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
        const dom = v.domAtPos(v.state.doc.line(n).from).node;
        const el = dom.nodeType === 1 ? dom : dom.parentElement;
        const lineEl = el?.closest(".cm-line");
        if (lineEl && v.state.doc.lineAt(v.posAtDOM(lineEl)).number === n && lineEl.classList.contains("cm-error-line")) {
          marked.push(n);
          break look;
        }
      }
      if (await inNotesRows(n)) {
        marked.push(n);
        break;
      }
      await new Promise((r) => setTimeout(r, 100));
    }
  }
  return { rows, marked };
  // Is line `n` of the document marked in a notes list? The list builds only the
  // rows in sight, so it is scrolled through and put back.
  async function inNotesRows(n) {
    for (const pane of document.querySelectorAll("[data-pane]")) {
      const list = pane.querySelector(".nl-scroller");
      const head = pane.querySelector(".nl-head .cm-content")?.cmView?.rootView?.view;
      if (!list || !head) continue;
      const doc = head.state.doc;
      const text = doc.toString();
      const before = list.scrollTop;
      let found = false;
      for (let top = 0; !found; top += list.clientHeight * 0.8) {
        list.scrollTop = top;
        await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
        for (const el of list.querySelectorAll(".nl-row .cm-content")) {
          const v = el.cmView?.rootView?.view;
          const at = v ? window.rowStart(text, v.state.doc.toString(), el.closest(".nl-row").dataset.row) : -1;
          if (at < 0) continue;
          for (const line of v.contentDOM.querySelectorAll(".cm-line.cm-error-line")) found ||= doc.lineAt(at + v.posAtDOM(line)).number === n;
        }
        if (top >= list.scrollHeight - list.clientHeight) break;
      }
      list.scrollTop = before;
      if (found) return true;
    }
    return false;
  }
  function EditorViewScroll(view, line) {
    return view.constructor.scrollIntoView(view.state.doc.line(line).from, { y: "center" });
  }
};

/** Every line the editor marks now, by walking the document a screen at a time. Run in the page. */
const ALL_MARKED = async () => {
  const viewOf = (el) => el.cmView?.rootView?.view;
  const frame = () => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
  const marked = new Set();
  // Scroll `scroller` from top to bottom, reading at each stop, and put it back.
  const sweep = async (scroller, read) => {
    const before = scroller.scrollTop;
    for (let top = 0; ; top += scroller.clientHeight * 0.8) {
      scroller.scrollTop = top;
      await frame();
      read();
      if (top >= scroller.scrollHeight - scroller.clientHeight) break;
    }
    scroller.scrollTop = before;
  };
  for (const pane of document.querySelectorAll("[data-pane]")) {
    for (const el of pane.querySelectorAll(".cm-content")) {
      const v = viewOf(el);
      // Rows of a notes list are read below. A view the writer cannot see has no
      // marks: the notes pane keeps its own editor under the list, 1px tall, and
      // stepping through it by its height took hours (#115).
      if (!v || el.closest(".nl-row") || v.scrollDOM.clientHeight < v.defaultLineHeight) continue;
      await sweep(v.scrollDOM, () => {
        for (const line of v.contentDOM.querySelectorAll(".cm-line.cm-error-line")) marked.add(v.state.doc.lineAt(v.posAtDOM(line)).number);
      });
    }
    const list = pane.querySelector(".nl-scroller");
    const headEl = pane.querySelector(".nl-head .cm-content");
    if (!list || !headEl) continue;
    // Each row is an editor of one note, numbering its lines from 1, so a mark is
    // carried back to the document's line. The list only builds the rows in
    // sight, so it is swept too.
    const doc = viewOf(headEl).state.doc;
    const text = doc.toString();
    await sweep(list, () => {
      for (const el of list.querySelectorAll(".nl-row .cm-content")) {
        const v = viewOf(el);
        const at = v ? window.rowStart(text, v.state.doc.toString(), el.closest(".nl-row").dataset.row) : -1;
        if (at < 0) continue;
        for (const line of v.contentDOM.querySelectorAll(".cm-line.cm-error-line")) marked.add(doc.lineAt(at + v.posAtDOM(line)).number);
      }
    });
  }
  return [...marked].sort((a, b) => a - b);
};

/** The line the caret is on. Run in the page. */
const CARET_LINE = () => {
  const v = document.querySelector("[data-pane] .cm-content")?.cmView?.rootView?.view;
  return v.state.doc.lineAt(v.state.selection.main.head).number;
};

/**
 * Wait for an error row that names `name`, or the limit.  A corpus sefer can
 * take a while to compile in the browser engine, and the limit is a wait, not
 * a performance claim.
 */
const ROW_LIMIT = 300_000;
async function rowFor(page, name, limit = ROW_LIMIT) {
  const row = page.locator("#diagnostics .problem[data-severity=error]", { hasText: name }).first();
  return row.waitFor({ state: "attached", timeout: limit }).then(() => row, () => null);
}

about("app", "opening");
const app = await openApp({ wait: 1500 });
if (app.skip) {
  console.log(`✗ diagnostics: no app to open: ${app.skip}`);
  process.exit(1);
}

try {
  for (const doc of DOCS) {
    const N = doc.name;
    about(N, "opening a window");
    const { page, close } = await openWindow(app);
    try {
      about(N, "importing the document");
      const failed = await importFile(page, doc.org, "importOrg").catch((e) => String(e?.message ?? e).split("\n")[0]);
      record(`${N} · imports`, failed === null, failed ?? "");
      if (failed !== null) continue;
      about(N, "looking for a paragraph to put a mistake in");
      await page.evaluate(ROW_START);
      const starts = await page.evaluate(STARTS);
      if (!starts?.length) {
        record(`${N} · has a paragraph to put a mistake in`, false, starts ? "no line starts a paragraph" : "no editor");
        continue;
      }
      // What the document marks before any mistake is put in: the rule asks
      // only that the mistake adds its own line, not that the corpus is clean.
      about(N, "reading the lines marked before any mistake");
      await page.waitForTimeout(3000);
      const before = new Set(await page.evaluate(ALL_MARKED));
      for (const [i, m] of MISTAKES.entries()) {
        const line = starts[(seed(N) + i * 7919) % starts.length];
        const text = `#${m.name} `;
        const at = `${N} · ${m.script} at line ${line}`;
        about(N, `${m.script} at line ${line}: writing the mistake`);
        await page.evaluate(WRITE, [line, text, false]);
        about(N, `${m.script} at line ${line}: waiting for the error row`);
        const row = await rowFor(page, m.name);
        record(`${at} · a row names it`, !!row, `no error row named the mistake within ${ROW_LIMIT / 1000} s`);
        if (!row) {
          about(N, `${m.script} at line ${line}: taking the mistake away`);
          await page.evaluate(WRITE, [line, text, true]);
          continue;
        }
        about(N, `${m.script} at line ${line}: checking the row is on screen`);
        await row.scrollIntoViewIfNeeded().catch(() => {});
        about(N, `${m.script} at line ${line}: reading the row and the marked line`);
        const seen = await page.evaluate(SEEN, [line]);
        const mine = seen.rows.find((r) => r.text.includes(m.name));
        record(`${at} · its row is on screen and not covered`, mine?.onScreen && !mine.covered, mine ? `on screen ${mine.onScreen}, covered ${mine.covered}` : "the row went away");
        const said = /שורה (\d+)/u.exec(mine?.text ?? "")?.[1];
        record(`${at} · its row says the line`, Number(said) === line, said ? `says line ${said}` : `names no line: ${(mine?.text ?? "").slice(0, 80)}`);
        about(N, `${m.script} at line ${line}: reading every marked line`);
        const extra = (await page.evaluate(ALL_MARKED)).filter((n) => n !== line && !before.has(n));
        record(`${at} · the line is marked, and only it`, seen.marked.includes(line) && !extra.length, `${seen.marked.includes(line) ? "" : "it is not marked; "}also marked: ${extra.join(", ") || "nothing"}`);
        const go = row.locator(".diag-go").first();
        if (await go.count()) {
          about(N, `${m.script} at line ${line}: clicking the row's go button`);
          await go.click({ timeout: 10_000 });
          await page.waitForTimeout(300);
          about(N, `${m.script} at line ${line}: reading the caret line`);
          const caret = await page.evaluate(CARET_LINE);
          record(`${at} · clicking it puts the caret there`, caret === line, `caret on line ${caret}`);
        } else record(`${at} · clicking it puts the caret there`, false, "the row has no go button");
        about(N, `${m.script} at line ${line}: taking the mistake away`);
        await page.evaluate(WRITE, [line, text, true]);
        about(N, `${m.script} at line ${line}: waiting for the error row to go`);
        await row.waitFor({ state: "detached", timeout: ROW_LIMIT }).catch(() => {});
      }
    } catch (e) {
      record(`${N} · the walk finished`, false, String(e.message ?? e).split("\n")[0]);
    } finally {
      about(N, "closing the window");
      await close();
    }
  }
} finally {
  await app.close();
}

const red = judge("diagnostics", results, { complete: !FILTER });
process.exit(red ? 1 : 0);
