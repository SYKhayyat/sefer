// A sefer's own page (A4–A5, I5) — the pieces the window adds to the facts
// Rust sends. The record, the credits, the counts and the note are tested in
// `girsa-app` and the shell adapter tests; this checks the labels are said in
// the window's language and a source made into a name.

import { readFileSync } from "node:fs";

import { check, ok } from "./harness.mjs";
import { SaveQueue, creditLabel, creditValue, placeSaid } from "../.tmp-test/bookview.mjs";
import { say, speakInterface } from "../.tmp-test/say.mjs";

/** Let every queued microtask run, and one turn of the event loop. */
const settled = () => new Promise((resolve) => setTimeout(resolve, 0));

export async function run() {
  speakInterface("hebrew");
  check("a source credit has a label", creditLabel("source"), say("bookCreditSource"));
  check("an edition credit has a label", creditLabel("edition"), say("bookCreditEdition"));
  check("a provenance credit has a label", creditLabel("provenance"), say("bookCreditProvenance"));
  check("a licence credit has a label", creditLabel("license"), say("bookCreditLicense"));
  check("an unknown credit is still labelled", creditLabel("something"), say("bookCreditOther"));

  check(
    "a Sefaria source is named, not spelled as its key",
    creditValue({ of: "source", value: "sefaria" }),
    say("fromSefaria"),
  );
  check(
    "an Otzaria source is named",
    creditValue({ of: "source", value: "otzaria" }),
    say("fromOtzaria"),
  );
  check(
    "the reader's own source is yours",
    creditValue({ of: "source", value: "mine" }),
    say("fromMine"),
  );
  check(
    "an edition is the record's own words",
    creditValue({ of: "edition", value: "Lemberg, 1893" }),
    "Lemberg, 1893",
  );
  check(
    "a licence is the record's own words",
    creditValue({ of: "license", value: "Public Domain" }),
    "Public Domain",
  );

  speakInterface("english");
  check("no place in the record is no row", placeSaid(null), null);
  check(
    "an author's place is said with where it came from",
    placeSaid({ place: "Troyes", source: "a registry", version: "1" }),
    "Troyes (source: a registry, 1)",
  );
  check("the labels switch language", creditLabel("source"), "Source");
  check("the source name switches too", creditValue({ of: "source", value: "sefaria" }), "Sefaria");
  check("an edition does not get translated", creditValue({ of: "edition", value: "Vilna" }), "Vilna");
  speakInterface("hebrew");

  // --- the pages-read pair keeps its left-to-right order in Hebrew ----------
  //
  // A bare `0 / 90` has no strong character to settle its direction; in the
  // right-to-left book drawer it was laid out `90 / 0`. The field value is
  // isolated as ltr for the numeric pair only, not for the Hebrew facts beside
  // it.
  const source = readFileSync(new URL("../src/bookview.ts", import.meta.url), "utf8");
  ok("the pages-read row asks for a left-to-right value", /row\(\s*say\("bookPagesRead"\),[\s\S]*?,\s*true,?\s*\)/.test(source));
  ok("and the row helper sets dir only when asked", /if \(ltr\) said\.setAttribute\("dir", "ltr"\);/.test(source));

  // --- a second edit while a save is in flight is queued, not dropped --------
  //
  // `BookView`'s three saves (font, look, note) shared one `saving` flag and
  // returned at it, so a reader who changed the font and then the paper while
  // the first save was in flight lost the paper without a word. The queue runs
  // one save at a time and keeps the latest value of each field.
  const queue = new SaveQueue();
  const ran = [];
  let release;
  const inFlight = new Promise((resolve) => {
    release = resolve;
  });
  queue.push("font:b", async () => {
    ran.push("font:1");
    await inFlight;
  });
  queue.push("font:b", async () => {
    ran.push("font:2");
  });
  queue.push("look:b", async () => {
    ran.push("look:1");
  });
  queue.push("font:b", async () => {
    ran.push("font:3");
  });
  check("one save runs and the edits wait their turn", ran, ["font:1"]);
  release();
  await settled();
  check(
    "the waiting edits run once the first finishes, latest per field only",
    ran,
    ["font:1", "font:3", "look:1"],
  );

  // Two fields, two seforim: a later edit does not overtake an earlier one from
  // another field, and a queued edit for another sefer still goes.
  const ordered = new SaveQueue();
  const order = [];
  let letGo;
  const held = new Promise((resolve) => {
    letGo = resolve;
  });
  ordered.push("note:a", async () => {
    order.push("note:a");
    await held;
  });
  ordered.push("note:b", async () => {
    order.push("note:b");
  });
  ordered.push("note:a", async () => {
    order.push("note:a2");
  });
  letGo();
  await settled();
  check("each field's latest edit is saved, in the order queued", order, ["note:a", "note:b", "note:a2"]);

  // A save that throws past its own handling does not strand the queue.
  const fails = new SaveQueue();
  const after = [];
  const previous = console.error;
  console.error = () => {};
  try {
    fails.push("bad", async () => {
      throw new Error("no");
    });
    fails.push("good", async () => {
      after.push("good");
    });
    await settled();
  } finally {
    console.error = previous;
  }
  check("an edit behind a failed save still runs", after, ["good"]);
}
