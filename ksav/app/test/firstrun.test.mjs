// First run and empty states: no stored settings, corrupt or old ones, an
// empty document, a missing engine, offline.
//
// Every test here is a state a writer is actually in on the day they install
// the application, or on the day a browser hands back something they did not
// write.

import { check, ok, resetStorage } from "./harness.mjs";
import * as docs from "../.tmp-test/docs.mjs";
import * as settings from "../.tmp-test/settings.mjs";
import * as starter from "../.tmp-test/starter.mjs";

export async function run() {
  // ------------------------------------------------- a corrupted index cache
  //
  // `ksav.library` is a cache in localStorage, and the documents are the truth
  // in IndexedDB. A hand-edited, truncated or old-shaped value used to throw
  // `readJson(...).filter is not a function` straight out of `docs.init`, which
  // boot reads as the store being unavailable — persistence and snapshots off
  // for the whole session, with the writer's seforim still in the store and
  // invisible in the library.
  for (const bad of ['{"not":"an array"}', '"a string"', "42", "null"]) {
    await resetStorage();
    const kept = await docs.createDoc("Sefer", "תוכן");
    localStorage.setItem("ksav.library", bad);
    localStorage.removeItem("ksav.currentDoc");
    let opened = null;
    let threw = null;
    try {
      opened = await docs.init("s", "Untitled");
    } catch (e) {
      threw = e;
    }
    check(`a corrupted index cache (${bad}) does not throw out of init`, threw, null);
    ok(
      `…and the library is rebuilt from the store (${bad})`,
      docs.library().some((e) => e.id === kept.id),
    );
    check(`…and the writer's document is reopened (${bad})`, opened && opened.id, kept.id);
  }
  // ------------------------------------- the welcome document is not a sefer
  //
  // The document docs.init opens on a first run is the welcome text itself, not
  // an empty one. The welcome overlay's two actions therefore each created a
  // second document and left the welcome sefer saved in the library: start
  // blank produced a blank document beside a copy of the welcome page, and a
  // template produced the template beside it. They now treat the untouched
  // starter as the document they are starting in.
  {
    check("the shipped starter is recognised as untouched", starter.isUntouchedStarter(starter.starterDoc()), true);
    check("a blank document is not the starter", starter.isUntouchedStarter(""), false);
    check(
      "one typed character makes it the writer's own",
      starter.isUntouchedStarter(starter.starterDoc() + "x"),
      false,
    );
  }
}
