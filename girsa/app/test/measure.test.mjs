// What the shiurim panel says for one answer (G7).
//
// The panel is a converter, not a posek: an answer carries both published
// readings and the panel shows both, each with the name and source it came
// from. The mapping is a plain function so it can be checked without a webview.

import { readFileSync } from "node:fs";
import { check, ok } from "./harness.mjs";
import { formatAmount, measureSaid } from "../.tmp-test/measure.mjs";

export function run() {
  check("an amount is printed without trailing zeros", formatAmount(48), "48");
  check("a fraction of a centimetre keeps its digit", formatAmount(86.4), "86.4");
  check("a long fraction is rounded to four places", formatAmount(8.294400000000001), "8.2944");
  check("nothing finite is not printed as a number", formatAmount(Number.NaN), "");

  const said = measureSaid({
    caveat: "These are published measure conversions, not a pesak.",
    readings: [
      {
        value: 1,
        from: "amah",
        from_hebrew: "אמה",
        kind: "length",
        opinion: "naeh",
        called: "R. Chaim Naeh",
        source: "R. Chaim Naeh, Shiurei Torah",
        to: "cm",
        converted: [{ unit: "cm", hebrew: "סנטימטר", amount: 48 }],
      },
      {
        value: 1,
        from: "amah",
        from_hebrew: "אמה",
        kind: "length",
        opinion: "chazon-ish",
        called: "Chazon Ish",
        source: "Chazon Ish, Shiurim",
        to: "cm",
        converted: [{ unit: "cm", hebrew: "סנטימטר", amount: 57.6 }],
      },
    ],
  });

  check("both readings are drawn, in the order they came", said.lines.map((l) => l.called), [
    "R. Chaim Naeh",
    "Chazon Ish",
  ]);
  check(
    "each reading converts the same quantity in its own unit",
    said.lines.map((l) => l.text),
    ["48 סנטימטר", "57.6 סנטימטר"],
  );
  check(
    "each reading carries the source it rests on",
    said.lines.map((l) => l.source),
    ["R. Chaim Naeh, Shiurei Torah", "Chazon Ish, Shiurim"],
  );
  ok("the answer's caveat travels with the reading", said.caveat.includes("not a pesak"));

  // A conversion that lists the whole kind draws every row separated by a dot,
  // rather than dropping all but the first.
  const whole = measureSaid({
    caveat: "c",
    readings: [
      {
        value: 1,
        from: "amah",
        from_hebrew: "אמה",
        kind: "length",
        opinion: "naeh",
        called: "R. Chaim Naeh",
        source: "s",
        converted: [
          { unit: "etzba", hebrew: "אצבע", amount: 24 },
          { unit: "tefach", hebrew: "טפח", amount: 6 },
        ],
      },
    ],
  });
  check("every converted unit is shown", whole.lines[0].text, "24 אצבע · 6 טפח");

  // --- a fast second conversion is not overwritten by the first ------------
  //
  // The converter asks the engine on every Go press. Without a per-request
  // sequence the slower older answer wrote its reading over the newer one.
  const src = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");
  const at = src.indexOf('className = "date-out measure-out"');
  const body = at >= 0 ? src.slice(at, src.indexOf('className = "print-panel-row"', at)) : "";
  ok("the measure panel's conversion is where this guard looks", body.length > 0);
  ok("the conversion counts the asks", body.includes("const mine = ++asking;"));
  ok(
    "and drops an answer a newer ask has replaced",
    body.includes("if (mine !== asking) return;"),
  );
}
