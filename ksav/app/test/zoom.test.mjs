// Two zooms, and which of them a key means.
//
// The finding is *"zoom in the source and in the preview"*, and the state it was
// found in was one zoom that only the preview read. So the assertions here are
// about the two things that were missing rather than about arithmetic: that
// there are two surfaces, that each names the settings field it lives in, and
// that the rule deciding which one a Ctrl+= lands on is a rule and not a guess
// buried in `main.ts`.

import { check, ok, notOk, settingsBoot } from "./harness.mjs";
import * as zoom from "../.tmp-test/zoom.mjs";
const DEFAULTS = settingsBoot.settings;
const rules = settingsBoot.rules;
import { DEFAULT_KEYS, readable } from "../.tmp-test/bindings.mjs";

export async function run() {

// ---------------------------------------------------------------- two of them

{
  check("there are two surfaces", [...zoom.SURFACES], ["source", "preview"]);
  check("each names its own settings field", zoom.FIELD_OF, {
    source: "sourceZoom",
    preview: "zoom",
  });
  // The preview's field keeps the old name on purpose: settings are stored by
  // key, so renaming it would throw away the zoom of everybody who has set one.
  check("the preview keeps the field it has always had", zoom.FIELD_OF.preview, "zoom");
  ok("and both ship at 100%", DEFAULTS.zoom === 1 && DEFAULTS.sourceZoom === 1);
}

// ---------------------------------------------------------------- the rule

{
  // The one line of policy the module exists for.
  check("the caret in the text means the text", zoom.surfaceOf(true), "source");
  check("anywhere else means the page", zoom.surfaceOf(false), "preview");
  check("with no preview pane, the menu row zooms the text", zoom.surfaceOf(false, false), "source");
}

// ---------------------------------------------------------------- the bounds

{
  // The bounds, the step and the default are `ksav-settings`'s `Rules`, carried
  // by the boot snapshot; `Writer::sane` is the one clamp on a stored zoom, and
  // `zoom.clamp` applies those same bounds where a page is drawn (#273). The
  // module carries no `MIN`, `MAX`, `STEP` or `DEFAULT` of its own.
  ok("the rules carry the floor and ceiling", rules.zoomMin === 0.5 && rules.zoomMax === 2);
  ok("and 100% between them", rules.zoomMin <= rules.zoomDefault && rules.zoomDefault <= rules.zoomMax);
  ok("the module's clamp reads the rules' bounds", zoom.clamp(0.1) === rules.zoomMin && zoom.clamp(9) === rules.zoomMax);
  ok("the module has no bounds of its own", !("MIN" in zoom) && !("MAX" in zoom) && !("STEP" in zoom) && !("DEFAULT" in zoom));
}

{
  check("one step out", zoom.step(1, 1), 1.1);
  check("one step in", zoom.step(1, -1), 0.9);
  check("never on a float's raw answer", zoom.step(0.7, 1), 0.8);
  check("stepping in from the floor stays at the floor", zoom.step(rules.zoomMin, -1), rules.zoomMin);
  check("and out from the ceiling at the ceiling", zoom.step(rules.zoomMax, 1), rules.zoomMax);
}

{
  const tenths = (z) => Math.abs(Math.round(z * 10) - z * 10) < 1e-9;
  let up = rules.zoomMin;
  const out = [];
  for (let i = 0; i < 40; i++) {
    up = zoom.step(up, 1);
    if (!tenths(up)) out.push(up);
  }
  check("stepping from floor to ceiling never leaves a tenth", out, []);
  check("and arrives at the ceiling", up, rules.zoomMax);
}

// ---------------------------------------------------------------- as a person reads it

{
  check("a zoom prints as a percentage", zoom.percent(1), "100%");
  check("including a stepped one", zoom.percent(zoom.step(1, 1)), "110%");
  check("and it is clamped like everything else", zoom.percent(9), "200%");
}

// ---------------------------------------------------------------- the keys

{
  // Three keys, and the minus one is the reason `readable` had to learn that its
  // separator is also a key.
  check("bigger", DEFAULT_KEYS.zoomIn, "Mod-=");
  check("smaller", DEFAULT_KEYS.zoomOut, "Mod--");
  check("back to 100%", DEFAULT_KEYS.zoomReset, "Mod-0");
  check("and the minus key prints as the minus key", readable(DEFAULT_KEYS.zoomOut), "Ctrl+-");
  notOk(
    "not as a plus, which is what splitting on the separator gave",
    readable(DEFAULT_KEYS.zoomOut).endsWith("++"),
  );
  check("the plus side is unharmed", readable(DEFAULT_KEYS.zoomIn), "Ctrl+=");
}

}
