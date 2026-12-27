#!/usr/bin/env node
// Turn a sourced table of people and places into the file the shelf's places
// lookup reads (#46).
//
//     node tools/build-places.mjs <people.tsv> <places.json> \
//         --version <edition> [--source <registry>]
//
// The input is a tab-separated table, one person to a line:
//
//     name<TAB>place<TAB>latitude<TAB>longitude<TAB>source
//
// `latitude` and `longitude` may both be empty: the timeline is always the
// available surface and a map can plot only what a file states as coordinates.
// One coordinate without the other is refused rather than half-plotted, and a
// coordinate outside the earth is refused rather than clamped. `source` may be
// left out on a line when `--source` names the registry for the whole file; a
// line's own source wins over the file's, the way `girsa_corpus::places` reads
// them.
//
// Blank lines and lines beginning with `#` are ignored, as is a first line that
// is the column names (`name`, `place`, …). Nothing is worked out here — a
// place the table does not state is not guessed from a name — and two lines
// that name the same person under the register's normalizer are refused rather
// than one picked, because two places under one name is a question for an
// editor. So are a line with no name, a line with no place, and a line with no
// source of its own in a file with no `--source`.

/* eslint-disable no-console */

import { mkdirSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { normalizeName } from "./build-biographies.mjs";

/** The file's name under the corpus root. */
export const FILE = "places.json";

const USAGE = `usage: node tools/build-places.mjs <people.tsv> <places.json> [options]

  Reads a tab-separated table of name, place, optional coordinates and optional
  per-row source, and writes the versioned, sourced places.json the shelf's
  places lookup reads.

  --version <label>  the edition written into the file (required)
  --source <name>    where the places came from, for rows that give none
  --dry-run          report what would be written and write nothing
  --help             this page

Columns: name<TAB>place<TAB>latitude<TAB>longitude<TAB>source
  latitude and longitude are both empty or both numbers; source optional with
  --source`;

/** One field as written, without surrounding spaces. */
const stated = (value) => (value ?? "").trim();

function parseArgs(argv) {
  const words = [];
  let version = null;
  let source = null;
  let dryRun = false;
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === "--help" || arg === "-h") return { help: true };
    if (arg === "--dry-run") dryRun = true;
    else if (arg === "--version") {
      i += 1;
      if (i >= argv.length) throw new Error("--version needs a label");
      version = argv[i];
    } else if (arg === "--source") {
      i += 1;
      if (i >= argv.length) throw new Error("--source needs a name");
      source = argv[i];
    } else if (arg.startsWith("--")) throw new Error(`unknown option: ${arg}`);
    else words.push(arg);
  }
  if (words.length !== 2) throw new Error("name the TSV to read and the JSON file to write");
  return { input: words[0], out: words[1], version, source, dryRun };
}

const HEADER = new Set([
  "name\tplace\tlatitude\tlongitude\tsource",
  "name\tplace\tlatitude\tlongitude",
  "name\tplace\tlat\tlon\tsource",
  "name\tplace\tlat\tlon",
]);

/** A coordinate as a number, or a refusal: an empty cell is not one. */
function degrees(cell, what, where, low, high) {
  const said = String(cell).trim();
  if (said === "") return null;
  if (!/^[-+]?(?:\d+\.?\d*|\.\d+)$/u.test(said)) {
    throw new Error(`line ${where}: ${what} "${said}" is not a number`);
  }
  const value = Number(said);
  if (!(value >= low && value <= high)) {
    throw new Error(`line ${where}: ${what} ${said} is not on the map`);
  }
  return value;
}

/**
 * Convert the TSV text into the object written to `places.json`.
 *
 * Returns the document and a small report. Throws on the first line that
 * cannot be answered from honestly, naming the line so an editor can fix it.
 */
