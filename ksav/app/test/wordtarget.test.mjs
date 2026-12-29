// The document's word target (#159): what may be typed, and that it is kept.

import { check, installChrome } from "./harness.mjs";
import * as docs from "../.tmp-test/docs.mjs";
import { parseTarget } from "../.tmp-test/wordcount.mjs";

export async function run() {
  check("a number is a target", parseTarget("5000"), 5000);
  check("thousands separators are allowed", parseTarget(" 50,000 "), 50000);
  check("empty clears", parseTarget(""), null);
  check("zero clears", parseTarget("0"), null);
  check("words are refused", parseTarget("many"), undefined);
  check("negative is refused", parseTarget("-3"), undefined);
  check("a fraction is refused", parseTarget("1.5"), undefined);

  const chrome = installChrome({});
  try {
    await docs.init("start", "untitled");
    const doc = await docs.createDoc("t", "one two");
    await docs.rememberWordTarget(doc.id, 300);
    check("the target is stored with the document", (await docs.getDoc(doc.id)).wordTarget, 300);
    check("and the body is untouched", (await docs.getDoc(doc.id)).body, "one two");
    await docs.rememberWordTarget(doc.id, undefined);
    check("and can be cleared", (await docs.getDoc(doc.id)).wordTarget, undefined);
  } finally {
    chrome.restore();
  }
}
