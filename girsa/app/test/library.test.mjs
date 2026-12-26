// What the settings panel says about a shelf between two libraries (#21).
//
// The reading of the markers and the between-or-not decision are tested in
// `girsa-app` (`library.rs`); what is checked here is the sentence the window
// puts on each step — the begun step is the one that did not finish, and a
// shelf that is not between anything says nothing at all.

import { check } from "./harness.mjs";
import { libraryStandingLines } from "../.tmp-test/settingsview.mjs";
import { say, speakInterface } from "../.tmp-test/say.mjs";

const began = (library) => ({ at: "2026-12-23T00:00:00.000Z", library, content: null });

export async function run() {
  speakInterface("english");
  check(
    "a shelf that is not between anything has nothing to say",
    libraryStandingLines({ between: false, steps: [] }),
    [],
  );

  const steps = [
    { step: "import", done: began("sha256 a"), begun: null },
    { step: "links", done: began("sha256 a"), begun: began("sha256 a") },
    { step: "types", done: null, begun: null },
  ];
  check("a shelf between two libraries says so, and names each step", libraryStandingLines({ between: true, steps }), [
    say("libraryBetween"),
    "import: done",
    "links: began and did not finish",
    "link caches: not started",
  ]);

  // A step id this window has no name for is still reported, as itself — a step
  // added to the shelf build must not vanish from the sentence.
  check(
    "an unknown step is named by its id",
    libraryStandingLines({
      between: true,
      steps: [{ step: "something-new", done: null, begun: began("sha256 a") }],
    })[1],
    "something-new: began and did not finish",
  );

  speakInterface("hebrew");
  const he = libraryStandingLines({ between: true, steps });
  check("the headline is Hebrew too", he[0], say("libraryBetween"));
  check("the Hebrew lines are not the English ones", he[2] !== "links: began and did not finish", true);
  speakInterface("hebrew");
}
