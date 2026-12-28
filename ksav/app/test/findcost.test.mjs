// What searching a sefer-sized document costs.
//
// `findIn` folds every line of the source — and, for the page scope, every page
// — into the normal form matching uses. The fold was a `normalize("NFKD")` and
// a `toLowerCase` per character, so a 634 KB sefer paid for a million and a
// half string operations per query: **664 ms** for one search in node, which is
// six whole-document scans to answer a question a writer asks on every
// keystroke of the find drawer.
//
// Plain Latin and the Hebrew block — the letters and points a sefer is written
// in — need neither a normalise nor a case call, and are folded straight away.
// Held against a scan of the same document, in the same process.
//
// The two are timed back to back in each round (`pairedScans`), not as two
// separate minima, so a burst of machine load lands on both sides of the ratio
// instead of turning a cheap measurement into a red one. The ceiling is not
// loosened: the last check measures a search that does its work twice and holds
// that it is over the fence.

import { ok } from "./harness.mjs";
import { pairedScans, withinPairedScans } from "./costs.mjs";
import { findIn } from "../.tmp-test/find.mjs";
import { scanFromScratch } from "../.tmp-test/spans.mjs";
import { sefer } from "../tools/seferfixture.mjs";

export function run() {
  const text = sefer(810);
  const oneScan = () => scanFromScratch(text);
  let hits = 0;
  const search = () => {
    hits = findIn(text, null, "עיין", { scope: "source", limit: 500 }).hits.length;
  };
  withinPairedScans("searching a sefer costs a couple of scans, not six", search, oneScan, 3);
  ok("the sefer has hits to find", hits === 500);

  // The same search performed twice per call — a deliberately doubled-up
  // implementation, the kind the fence exists to refuse — must still be over
  // the ceiling.
  const doubled = pairedScans(() => {
    search();
    search();
  }, oneScan);
  ok(
    "a doubled-up search is over the fence",
    doubled > 3,
    `${doubled.toFixed(2)} scans of the sefer`,
  );
}
