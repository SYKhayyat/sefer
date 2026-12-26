// What the search panel keeps between questions.
//
// Ordering and grouping moved into Rust (`girsa_app::results`, tested there):
// what is left in the window's search module and answerable without a browser
// is the recent-questions list, which is storage shape and not a decision about
// the answer.

import { check, ok } from "./harness.mjs";
import { readFile } from "node:fs/promises";
import path from "node:path";
import { dirOf } from "../tools/paths.mjs";
import { parseRecent, rememberQuery } from "../.tmp-test/search.mjs";

export async function run() {
  check("a recent search goes to the front once", rememberQuery(["שבת", "ברכות"], "שבת"), ["שבת", "ברכות"]);
  check("a new recent search is added", rememberQuery(["שבת"], "  ברכות  "), ["ברכות", "שבת"]);
  check("an empty search is not remembered", rememberQuery(["שבת"], "  "), ["שבת"]);
  check("the recent list is capped", rememberQuery(["a", "b", "c"], "d", 2), ["d", "a"]);
  check("recent storage ignores malformed data", parseRecent("not json"), []);
  check("recent storage drops non-strings and duplicates", parseRecent('["a","a",2," b ",""]'), ["a", "b"]);

  // --- a cleared box is a newer answer than the question in flight -----------
  //
  // `draws.attempt` guarded the ask and the draw, but the empty-query branch
  // returned before taking a ticket — so clearing the box while a query was in
  // flight let the old answer land on the cleared panel and put the previous
  // results back. The rule is two lines in one place; this reads that place.
  const src = await readFile(path.join(dirOf(import.meta.url), "..", "src", "search.ts"), "utf8");
  const emptyAt = src.indexOf('if (typed === "") {');
  const emptyBranch = emptyAt >= 0 ? src.slice(emptyAt, src.indexOf("}", emptyAt) + 1) : "";
  ok("the empty-query branch is where this guard looks", emptyBranch.length > 0);
  ok("clearing the box burns the ticket of a search in flight", emptyBranch.includes("this.draws.take();"));
  const closeAt = src.indexOf("  close(): void {");
  const closeBody = closeAt >= 0 ? src.slice(closeAt, src.indexOf("\n  }", closeAt)) : "";
  ok("closing the search panel burns its ticket too", closeBody.includes("this.draws.take();"));

  // --- J2: the search budget's shape ----------------------------------------
  //
  // What the review asked for is a shape, not a latency: counts first, one page
  // of bodies at a time rather than the whole set, and the page number visible.
  // The engine pages at `enough::A_PAGE` (25, held in Rust) and the window asks
  // for one page and draws only that page's hits.
  ok(
    "the panel asks the engine for one page, not the whole set",
    /api\.find\(typed, page\)/.test(src),
  );
  ok("the header counts the whole set", /found\.total/.test(src));
  ok("and says which page of how many is on screen", /found\.pages/.test(src));
  ok("the next-page button advances the page it asks for", /this\.page \+= 1;/.test(src));
  ok("only the page's own hits are drawn", /for \(const hit of found\.hits\) drawHit\(hit, false\);/.test(src));
}
