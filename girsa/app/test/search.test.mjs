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
import { PICKS, parseRecent, pickOf, pickWord, rememberQuery } from "../.tmp-test/search.mjs";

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

  // --- changing where the search looks is a new search -----------------------
  //
  // A rung the reader clicked (the widening that the count under a zero offered)
  // travels with the search as `this.rung`, and every other way of making a new
  // question clears it. Changing the scope did not, so a widened search stayed
  // widened under the new scope and the panel sent `findRung` silently.
  const scopeAt = src.indexOf("this.scope.onChanged(() => {");
  const scopeBody = scopeAt >= 0 ? src.slice(scopeAt, src.indexOf("});", scopeAt)) : "";
  ok("the scope-change handler is where this guard looks", scopeBody.length > 0);
  ok("changing the scope drops a rung applied to the old search", scopeBody.includes("this.rung = null;"));
  // The facet rail's narrow and take-out buttons are the same kind of new
  // question as a scope change: keeping the old rung asked the engine for a
  // widening the reader had not clicked under the new facet.
  const narrowAt = src.indexOf("narrow.addEventListener(\"click\"");
  const narrowBody = narrowAt >= 0 ? src.slice(narrowAt, src.indexOf("const count =", narrowAt)) : "";
  const outAt = src.indexOf("const out = glyph(\"−\"");
  const outBody = outAt >= 0 ? src.slice(outAt, src.indexOf("out.classList.add", outAt)) : "";
  ok("narrowing by a facet row drops the old rung", narrowBody.includes("this.rung = null;"));
  ok("taking a facet row out drops the old rung too", outBody.includes("this.rung = null;"));
  // Opening the search scoped to one of the reader's folders (B5) is also a
  // new scope, so the rung and the page from the old answer are dropped too.
  const folderAt = src.indexOf("async showFolder(");
  const folderBody =
    folderAt >= 0 ? src.slice(folderAt, src.indexOf("async drawControls", folderAt)) : "";
  ok("opening a folder-scoped search is where this guard looks", folderBody.length > 0);
  ok("a folder-scoped search drops a rung applied to the old search", folderBody.includes("this.rung = null;"));
  ok("and starts at the first page", folderBody.includes("this.page = 1;"));

  // --- regular, semantic or hybrid (#19) ------------------------------------
  //
  // The search bar offers the three choices the engine answers, defaults to
  // regular, and hands the pick to `find`. The semantic group is drawn from the
  // answer itself (never asked a second time), and a hybrid fallback is said
  // out loud.
  check("the pick selector offers the three searches in order", [...PICKS], ["regular", "semantic", "hybrid"]);
  check("an unknown pick falls back to regular, not to a lane", pickOf("nonsense"), "regular");
  check("semantic reads back as itself", pickOf("semantic"), "semantic");
  check("hybrid reads back as itself", pickOf("hybrid"), "hybrid");
  ok("every pick has a word", PICKS.every((one) => pickWord(one).length > 0));
  ok("the search sends the reader's pick", /api\.find\(typed, page, this\.pick\)/u.test(src));
  ok("the picker starts on regular", /private pick: Pick = "regular";/u.test(src));
  ok(
    "a semantic group that came with the answer is drawn without a second ask",
    src.includes("this.lane.showAnswer(found.semantic, this.opened)"),
  );
  ok(
    "a regular search keeps the adjacent column asked separately",
    src.includes('if (this.pick === "regular") void this.lane.show(typed, this.opened);'),
  );
  ok(
    "a hybrid fallback is stated in words",
    src.includes('fill("searchFellBack"') && src.includes("found.fell_back"),
  );
  ok("a semantic-only answer says the words were not searched", src.includes('say("searchSemanticOnly")'));

  // --- the lane is asked for the newest search, not the last one to finish --
  //
  // After the literal answer is drawn, `run` awaits the scope refresh and then
  // asks the adjacent lane. A newer search can begin during that round trip;
  // the older run then called `lane.show(oldTyped)` last, took the lane's
  // newest ticket, and drew the old query's semantic rows under the new hits.
  const runAt = src.indexOf("private async run(): Promise<void> {");
  const runBody = runAt >= 0 ? src.slice(runAt, src.indexOf("  private drawChips(", runAt)) : "";
  ok("the search run is where this guard looks", runBody.length > 0);
  ok("every run carries a ticket, the clear included", /const mine = \+\+this\.runCount;/.test(runBody));
  const afterScope = runBody.slice(runBody.indexOf("await this.scope.refresh();"));
  ok(
    "a run superseded during the scope refresh does not ask the lane",
    /if \(mine !== this\.runCount\) return;/.test(afterScope) &&
      afterScope.indexOf("if (mine !== this.runCount) return;") < afterScope.indexOf("this.lane.show("),
  );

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
  // --- J2: the search budget's shape ----------------------------------------
  //
  // What the review asked for is a shape, not a latency: counts first, one page
  // of bodies at a time rather than the whole set, and the page number visible.
  // The engine pages at `enough::A_PAGE` (25, held in Rust) and the window asks
  // for one page and draws only that page's hits.
  ok(
    "the panel asks the engine for one page, not the whole set",
    /api\.find\(typed, page, this\.pick\)/.test(src),
  );
  ok("the header counts the whole set", /found\.total/.test(src));
  ok("and says which page of how many is on screen", /found\.pages/.test(src));
  ok("the next-page button advances the page it asks for", /this\.page \+= 1;/.test(src));
  ok("only the page's own hits are drawn", /for \(const hit of found\.hits\) drawHit\(hit, false\);/.test(src));

  // --- F3: the empty-state hint names the operators the engine reads --------
  //
  // The hint promised the site's grammar — "/" alternatives, "-" exclude, "*"
  // suffix, "?" one letter — none of which `Chips::read` handles: a reader who
  // typed them searched for the punctuation. What is drawn is the set the
  // engine actually flips chips for.
  const saySrc = await readFile(path.join(dirOf(import.meta.url), "..", "src", "say.ts"), "utf8");
  const hintAt = saySrc.indexOf("searchOperators: [");
  const hintBlock = hintAt >= 0 ? saySrc.slice(hintAt, saySrc.indexOf("] as Both", hintAt)) : "";
  ok("the empty state has an operator hint", hintBlock.length > 0);
  const chipsSrc = await readFile(
    path.join(dirOf(import.meta.url), "..", "..", "crates", "girsa-search", "src", "chips.rs"),
    "utf8",
  );
  const readAt = chipsSrc.indexOf("pub fn read(&self, typed: &str)");
  const readEnd = readAt >= 0 ? chipsSrc.indexOf("\n    }\n}", readAt) : -1;
  const readBody = readEnd > readAt ? chipsSrc.slice(readAt, readEnd) : "";
  ok("the engine's sigil reader is where this test looks", readBody.includes("strip_prefix"));
  for (const [sigil, read] of [
    ['"', "is_gershayim(c) && !is_inside_a_word"],
    ["*", "starts_with('*')"],
    ["~", "strip_prefix('~')"],
    ["/", "wrapped(&text, '/')"],
    ["@", "strip_prefix('@')"],
    ["=", "strip_prefix('=')"],
  ]) {
    ok(`the engine reads the ${sigil} sigil`, readBody.includes(read));
    ok(`the hint names the ${sigil} sigil the engine reads`, hintBlock.includes(sigil));
  }
}