export function convertPlaces(tsv, { version, source } = {}) {
  const edition = stated(version);
  if (!edition) throw new Error("a version is required: the lookup refuses a file with no edition");
  const fileSource = stated(source) || null;

  const rows = [];
  const seen = new Map();
  const lines = tsv.replace(/^\uFEFF/u, "").split(/\r?\n/u);
  let first = true;
  for (let i = 0; i < lines.length; i += 1) {
    const raw = lines[i];
    const line = raw.trim();
    if (line === "" || line.startsWith("#")) continue;
    if (first && HEADER.has(raw.replace(/\r$/u, ""))) {
      first = false;
      continue;
    }
    first = false;
    const where = i + 1;
    const cells = raw.split("\t");
    if (cells.length < 2 || cells.length > 5) {
      throw new Error(
        `line ${where}: expected name<TAB>place[<TAB>latitude<TAB>longitude[<TAB>source]], found ${cells.length} columns`,
      );
    }
    const name = stated(cells[0]);
    const place = stated(cells[1]);
    const latitudeCell = cells.length > 2 ? cells[2] : "";
    const longitudeCell = cells.length > 3 ? cells[3] : "";
    const ownSource = stated(cells[4]);
    if (!name) throw new Error(`line ${where}: no name`);
    if (!place) throw new Error(`line ${where}: ${name} has no place`);
    const key = normalizeName(name);
    if (!key) throw new Error(`line ${where}: ${name} has no letters the register can join on`);
    const earlier = seen.get(key);
    if (earlier !== undefined) {
      throw new Error(
        `line ${where}: ${name} at ${place} is the same name as line ${earlier.where} ` +
          `(${earlier.name} at ${earlier.place}), and nothing here chooses between two places`,
      );
    }
    if ((stated(latitudeCell) === "") !== (stated(longitudeCell) === "")) {
      throw new Error(`line ${where}: ${name} gives one coordinate and not the other`);
    }
    const latitude = degrees(latitudeCell, "latitude", where, -90, 90);
    const longitude = degrees(longitudeCell, "longitude", where, -180, 180);
    if (!ownSource && !fileSource) {
      throw new Error(`line ${where}: ${name} has no source and no --source names the file's registry`);
    }
    seen.set(key, { where, name, place });
    rows.push({
      name,
      place,
      ...(latitude === null ? {} : { latitude, longitude }),
      ...(ownSource ? { source: ownSource } : {}),
    });
  }
  if (rows.length === 0) throw new Error("the table has no rows");

  return {
    file: {
      version: edition,
      ...(fileSource ? { source: fileSource } : {}),
      people: rows,
    },
    report: {
      lines: lines.length,
      people: rows.length,
      withCoordinates: rows.filter((row) => row.latitude !== undefined).length,
      sourcedPerRow: rows.filter((row) => row.source !== undefined).length,
    },
  };
}

function main(argv) {
  let args;
  try {
    args = parseArgs(argv);
  } catch (error) {
    console.error(`${error.message}\n\n${USAGE}`);
    return 2;
  }
  if (args.help) {
    console.log(USAGE);
    return 0;
  }
  try {
    const tsv = readFileSync(args.input, "utf8");
    const { file, report } = convertPlaces(tsv, { version: args.version, source: args.source });
    if (!args.dryRun) {
      mkdirSync(path.dirname(path.resolve(args.out)), { recursive: true });
      writeFileSync(args.out, `${JSON.stringify(file, null, 2)}\n`, "utf8");
    }
    console.log(
      `read ${report.people} people from ${args.input}; wrote ${FILE}` +
        `${args.dryRun ? " (dry run, nothing written)" : ` to ${args.out}`}`,
    );
    console.log(
      `version: ${file.version}; source: ${file.source ?? `${report.sourcedPerRow} per-row sources`}; ` +
        `${report.withCoordinates} with coordinates`,
    );
    return 0;
  } catch (error) {
    console.error(`build-places: ${error.message}`);
    return 1;
  }
}

const here = fileURLToPath(import.meta.url);
/** Whether this file is the script node was asked to run, whatever spelling of its path it was given. */
function invokedDirectly() {
  if (typeof process.argv[1] !== "string") return false;
  const real = (p) => {
    try {
      return realpathSync.native(p);
    } catch {
      return path.resolve(p);
    }
  };
  const a = real(process.argv[1]);
  const b = real(here);
  return process.platform === "win32" ? a.toLowerCase() === b.toLowerCase() : a === b;
}
if (invokedDirectly()) {
  process.exitCode = main(process.argv.slice(2));
}
