// The caret-visibility tracker answers "not in view" for a view with no DOM,
// which is what a unit test or a view not yet drawn hands it.

import { check } from "./harness.mjs";
import { caretInView, trackCaretInView } from "../.tmp-test/keepcaret.mjs";

export async function run() {
  check("a view with no DOM is not in view", caretInView({}), false);
  check("and tracking it does nothing", trackCaretInView({}), undefined);
}
