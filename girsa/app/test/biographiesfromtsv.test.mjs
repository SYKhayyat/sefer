// The biography table builder writes the shape `girsa_corpus::biography`
// reads, and refuses the rows that loader would refuse rather than writing a
// file it cannot use.
//
// `tools/build-biographies.mjs` is a node script with no Rust in it. This
// checks the half that is easy to get wrong while both ends look right: losing
// the provenance, writing a duplicate under two spellings, or turning a
// missing cell into an empty biography.

import { check, ok } from "./harness.mjs";
import { existsSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import {
  convertBiographies,
  FILE,
  normalizeName,
} from "../../tools/build-biographies.mjs";

const FIXTURE = fileURLToPath(
  new URL("../../tools/fixtures/biographies-people.tsv", import.meta.url),
);

const isRefused = (fn) => {
  try {
    fn();
    return false;
  } catch {
    return true;
  }
};

export function run() {
  ok("the biography fixture is in the tree", existsSync(FIXTURE));
  ok("the written file has the loader's name", FILE === "biographies.json");

  const tsv = readFileSync(FIXTURE, "utf8");
  const { file, report } = convertBiographies(tsv, {
    version: "2026-12-23",
    source: "importer test fixture",
  });

  check("the fixture's two rows are written", file.people.length, 2);
  check("the report counts the rows it read", report.people, 2);
  check("the file carries its edition", file.version, "2026-12-23");
  check("the file carries the collection it was given", file.source, "importer test fixture");
  check(
    "a row with no source of its own inherits the file's",
    file.people[0],
    {
      name: "Example Person",
      text: "An invented entry used only to check the importer; it is not a fact about anyone.",
    },
  );
  check(
    "a row's own source is kept instead of the file's",
    file.people[1].source,
    "another collection",
  );
  check(
    "the fixture's words are copied, not reworded",
    file.people.some((person) => person.text.startsWith("Another invented entry")),
    true,
  );

  check(
    "a name folds gershayim and final letters the way the register does",
    normalizeName("רמב״ם") === normalizeName("רמב\"ם") &&
      normalizeName("ציון") === normalizeName("ציונ"),
    true,
  );

  check(
    "two spellings of one name are refused rather than one picked",
    isRefused(() =>
      convertBiographies(
        'רש"י\tone life\tsource A\nרש״י\tanother life\tsource B\n',
        { version: "1" },
      ),
    ),
    true,
  );
  check(
    "a row with no name is refused",
    isRefused(() => convertBiographies("\twords\tsource\n", { version: "1" })),
    true,
  );
  check(
    "a row with no words is refused",
    isRefused(() => convertBiographies("Someone\t  \tsource\n", { version: "1" })),
    true,
  );
  check(
    "a row with no source and no collection is refused",
    isRefused(() => convertBiographies("Someone\twords\n", { version: "1" })),
    true,
  );
  check(
    "a file with no edition is refused",
    isRefused(() => convertBiographies("Someone\twords\tsource\n", {})),
    true,
  );
  check(
    "a table with no rows is refused",
    isRefused(() => convertBiographies("# only a comment\n", { version: "1", source: "x" })),
    true,
  );
  check(
    "a fourth column is refused rather than folded into the text",
    isRefused(() =>
      convertBiographies("Someone\twords\tsource\textra\n", { version: "1" }),
    ),
    true,
  );
  check(
    "a UTF-8 BOM and CRLF line endings do not become part of a name",
    (() => {
      const { file: crlf } = convertBiographies(
        "\uFEFFname\ttext\tsource\r\nSomeone\twords\tsource\r\n",
        { version: "1" },
      );
      return crlf.people.length === 1 && crlf.people[0].name === "Someone";
    })(),
    true,
  );
}
