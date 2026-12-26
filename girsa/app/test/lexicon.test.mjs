import { check } from "./harness.mjs";
import { lexiconSaid } from "../.tmp-test/lexicon.mjs";
import { fillIn, sayIn, speakInterface } from "../.tmp-test/say.mjs";

export function run() {
  speakInterface("en");

  check("no file is its own sentence, not an empty word", lexiconSaid({ state: "no_file" }), {
    said: sayIn("dictionaryNoFile", "en"),
    entries: [],
  });

  check(
    "a refused file says why it was refused",
    lexiconSaid({ state: "unread", why: "not the shape this reads" }),
    {
      said: fillIn("dictionaryUnread", "en", { why: "not the shape this reads" }),
      entries: [],
    },
  );

  check(
    "a word the file does not hold is not silence about the shelf",
    lexiconSaid({ state: "silent", version: "ed-1", entries: 7, headwords: 3 }),
    {
      said: fillIn("dictionarySilent", "en", { version: "ed-1", entries: 7, headwords: 3 }),
      entries: [],
    },
  );

  const told = lexiconSaid({
    state: "told",
    version: "ed-1",
    entries: [
      { headword: "קקק", meaning: "an invented gloss", source: "a fixture", version: "ed-1" },
      {
        headword: "קקק",
        meaning: "a second invented sense",
        source: "another fixture",
        version: "ed-1",
      },
    ],
  });
  check("every sense is kept, in file order, with its source", told.entries, [
    { headword: "קקק", meaning: "an invented gloss", source: "a fixture" },
    { headword: "קקק", meaning: "a second invented sense", source: "another fixture" },
  ]);
  check(
    "the told count is the file's doses and the edition is named",
    told.said,
    fillIn("dictionaryTold", "en", { count: 2, version: "ed-1" }),
  );
}
