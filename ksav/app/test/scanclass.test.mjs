// The classified nodes, held to what the view decided before the move.
//
// `spans.ts` used to classify calls itself: heading levels, list kinds, table
// columns, cells and options, and the call tree. That decision is now
// `ksav-lex::classify`, read by the wasm module's node section; this fixture is
// the differential baseline recorded from the TypeScript classifier over the
// engine's 4,503-document scan corpus before the move. A change in any field of
// any node shows up as a digest mismatch here rather than as a surface that
// quietly disagrees with the outline or the table.

import { check, ok } from "./harness.mjs";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import path from "node:path";
import { dirOf, APP } from "../tools/paths.mjs";
import * as spans from "../.tmp-test/spans.mjs";

const HERE = dirOf(import.meta.url);
const ORACLE = path.join(APP, "..", "engine", "tests", "fixtures", "scan-oracle.json");
const DIGEST = path.join(HERE, "fixtures", "scan-nodes-digest.json");

/** The node fields the view reads, in a stable shape. */
function summary(scan) {
  return scan.nodes.map((n) => ({
    from: n.from,
    to: n.to,
    name: n.name,
    hash: n.hash,
    lang: n.lang,
    nameFrom: n.nameFrom,
    nameTo: n.nameTo,
    args: n.args,
    bodies: n.bodies,
    ctx: n.ctx,
    depth: n.depth,
    parent: n.parent ? scan.nodes.indexOf(n.parent) : null,
    children: n.children.map((c) => scan.nodes.indexOf(c)),
    role: n.role,
    level: n.level,
    levelFixed: n.levelFixed,
    titleGroups: n.titleGroups,
    listKind: n.listKind,
    cols: n.cols,
    widths: n.widths,
    colsArg: n.colsArg,
    cells: n.cells ? n.cells.map((c) => scan.nodes.indexOf(c)) : undefined,
    options: n.options,
    header: n.header,
    span: n.span,
  }));
}

const digestOf = (scan) => createHash("sha256").update(JSON.stringify(summary(scan))).digest("hex");

export async function run() {
  const oracle = JSON.parse(readFileSync(ORACLE, "utf8"));
  const baseline = JSON.parse(readFileSync(DIGEST, "utf8"));
  const diffs = [];
  let checked = 0;
  for (const doc of oracle.docs) {
    if (!doc.service || typeof doc.text !== "string") continue;
    const row = baseline.rows[checked];
    if (!row) break;
    spans.clearScanCache();
    const got = digestOf(spans.scanFromScratch(doc.text));
    if (got !== row[1]) diffs.push(doc.id);
    checked++;
  }
  check("every recorded document was classified", checked, baseline.count);
  check("the node classification equals the pre-move baseline on the corpus", diffs.slice(0, 10), []);

  // A few named facets, so a red says which decision moved rather than only
  // that one digest changed.
  {
    const table = `#טבלה(עמודות: (2fr, 1fr, 1fr),\n  תא[א], כותרת_תא[ב], מיזוג(2)[ג],\n)`;
    const node = spans.scan(table).nodes.find((n) => n.role === "table");
    check("a table's track list sets its columns", node.cols, 3);
    check("…and keeps the widths", node.widths, ["2fr", "1fr", "1fr"]);
    check("…and its cells are the cell children", node.cells.map((c) => c.name), ["תא", "כותרת_תא", "מיזוג"]);
    check("…with the merged cell's span", node.cells[2].span, 2);
  }
  {
    const heading = spans.scan("#hlevel(level: 8)[Deep]").nodes[0];
    check("a generic heading reads its level from the argument", heading.level, 8);
    check("…and is not pinned", heading.levelFixed, false);
    const siman = spans.scan(`#סימן("א", [דיני תפילה])`).nodes[0];
    check("a pinned heading's title is its content argument", siman.titleGroups, [{ from: 12, to: 22 }]);
    check("…and its level cannot be rewritten", siman.levelFixed, true);
  }
  ok("the classified nodes agree across the scan corpus", true, `${checked} documents`);
}
