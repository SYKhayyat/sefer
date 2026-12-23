// The Aramaic dictionary builder reads BDB's Aramaic parts and nothing else.
//
// `tools/build-aramaic-dictionary.mjs` is a node script with no Rust in it, and
// the file it writes is read by `girsa_corpus::dictionary::aramaic`. This checks
// the half that is easy to get wrong while both ends look right: taking the
// Hebrew parts too (`אֵב` is "freshness" there and "fruit" in the Aramaic part),
// keeping the `<status>` marker as if it were a gloss, losing the second
// headword of an alternate form, or writing a row whose source is empty.

import { check, ok } from "./harness.mjs";
import { existsSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { convertBdb, DEFAULT_VERSION, SOURCE } from "../../tools/build-aramaic-dictionary.mjs";

const FIXTURE = fileURLToPath(new URL("../../tools/fixtures/bdb-aramaic.xml", import.meta.url));

function byHeadword(entries, headword) {
  return entries.filter((entry) => entry.headword === headword);
}

export function run() {
  ok("the BDB fixture is in the tree", existsSync(FIXTURE));
  const xml = readFileSync(FIXTURE, "utf8");
  const { file, report } = convertBdb(xml);

  check("one Aramaic part was read", report.aramaicParts, 1);
  check("all six Aramaic entries were read", report.entriesRead, 6);
  check("the root stub with no gloss is skipped and named", report.skipped, [
    { id: "xa.aa.aa", why: "nothing after the headword" },
  ]);
  check("six rows were written under six headwords", [report.entriesWritten, report.headwords], [6, 6]);
  check("the file carries the edition it was given", file.version, DEFAULT_VERSION);

  check(
    "each row carries all three provenance pieces",
    SOURCE.includes("Brown-Driver-Briggs (public domain)") &&
      SOURCE.includes("XML CC BY 4.0") &&
      SOURCE.includes("Open Scriptures Hebrew Bible Project"),
    true,
  );
  ok(
    "and no row drops it",
    file.entries.every((entry) => entry.source === SOURCE),
  );

  const fruit = byHeadword(file.entries, "אֵב");
  check("the Aramaic אֵב is one row, not a merge with the Hebrew part", fruit.length, 1);
  check("its meaning is the Aramaic gloss", fruit[0]?.meaning, "n.m. fruit");
  ok(
    "and the Hebrew part's freshness gloss was not read",
    file.entries.every((entry) => !entry.meaning.includes("freshness")),
  );

  const senses = byHeadword(file.entries, "אֲבַד");
  check("the stem senses are kept as plain text", senses[0]?.meaning, "vb. perish Pe. they shall perish, pass away. Haph. destroy Hoph. be destroyed");
  ok("the status marker is not part of the meaning", !senses[0]?.meaning.includes("base"));
  ok("and the headword is not repeated in the meaning", !senses[0]?.meaning.includes("אֲבַד"));

  const fatherRows = file.entries.filter((entry) => entry.meaning === "n.m. father");
  check("both headword forms of a bracketed entry get a row each", fatherRows.length, 2);
  ok("and the two forms are spelled differently", fatherRows[0]?.headword !== fatherRows[1]?.headword);
  check("one of them is the short form", fatherRows.some((entry) => entry.headword === "אַב"), true);

  const crossReference = byHeadword(file.entries, "אָב");
  check("a cross-reference keeps its pointer as the meaning", crossReference[0]?.meaning, "v. אבה");
  check("and the pointed-to root is not taken for a second headword", byHeadword(file.entries, "אבה").length, 0);

  let refused = false;
  try {
    convertBdb("<lexicon><part xml:lang=\"heb\"><entry><w>א</w><def>x</def></entry></part></lexicon>");
  } catch (error) {
    refused = error.message.includes("no Aramaic part");
  }
  ok("an XML with no Aramaic part is refused rather than written empty", refused);
}
