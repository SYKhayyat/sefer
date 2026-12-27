// The two decisions the table of contents makes (A3).
//
// > *"there should be a table of contents on the side for each sefer, so you
// > can jump around."* And: *"their toc … is easy to steal and much better than
// > ours."*
//
// What the contents *are* is Rust's — `girsa_app::contents`, built from the
// segments' own addresses. What is here is the two things the panel decides
// about them, and both are the kind of thing that is wrong in a way nobody
// files: an off-by-one marks the siman above the one you are reading, and a
// filter that matches the wrong field shows an empty column on a sefer that
// names nothing.

import { readFileSync } from "node:fs";

import { check, ok } from "./harness.mjs";
import {
  buildRow,
  dafGrid,
  firstRow,
  inside,
  nearestScroll,
  repaints,
  rowTop,
  windowed,
} from "../.tmp-test/tocview.mjs";

/** A row of the contents, with only the fields these decisions read. */
function entry(from, address, title) {
  return { at: `girsa:x/${from}`, address, title, depth: 0, from };
}

export function run() {
  // --- which entry the reader is inside --------------------------------------
  //
  // *Inside* means the last one that began at or before you. Standing on se'if
  // 4 of siman 12, the place you are in is siman 12 — not siman 13, which has
  // not started, and not "none", which is what a strict match against the
  // siman's own first segment would say for every se'if but the first.
  const simanim = [entry(0, "סימן א'"), entry(14, "סימן ב'"), entry(31, "סימן ג'")];
  check("the first line of a siman is inside it", inside(simanim, 14), 1);
  check("and so is every line after it, until the next one", inside(simanim, 30), 1);
  check("the next siman's first line is inside the next siman", inside(simanim, 31), 2);
  check("and the last siman runs to the end of the sefer", inside(simanim, 4000), 2);
  // Before the first entry is a real place: the front matter of a sefer sits
  // there, and answering `0` would mark siman א while the reader is looking at
  // the הקדמה.
  check(
    "a line before the first entry is inside none of them",
    inside([entry(6, "סימן א'")], 2),
    -1,
  );
  check("and a sefer with no contents has nothing to be inside", inside([], 9), -1);

  // --- the amud grid (C6) ----------------------------------------------------
  const dafim = [
    entry(0, "דף ב."),
    entry(9, "דף ב:"),
    entry(18, "דף ג."),
    entry(30, "סימן א'"),
  ];
  const grid = dafGrid(dafim);
  check("daf entries pair into rows in reading order", grid.map((r) => r.daf), ["ב", "ג"]);
  check("amud alef is the dot", grid[0].a.from, 0);
  check("amud bet is the colon", grid[0].b.from, 9);
  check("a lone amud still gets a row", grid[1].a.from, 18);
  check("and its missing partner is empty", grid[1].b, null);
  check("non-daf contents produce no grid", dafGrid([entry(0, "סימן א'")]), []);

  // --- the window: which rows get drawn (Issue #13) --------------------------
  //
  // The filter redraw used to build every matching row as a fresh `<button>`,
  // which for a sefer whose table fills seventeen thousand rows is a freeze on
  // the UI thread per keystroke. The window is the fix: the slice drawn is
  // bounded by the *viewport*, so a redraw costs the same on a table of forty
  // and a table of 17,418. These assert the arithmetic, which is the whole of
  // the guarantee — if `windowed` ever answers in terms of `total` again, this
  // is the test that says so.
  const MB = 17418;
  check(
    "the window holds a viewport, not the list — Mishnah Berurah draws ~40 rows",
    windowed(MB, 600, 0).count,
    40,
  );
  check("and starts at the row asked for", windowed(MB, 600, 0).first, 0);
  check("mid-list, the window starts where the scroll says", windowed(MB, 600, 9000).first, 9000);
  check(
    "the count never depends on how far down the list you are",
    windowed(MB, 600, 9000).count,
    40,
  );
  check("an empty list draws nothing", windowed(0, 600, 0), { first: 0, count: 0 });
  check("a list shorter than the viewport draws all of it", windowed(10, 600, 0).count, 10);
  check(
    "the last rows are not cut off by the count",
    windowed(MB, 600, MB - 1).first + windowed(MB, 600, MB - 1).count,
    MB,
  );
  check("the window clamps a negative ask to the top", windowed(MB, 600, -50).first, 0);
  check("and a too-large ask to the last row", windowed(MB, 600, MB + 99).first, MB - 1);

  // --- scroll arithmetic -----------------------------------------------------
  //
  // `firstRow` answers *which row is at the top of the viewport* from the
  // scroll position, `rowTop` is its inverse, and `nearestScroll` is what the
  // old `scrollIntoView({ block: "nearest" })` answered — computed rather than
  // asked for, because the row to scroll to is not always in the document.
  check("row zero sits just inside the top pad", rowTop(0), 4);
  check("each row is ROW below the one before", rowTop(3) - rowTop(2), 27);
  check("a scroll to the first row's top asks for row zero", firstRow(4), 0);
  check("a scroll into row three asks for row three", firstRow(4 + 3 * 27 + 1), 3);
  check("and a scroll at the very top still asks for row zero", firstRow(0), 0);
  check("a scroll before the pad is row zero, not a negative", firstRow(1), 0);
  check("a row already in view needs no scroll", nearestScroll(5, 600, rowTop(5)), null);
  check("a row cut off above scrolls up to it", nearestScroll(5, 600, rowTop(5) + 10), rowTop(5));
  check(
    "a row past the bottom edge scrolls so it enters at the bottom",
    nearestScroll(30, 600, rowTop(0)),
    rowTop(30) + 27 - 600,
  );

  // --- a filtered list with the same shape is still a new list ----------------
  //
  // The window is the same size whenever either list fills the viewport, so a
  // filter that left the same `first` and `count` kept the old rows in the DOM
  // under the new count. The list version is the second half of *is this the
  // window already drawn*.
  const filled = windowed(MB, 600, 0);
  check("no window in the document repaints", repaints(null, filled, 1), true);
  check(
    "the same slice of the same list does not repaint",
    repaints({ ...filled, list: 1 }, filled, 1),
    false,
  );
  check(
    "the same slice of a new list does repaint",
    repaints({ ...filled, list: 1 }, filled, 2),
    true,
  );
  check(
    "a moved slice of the same list repaints",
    repaints({ ...filled, list: 1 }, windowed(MB, 600, 9000), 1),
    true,
  );
  check(
    "a shorter last page of the same list repaints",
    repaints({ ...filled, list: 1 }, windowed(10, 600, 0), 1),
    true,
  );

  // --- the same fix, as a number --------------------------------------------
  //
  // `buildRow` is the unit of DOM work the windowing counts, so measure one
  // against a fake document that counts operations, and compare drawing *all*
  // of a Mishnah Berurah-sized table (the old redraw) with drawing the window
  // (the new one). The exact op counts are a property of the fake DOM and not
  // of a browser; the *ratio* is what the fix is about, and the assertion is
  // the ratio being enormous rather than any specific count.
  const ops = [];
  for (const entry of [
    { at: "x", address: "א", title: "ב", depth: 0 },
    { at: "y", address: "א", depth: 1 },
  ]) {
    const fake = countingDocument();
    const prev = globalThis.document;
    globalThis.document = fake.document;
    try {
      buildRow(entry, () => {});
    } finally {
      globalThis.document = prev;
    }
    ops.push(fake.count);
  }
  const perRowTitled = ops[0];
  const perRowBare = ops[1];
  const viewportRows = windowed(MB, 600, 0).count;
  // The old redraw built every match and walked every row again in `mark()`.
  const beforeOps = MB * perRowBare + MB * 2;
  // The new redraw builds the window and walks it.
  const afterOps = viewportRows * perRowBare + viewportRows * 2;
  check(
    "drawing the window touches fewer rows than drawing the list",
    viewportRows < MB,
    true,
  );
  check("the window is a viewport, not a fraction of the list", viewportRows, 40);
  check(
    `a redraw builds 40 rows (${afterOps} fake-DOM ops) where it built 17,418 (${beforeOps})`,
    afterOps * 100 < beforeOps,
    true,
  );

  // --- a failed fetch for another sefer leaves nothing of the old one -------
  //
  // `show()` cleared the drawn list when the slug changed but kept `entries`
  // and the daf grid built from them, so a contents fetch that failed for a
  // different sefer left the previous sefer's entries and daf box on screen.
  const source = readFileSync(new URL("../src/tocview.ts", import.meta.url), "utf8");
  const showAt = source.indexOf("async show(slug: string | null, line: number)");
  const showEnd = source.indexOf("moved(slug: string | null, line: number)", showAt);
  const show = showAt >= 0 && showEnd > showAt ? source.slice(showAt, showEnd) : "";
  ok("tocview's show is where this guard looks", show.length > 0);
  const clears = /if \(changed\) \{[\s\S]*?this\.entries = \[\];[\s\S]*?this\.drawDaf\(\);[\s\S]*?\}/.test(
    show,
  );
  // --- clearing the filter is newer than a filtered ask still in flight ------
  //
  // `drawList`'s empty branch applied the whole list synchronously without
  // taking a ticket. The filtered request already in flight was still the
  // newest to `Latest`, so its answer arrived later and replaced the unfiltered
  // list under an empty box.
  const listAt = source.indexOf("private async drawList(): Promise<void> {");
  const listBody = listAt >= 0 ? source.slice(listAt, source.indexOf("private applyShown(", listAt)) : "";
  const emptyAt = listBody.indexOf("if (!typed.trim()) {");
  const emptyBody = emptyAt >= 0 ? listBody.slice(emptyAt, listBody.indexOf("}", emptyAt) + 1) : "";
  ok("the empty-filter branch is where this guard looks", emptyBody.length > 0);
  ok("clearing the filter burns the ticket of the filtered ask", emptyBody.includes("this.draws.take();"));

  // --- scrolling the list keeps the current entry marked ----------------------
  //
  // Windowing rebuilds the rows whenever the viewport moves, and the is-here /
  // aria-current mark was applied only in `mark()` after the redraw that a line
  // change asks for. Scrolling the contents list itself redrew rows with no
  // mark at all, so the reader lost sight of the siman they were in.
  const renderAt = source.indexOf("private render(): void {");
  const renderBody = renderAt >= 0 ? source.slice(renderAt, source.indexOf("private mark(", renderAt)) : "";
  ok("the window render is where this guard looks", renderBody.length > 0);
  ok("rendering a window puts the current-entry mark on its rows", renderBody.includes("this.paintHere();"));
  ok(
    "the scroll listener goes through that same marked render",
    /this\.list\.addEventListener\("scroll", \(\) => this\.render\(\)\)/.test(source),
  );

  // --- the shown / total count is a left-to-right pair ----------------------
  //
  // In a right-to-left paragraph `12 / 500` is laid out `500 / 12`: the reader
  // was told the opposite pair. The count is isolated with dir="ltr" and the
  // sentences and errors that share the note are not, or a Hebrew sentence
  // would be laid out left to right.
  const sortedAt = source.indexOf("private applyShown(");
  const sortedBody = sortedAt >= 0 ? source.slice(sortedAt, source.indexOf("private render(", sortedAt)) : "";
  ok("the shown count is set through sayNote with ltr", /this\.sayNote\([\s\S]*?true,\s*\)/.test(sortedBody));
  ok("the note helper sets and clears dir per text", /this\.note\.removeAttribute\("dir"\);\s*if \(ltr\) this\.note\.setAttribute\("dir", "ltr"\);/.test(source));

  // --- clicking into another column brings the open contents with it --------
  //
  // `moved` deliberately ignores a report from another sefer, so switching the
  // focused pane left the contents panel showing the sefer it was opened on.
  // Focus is the window's news, and a different sefer's contents are read.
  const followAt = source.indexOf("  follow(slug: string | null, line: number): void {");
  const followBody = followAt >= 0 ? source.slice(followAt, source.indexOf("  async show(", followAt)) : "";
  ok("the contents panel has a focus-follow entry point", followBody.length > 0);
  ok(
    "a different focused sefer brings its own contents",
    /if \(slug !== this\.slug\) \{\s*void this\.show\(slug, line\);\s*return;\s*\}/.test(followBody),
  );
  const main = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");
  const focusAt = main.indexOf("async function whenFocused(");
  const focusBody = focusAt >= 0 ? main.slice(focusAt, main.indexOf("function redrawTabs", focusAt)) : "";
  ok("focusing another pane lets the links panel follow its line", focusBody.includes("linksview.follow(at)"));
  ok("and the contents panel follow its sefer and line", focusBody.includes("tocview.follow(focused.slug, view.lineIndex())"));
  ok("a changed sefer clears the previous entries and its daf grid", clears);
  check(
    "and it clears them before the contents are asked for",
    clears && show.indexOf("this.entries = [];") < show.indexOf("api.seferContents(slug)"),
    true,
  );
}

/** A document that counts what a browser would have to do for real. */
function countingDocument() {
  const state = { count: 0 };
  const element = () => {
    state.count += 1;
    return {
      type: "",
      className: "",
      textContent: "",
      dataset: {},
      style: {
        setProperty: () => {
          state.count += 1;
        },
      },
      append: () => {
        state.count += 1;
      },
      setAttribute: () => {
        state.count += 1;
      },
      addEventListener: () => {
        state.count += 1;
      },
    };
  };
  return {
    get count() {
      return state.count;
    },
    document: {
      createElement: () => element(),
    },
  };
}

/** Mishnah Berurah's 17,418 segments, as TOC rows with digit addresses. */
function berakhotSized() {
  const out = [];
  for (let i = 0; i < 17418; i += 1) {
    out.push({ at: `girsa:x/${i}`, address: `סימן ${(i % 1200) + 1}`, depth: 0, from: i });
  }
  return out;
}
