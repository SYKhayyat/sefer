// The pure half of "all notes selected" (#152): what deleting every note cuts,
// and what counts as a note already wrapped.

import { check, ok, notOk } from "./harness.mjs";
import { isWrapped, wrapParts } from "../.tmp-test/allnotes.mjs";
import { noteRemovalRanges } from "../.tmp-test/deferred.mjs";

const cut = (doc, markers) =>
  noteRemovalRanges(doc, markers).reduceRight((out, r) => out.slice(0, r.from) + out.slice(r.to), doc);

export async function run() {
  const inline = "א#הערה[ראשונה]ב#הערה[שנייה #הערה[פנימית]]ג";
  check(
    "inline notes go whole, nested ones with them",
    cut(inline, [inline.indexOf("#"), inline.indexOf("#הערה[שנייה")]),
    "אבג",
  );

  const deferred = 'פתיחה #הערה_בשם("א") סוף.\n\n#גוף_הערה("א")[גוף]';
  check("a deferred note goes with its definition", cut(deferred, [deferred.indexOf("#")]), "פתיחה  סוף.\n");

  const shared = 'א #הערה_בשם("א") ב #הערה_בשם("א")\n\n#גוף_הערה("א")[גוף]';
  ok(
    "a definition another marker still names stays",
    cut(shared, [shared.indexOf("#")]).includes('#גוף_הערה("א")[גוף]'),
  );

  check("a wrapping command splits at its caret", wrapParts("#הדגשה[|]"), { open: "#הדגשה[", close: "]" });
  check("a command of two parts does not", wrapParts("#רשימה[#פריט[|]]"), null);
  ok("a body that is one call is wrapped", isWrapped("#b[x [y] z]", "#b[", "]"));
  notOk("two calls side by side are not one", isWrapped("#b[x] y #b[z]", "#b[", "]"));
}
