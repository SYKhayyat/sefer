// The compare desk's two labels (#47).
//
// The drawer itself is DOM, which this suite cannot build; what is testable is
// the one rule that would otherwise mislead silently: a `machine-found` claim
// says that a machine found it and is not curated fact until a person confirms
// it, and a claim the reader drew says so. Everything else draws the engine's
// answer.

import { claimSaid, laneRowSaid } from "../.tmp-test/compareview.mjs";
import { check, ok } from "./harness.mjs";

function row(over = {}) {
  return {
    method: "machine-found",
    confidence: 0.4,
    curated: false,
    mine: false,
    confirmed: false,
    ...over,
  };
}

export function run() {
  {
    const said = claimSaid(row());
    ok("a machine-found claim names the algorithm", said.includes("אלגוריתם") || said.includes("algorithm"));
    ok("and says it is not curated fact", said.includes("לא אושר") || said.includes("not confirmed"));
    ok("and carries its confidence", said.includes("40%"), said);
  }

  {
    const said = claimSaid(row({ curated: true, confirmed: true }));
    ok("a confirmed claim is not called unconfirmed any more", !said.includes("לא אושר") && !said.includes("not confirmed"), said);
    ok("and still names how it was found", said.includes("אלגוריתם") || said.includes("algorithm"));
  }

  {
    const said = claimSaid(row({ method: "by-hand", curated: true, mine: true }));
    ok("a drawn claim says it was drawn by hand", said.includes("ביד") || said.includes("hand"), said);
  }

  {
    const said = claimSaid(row({ method: "sefaria-seed", curated: true, confidence: 0.85 }));
    ok("a corpus seed names the corpus", said.includes("מאגר") || said.includes("corpus"), said);
    ok("and its confidence", said.includes("85%"), said);
  }

  {
    const row = {
      title: "דברים",
      said: "ה:ו",
      gone: false,
      method: "machine-found",
      confidence: 0.4,
    };
    const said = laneRowSaid(row);
    check("a lane row carries sefer, place and method", said.includes("דברים ה:ו") && (said.includes("אלגוריתם") || said.includes("algorithm")) && said.includes("40%"), true);
    ok("and marks an unconfirmed machine claim on the lane itself", said.includes("לא אושר") || said.includes("not confirmed"), said);
  }

  {
    const said = laneRowSaid({ ...row(), title: "דברים", said: "", gone: true, method: "by-hand", confidence: 1 });
    ok("a gone place is named without an address", said.includes("דברים") && !said.includes("undefined"), said);
  }
}
