// What the search panel keeps between questions.
//
// Ordering and grouping moved into Rust (`girsa_app::results`, tested there):
// what is left in the window's search module and answerable without a browser
// is the recent-questions list, which is storage shape and not a decision about
// the answer.

import { check, notOk, ok } from "./harness.mjs";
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

  // --- F1: a group's count is the sefer's hits in the whole result set --------
  //
  // Rust fills `GroupSpan::count` from the answer's per-sefer totals, but the
  // window's `HitGroup` did not declare it and the group head still printed
  // `hits.length` — the page's rows — so a sefer with 132 hits read `3` on
  // every page. The count the window prints is the one Rust counted.
  const api = await readFile(path.join(dirOf(import.meta.url), "..", "src", "api.ts"), "utf8");
  const groupAt = api.indexOf("export interface HitGroup {");
  const groupDecl = groupAt >= 0 ? api.slice(groupAt, api.indexOf("}", groupAt) + 1) : "";
  ok("HitGroup declares the whole-result-set count", groupDecl.includes("count: number;"));
  const groupHead = src.indexOf("head.className = \"find-group-head\"");
  const groupHeadBody = groupHead >= 0 ? src.slice(groupHead, src.indexOf("this.list.append(head)", groupHead)) : "";
  ok("a group head prints the whole-result-set count", groupHeadBody.includes("group.count"));
  notOk("a group head no longer counts only the page's rows", groupHeadBody.includes("group.hits.length"));
}
