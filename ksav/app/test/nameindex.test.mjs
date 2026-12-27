// The by-name index of the scan is one pass and is carried through an edit
// (item 9 of the performance plan).
//
// The lints ask where commands of each rule are; before the index every rule
// filtered every call in the document, and after it every edit rebuilt that
// work from the whole node list. These assertions count the nodes the index
// reads: once for the first rule, none for the next rule on the same scan, and
// only the stretch an edit reached and what follows for a new scan.

import { check, ok } from "./harness.mjs";
import * as spans from "../.tmp-test/spans.mjs";
import { sefer } from "../tools/seferfixture.mjs";

export async function run() {
  const base = sefer(120);
  const scan = spans.scan(base);
  spans.resetNameIndexInstrumentation();
  const first = spans.nodesNamed(scan, ["הערתסיום", "endnote"]);
  check("the first rule reads every call once", spans.nameIndexReads(), scan.nodes.length);
  const readAfterFirst = spans.nameIndexReads();
  spans.nodesNamed(scan, ["הדגשה"]);
  spans.nodesNamed(scan, ["כותרת1"]);
  spans.nodesNamed(scan, ["טבלה", "תא"]);
  check("the rules after it read no node at all", spans.nameIndexReads(), readAfterFirst);
  check("a name the document does not call finds nothing", first.length, 0);

  // An edit in the middle: a fresh scan carries the index, and only the calls
  // from the stretch on are read.
  const mid = Math.floor(base.length / 2);
  const edited = base.slice(0, mid) + "א" + base.slice(mid);
  const next = spans.scan(edited);
  spans.resetNameIndexInstrumentation();
  const after = spans.nodesNamed(next, ["הערתסיום", "endnote"]);
  ok(
    "an edited scan reuses the index before the stretch",
    spans.nameIndexReads() < next.nodes.length,
    `${spans.nameIndexReads()} read of ${next.nodes.length}`,
  );
  const whole = spans.scanFromScratch(edited);
  const want = spans.nodesNamed(whole, ["הערתסיום", "endnote"]).map((n) => [n.from, n.to, n.name]);
  const got = after.map((n) => [n.from, n.to, n.name]);
  check("…and answers the same calls a scan from nothing does", got, want);

  // A call moved by the edit is at its new position, not its old one.
  const withCall = "#הערתסיום[שלום]\n" + base;
  spans.scan(withCall);
  const shiftedText = "א" + withCall;
  const moved = spans.scan(shiftedText);
  const named = spans.nodesNamed(moved, ["הערתסיום"]);
  check("a call the edit moved is found at its new offset", named[0]?.from, 1);
  check(
    "…and the text under it is the call",
    moved.text.slice(named[0].from, named[0].nameTo),
    "#הערתסיום",
  );
}
