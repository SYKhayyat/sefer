// The picker's filter: only the newest answer draws.
//
// The open/mefarshim door asks the engine on every settled keystroke. `Latest`
// covers that path, but the empty filter over a mefaresh list is drawn
// synchronously from data already in hand — and it used to leave the ticket of
// a search still in flight untouched. Clearing the box after a search that had
// not come back yet therefore kept the old answer current, and it landed on top
// of the unfiltered list.

import { readFileSync } from "node:fs";

import { ok } from "./harness.mjs";

export function run() {
  const source = readFileSync(new URL("../src/picker.ts", import.meta.url), "utf8");
  const at = source.indexOf("private async redraw(): Promise<void> {");
  ok("the picker has its redraw method", at >= 0);
  const body = at >= 0 ? source.slice(at, source.indexOf("  private fill(", at)) : "";

  // The synchronous empty-filter branch must burn the draw ticket, as the
  // non-beside branch's `Latest.run` does by taking one.
  const branch = body.indexOf("if (query.length === 0 && this.beside) {");
  ok("the empty-filter beside branch exists", branch >= 0);
  const head = branch >= 0 ? body.slice(branch, branch + 1500) : "";
  ok("and the branch burns an older search's ticket before drawing", head.includes("this.draws.take();"));
  ok(
    "and the ticket is taken before the woven list is drawn",
    head.indexOf("this.draws.take();") >= 0 && head.indexOf("this.draws.take();") < head.indexOf("this.fill("),
  );
}
