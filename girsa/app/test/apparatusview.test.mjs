// The apparatus panel's plain decisions (#50).
//
// The panel draws variants, notes, witnesses and translations as separate
// lanes. What is worth testing here is what can be wrong without changing the
// shape of the screen: provenance dropping a license, a registry reported as
// checked when it was not read, or an edition disappearing from the beside
// header.

import { readFileSync } from "node:fs";
import { check, ok } from "./harness.mjs";
import {
  provenanceFacts,
  witnessKindSaid,
  witnessNamesChecked,
  besideEdition,
} from "../.tmp-test/apparatusview.mjs";

export function run() {
  check(
    "provenance keeps its source, edition and licence",
    provenanceFacts({ source: "fake sheet", edition: "fake-v1", license: "CC0" }),
    ["fake sheet", "fake-v1", "CC0"],
  );
  check(
    "provenance without a licence does not show an empty field",
    provenanceFacts({ source: "fake sheet", edition: "fake-v1" }),
    ["fake sheet", "fake-v1"],
  );

  check(
    "an unread witness register is not reported as checked",
    witnessNamesChecked({ state: "unread", why: "bad json" }),
    false,
  );
  check(
    "a missing witness register is not reported as checked",
    witnessNamesChecked({ state: "no_file" }),
    false,
  );
  check(
    "a read witness register is reported with its edition",
    witnessNamesChecked({ state: "checked", version: "fake-w1" }),
    true,
  );

  check(
    "the beside header names the edition the translations were read from",
    besideEdition({ state: "read", version: "fake-t1", held: [] }),
    "fake-t1",
  );
  check(
    "no beside file has no edition to name",
    besideEdition({ state: "no_file" }),
    "",
  );

  ok(
    "a manuscript kind is called something on the page",
    witnessKindSaid("manuscript").length > 0,
  );
  ok(
    "a printing kind is called something else",
    witnessKindSaid("printing") !== witnessKindSaid("manuscript"),
  );

  // --- a tab switch keeps keyboard focus on the tab ------------------------
  //
  // The tab strip is rebuilt by replaceChildren on every switch. A reader who
  // pressed Enter on a tab button used to lose the keyboard to the page.
  const source = readFileSync(new URL("../src/apparatusview.ts", import.meta.url), "utf8");
  ok("each apparatus tab carries its key for focus to find it again", /control\.dataset\.tab = tab;/.test(source));
  const at = source.indexOf("private drawTabs(): void {");
  const body = at >= 0 ? source.slice(at, source.indexOf("\n  }", at)) : "";
  ok("the tab redraw remembers which tab had focus", body.includes("const which ="));
  ok(
    "and returns focus to that tab after rebuilding the strip",
    body.includes('[data-tab="${which}"]') && body.includes(".focus({ preventScroll: true })"),
  );
}
