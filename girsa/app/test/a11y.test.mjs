// The accessibility pass over the first-run home surface and the reading (K6).
//
// The review's K6 take was an audit of the new surfaces: reduced motion is
// honoured, every panel has an Escape path, and a reader who cannot see the
// screen can still find the main region, its one heading and the search box on
// the screen they meet first. The reduced-motion half is held by
// `styles.test.mjs`; the Escape table by `panel.test.mjs`. This file holds the
// landmarks and headings of the home surface and of the sefer's own page, which
// no DOM test can see because the window builds them from strings.

import { readFile } from "node:fs/promises";
import path from "node:path";
import { ok } from "./harness.mjs";
import { dirOf } from "../tools/paths.mjs";

const HERE = dirOf(import.meta.url);
const SRC = path.resolve(HERE, "..", "src");

async function source(name) {
  return readFile(path.join(SRC, name), "utf8");
}

export async function run() {
  const main = await source("main.ts");
  const css = await source("styles.css");

  // --- the first screen is a landmark and its wordmark is the heading --------
  const emptyAt = main.indexOf("function nothingOpen");
  ok("the home surface is where this check looks", emptyAt > 0);
  const empty = main.slice(emptyAt, main.indexOf("\n}", emptyAt) + 2);

  ok(
    "the first screen is a main landmark (K6)",
    /empty\.setAttribute\("role", "main"\)/.test(empty),
  );
  ok(
    "and the landmark is named",
    /empty\.setAttribute\("aria-label", say\("theReading"\)\)/.test(empty),
  );
  ok(
    "the wordmark is the screen's one heading, not a paragraph",
    /const title = document\.createElement\("h1"\)/.test(empty) &&
      /title\.className = "empty-title"/.test(empty),
  );
  ok(
    "the home heading keeps the wordmark's weight in the stylesheet",
    /\.empty-title\s*\{[^}]*font-weight:\s*400;/.test(css),
  );

  // --- the search box is a named search landmark -----------------------------
  ok(
    "the home search is a search landmark",
    /form\.setAttribute\("role", "search"\)/.test(empty),
  );
  ok(
    "and it is named in the reader's language",
    /form\.setAttribute\("aria-label", say\("homeSearch"\)\)/.test(empty),
  );
  ok(
    "its box is named too — a placeholder is not a name",
    /field\(say\("homeSearch"\),\s*\{[\s\S]*?type: "search"/.test(empty),
  );

  // --- every section is named by its heading ---------------------------------
  ok(
    "each home section is labelled by its own heading",
    /head\.id = `home-part-\$\{\(partNumber \+= 1\)\}`;/.test(empty) &&
      /part\.setAttribute\("aria-labelledby", head\.id\)/.test(empty),
  );
  ok(
    "and the part headings are h2 under the h1",
    /const head = document\.createElement\("h2"\)/.test(empty),
  );

  // --- a sefer's own page (A4) is sections with headings ----------------------
  const book = await source("bookview.ts");
  ok(
    "a sefer's own page names each section with a heading",
    /const heading = document\.createElement\("h3"\)/.test(book),
  );

  // --- the controls have visible focus when reached by keyboard --------------
  ok(
    "a home card shows focus, not only hover",
    /\.home-card:focus-visible\s*\{/.test(css),
  );
  ok(
    "the reading ruler overlay is hidden from the accessibility tree",
    /band\.setAttribute\("aria-hidden", "true"\)/.test(await source("ruler.ts")),
  );

  // --- K3: a narrow window folds the advanced toolbar under one button -------
  ok(
    "the narrow-window More toggle states whether it is expanded",
    /moreTools\.setAttribute\("aria-expanded", String\(open\)\)/.test(main) &&
      /moreTools\.setAttribute\("aria-expanded", "false"\)/.test(main),
  );
  ok(
    "the advanced toolbar controls are marked as the ones the narrow rule hides",
    /dates\.classList\.add\("tools-advanced"\)/.test(main) &&
      /ruler\.classList\.add\("tools-advanced"\)/.test(main),
  );
  ok(
    "the narrow-width rule hides them until More is pressed",
    /@media \(max-width: 760px\)\s*\{[\s\S]*?\.tools \.tools-advanced\s*\{\s*display:\s*none;/.test(css) &&
      /\.tools\.is-more-open \.tools-advanced\s*\{\s*display:\s*inline-block;/.test(css),
  );

  // --- K2: a sefer's own look falls back to the window's ---------------------
  ok(
    "a sefer's own page offers its own paper and width",
    /book\.look\?\.paper/.test(book) && /book\.look\?\.column_ch/.test(book),
  );
  ok(
    "its own font is saved separately from the window's",
    /api\.setBookFont\(slug, font \|\| null\)/.test(book) && /api\.setBookLook\(slug, paper, columnCh\)/.test(book),
  );
}
