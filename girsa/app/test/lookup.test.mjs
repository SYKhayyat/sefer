// G8: a highlight becomes a dictionary lookup, and nothing becomes nothing.
//
// The page's menu carries the two lookups only when there is a word to look
// up. That decision is a plain function, so it can be checked without a
// webview.

import { check, ok, notOk } from "./harness.mjs";
import { lookupRequest } from "../.tmp-test/lookup.mjs";

export function run() {
  check(
    "the highlighted word is trimmed for the lookup",
    lookupRequest("aramaic", "  קק\"ק \n"),
    { kind: "aramaic", word: "קק\"ק" },
  );
  check(
    "the acronym lookup names its own dictionary",
    lookupRequest("acronyms", "חת״ך"),
    { kind: "acronyms", word: "חת״ך" },
  );
  notOk("no highlight offers no lookup", lookupRequest("aramaic", ""));
  notOk("whitespace alone offers no lookup", lookupRequest("acronyms", "   \n"));
  notOk("a missing selection offers no lookup", lookupRequest("acronyms", null));
  ok("a selection offers a lookup", lookupRequest("aramaic", "אמה") !== null);
}
