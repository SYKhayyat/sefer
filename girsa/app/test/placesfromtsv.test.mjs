// The places table builder writes the shape `girsa_corpus::places` reads, and
// refuses the rows that loader would refuse rather than writing a file it
// cannot use.
//
// `tools/build-places.mjs` is a node script with no Rust in it. This checks the
// half that is easy to get wrong while both ends look right: losing the
// provenance, writing one coordinate without the other, plotting a latitude off
// the earth, or picking one of two places claimed for one name.

import { check, ok } from "./harness.mjs";
import { existsSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { convertPlaces, FILE } from "../../tools/build-places.mjs";

const FIXTURE = fileURLToPath(new URL("../../tools/fixtures/places-people.tsv", import.meta.url));

const isRefused = (fn) => {
  try {
    fn();
    return false;
  } catch {
    return true;
  }
};

export function run() {
  ok("the places fixture is in the tree", existsSync(FIXTURE));
  ok("the written file has the loader's name", FILE === "places.json");

  const tsv = readFileSync(FIXTURE, "utf8");
  const { file, report } = convertPlaces(tsv, {
    version: "2026-12-27",
    source: "importer test fixture",
  });

  check("the fixture's two rows are written", file.people.length, 2);
  check("the report counts the rows it read", report.people, 2);
  check("the file carries its edition", file.version, "2026-12-27");
  check("the file carries the registry it was given", file.source, "importer test fixture");
  check(
    "a row with no source of its own carries none, so the file's stands",
    file.people[0].source,
    undefined,
  );
  check(
    "coordinates are optional beside a place, and are kept when given",
    file.people[0],
    { name: "Example Person", place: "Exampleville", latitude: 12.5, longitude: -34.25 },
  );
  check(
    "a row with no coordinates still says where the person was",
    file.people[1],
    { name: "Another Example", place: "Nowhere", source: "another registry" },
  );
  check("the report counts the rows it could plot", report.withCoordinates, 1);

  check(
    "a row's own source is kept instead of the file's",
    convertPlaces("Someone\tSomewhere\t\t\tits own registry\n", { version: "1" }).file.people[0]
      .source,
    "its own registry",
  );

  check(
    "one coordinate without the other is refused rather than half-plotted",
    isRefused(() =>
      convertPlaces("Someone\tSomewhere\t10.0\t\tregistry\n", { version: "1" }),
    ),
    true,
  );
  check(
    "a latitude off the earth is refused rather than clamped",
    isRefused(() =>
      convertPlaces("Someone\tSomewhere\t91.0\t0.0\tregistry\n", { version: "1" }),
    ),
    true,
  );
  check(
    "a longitude off the earth is refused rather than clamped",
    isRefused(() =>
      convertPlaces("Someone\tSomewhere\t0.0\t181.0\tregistry\n", { version: "1" }),
    ),
    true,
  );
  check(
    "a coordinate that is not a number is refused",
    isRefused(() =>
      convertPlaces("Someone\tSomewhere\tnorth\tsouth\tregistry\n", { version: "1" }),
    ),
    true,
  );
  check(
    "a row with no name is refused",
    isRefused(() => convertPlaces("\tSomewhere\t\t\tregistry\n", { version: "1" })),
    true,
  );
  check(
    "a row with no place is refused",
    isRefused(() => convertPlaces("Someone\t\t\t\tregistry\n", { version: "1" })),
    true,
  );
  check(
    "a row with no source and no registry is refused",
    isRefused(() => convertPlaces("Someone\tSomewhere\t\t\t\n", { version: "1" })),
    true,
  );
  check(
    "a file with no edition is refused",
    isRefused(() => convertPlaces("Someone\tSomewhere\t\t\tregistry\n", {})),
    true,
  );
  check(
    "a table with no rows is refused",
    isRefused(() => convertPlaces("# only a comment\n", { version: "1", source: "x" })),
    true,
  );
  check(
    "two spellings of one name are refused rather than one picked",
    isRefused(() =>
      convertPlaces(
        'אב״ג\tOne\t\t\tregistry A\nאב"ג\tTwo\t\t\tregistry B\n',
        { version: "1" },
      ),
    ),
    true,
  );
  check(
    "and the refusal names both places so the two lines can be found",
    (() => {
      try {
        convertPlaces('אב״ג\tOne\t\t\tregistry A\nאב"ג\tTwo\t\t\tregistry B\n', { version: "1" });
        return false;
      } catch (error) {
        return error.message.includes("One") && error.message.includes("Two");
      }
    })(),
    true,
  );
  check(
    "a name one letter away is another person and is not merged",
    (() => {
      const { file: two } = convertPlaces(
        'אב״ג\tOne\t\t\tregistry\nאב״ד\tTwo\t\t\tregistry\n',
        { version: "1" },
      );
      return two.people.length === 2;
    })(),
    true,
  );
  check(
    "a UTF-8 BOM and CRLF line endings do not become part of a name",
    (() => {
      const { file: crlf } = convertPlaces(
        "\uFEFFname\tplace\tlatitude\tlongitude\tsource\r\nSomeone\tSomewhere\t\t\tregistry\r\n",
        { version: "1" },
      );
      return crlf.people.length === 1 && crlf.people[0].name === "Someone";
    })(),
    true,
  );
}
