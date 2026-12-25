#!/usr/bin/env node
// Turn a sourced table of short biographies into the file the shelf's
// `biography` lookup reads (#52).
//
//     node tools/build-biographies.mjs <people.tsv> <biographies.json> \
//         --version <edition> [--source <collection>]
//
// The input is a tab-separated table, one person to a line:
//
//     name<TAB>text<TAB>source
//
// `source` may be left out on a line when `--source` names the collection for
// the whole file; a line's own source wins over the file's, the way
// `girsa_corpus::biography` reads them. Blank lines and lines beginning with
// `#` are ignored, as is a first line that is the column names (`name`, `text`
// or `bios`, `source`). Text must stay on one line, because the reader is a
// short biography and a broken line would be a different shape silently.
//
// `--version` is required: the lookup refuses a file that does not say which
// edition its words came from. No biography is invented, reworded or corrected
// here — the table's words are copied as written, with the source beside them.
// Two lines that name the same person under the register's normalizer are
// refused rather than one picked, because two lives under one name is a
// question for an editor. So are a line with no name, a line with no words,
// and a line with no source of its own in a file with no `--source`.

/* eslint-disable no-console */

import { mkdirSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

/** The file's name under the corpus root. */
export const FILE = "biographies.json";

const USAGE = `usage: node tools/build-biographies.mjs <people.tsv> <biographies.json> [options]

  Reads a tab-separated table of name, text and optional per-row source, and
  writes the versioned, sourced biographies.json the shelf's biography lookup
  reads.

  --version <label>  the edition written into the file (required)
  --source <name>    where the words came from, for rows that give none
  --dry-run          report what would be written and write nothing
  --help             this page

Columns: name<TAB>text<TAB>source   (source optional with --source)`;

const MARK_BLOCK_LOW = 0x0591;
const MARK_BLOCK_HIGH = 0x05c7;
const WORD_BREAKING = new Set([0x05be, 0x05c0, 0x05c3, 0x05c6]);
const BIDI = new Set([0x061c, 0x200e, 0x200f, 0x202a, 0x202b, 0x202c, 0x202d, 0x202e, 0x2066, 0x2067, 0x2068, 0x2069]);
const GERESH = new Map([
  ["\u05f3", "'"],
  ["'", "'"],
  ["\u2018", "'"],
  ["\u2019", "'"],
]);
const GERSHAYIM = new Map([
  ["\u05f4", '"'],
  ['"', '"'],
  ["\u201c", '"'],
  ["\u201d", '"'],
]);
const PRESENTATION = new Map([
  [0xfb1d, 0x05d9], [0xfb20, 0x05e2], [0xfb21, 0x05d0], [0xfb22, 0x05d3],
  [0xfb23, 0x05d4], [0xfb24, 0x05db], [0xfb25, 0x05dc], [0xfb26, 0x05dd],
  [0xfb27, 0x05e8], [0xfb28, 0x05ea], [0xfb2a, 0x05e9], [0xfb2b, 0x05e9],
  [0xfb2c, 0x05e9], [0xfb2d, 0x05e9], [0xfb2e, 0x05d0], [0xfb2f, 0x05d0],
  [0xfb30, 0x05d0], [0xfb31, 0x05d1], [0xfb32, 0x05d2], [0xfb33, 0x05d3],
  [0xfb34, 0x05d4], [0xfb35, 0x05d5], [0xfb36, 0x05d6], [0xfb38, 0x05d8],
  [0xfb39, 0x05d9], [0xfb3a, 0x05da], [0xfb3b, 0x05db], [0xfb3c, 0x05dc],
  [0xfb3e, 0x05de], [0xfb40, 0x05e0], [0xfb41, 0x05e1], [0xfb43, 0x05e3],
  [0xfb44, 0x05e4], [0xfb46, 0x05e6], [0xfb47, 0x05e7], [0xfb48, 0x05e8],
  [0xfb49, 0x05e9], [0xfb4a, 0x05ea], [0xfb4b, 0x05d5], [0xfb4c, 0x05d1],
  [0xfb4d, 0x05db], [0xfb4e, 0x05e4],
]);
const FINAL = new Map([
  [0x05da, 0x05db], [0x05dd, 0x05de], [0x05df, 0x05e0],
  [0x05e3, 0x05e4], [0x05e5, 0x05e6],
]);

/** A code point's folded character, or null when it breaks the word. */
function folded(cp) {
  const c = String.fromCodePoint(cp);
  if (GERESH.has(c)) return "'";
  if (GERSHAYIM.has(c)) return '"';
  const base = PRESENTATION.get(cp) ?? cp;
  if (FINAL.has(base)) return String.fromCodePoint(FINAL.get(base));
  if (base >= 0x05d0 && base <= 0x05ea) return String.fromCodePoint(base);
  if ((base >= 0x30 && base <= 0x39) || (base >= 0x41 && base <= 0x5a) || (base >= 0x61 && base <= 0x7a)) {
    return String.fromCharCode(base).toLowerCase();
  }
  return null;
}

/**
 * The register's join key, as `girsa_hebrew::normalize` writes it: marks and
 * bidi controls vanish, maqaf and its siblings break words, final letters fold
 * to medial, geresh/gershayim fold to ASCII, ASCII letters lower-case and a run
 * of anything else becomes one space.
 */
export function normalizeName(name) {
  const out = [];
  let pendingSpace = false;
  for (const c of name) {
    const cp = c.codePointAt(0);
    if (cp === 0xfb1e || (cp >= MARK_BLOCK_LOW && cp <= MARK_BLOCK_HIGH && !WORD_BREAKING.has(cp))) {
      continue;
    }
    if (BIDI.has(cp)) continue;
    const foldedC = folded(cp);
    if (foldedC !== null) {
      if (pendingSpace && out.length > 0) out.push(" ");
      pendingSpace = false;
      out.push(foldedC);
    } else {
      pendingSpace = true;
    }
  }
  return out.join("");
}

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

const HEADER = new Set(["name\tbios\tsource", "name\tbios", "name\ttext\tsource", "name\ttext"]);

/**
 * Convert the TSV text into the object written to `biographies.json`.
 *
 * Returns the document and a small report. Throws on the first line that
 * cannot be answered from honestly, naming the line so an editor can fix it.
 */
export function convertBiographies(tsv, { version, source } = {}) {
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
    if (cells.length < 2 || cells.length > 3) {
      throw new Error(`line ${where}: expected name<TAB>text[<TAB>source], found ${cells.length} columns`);
    }
    const name = stated(cells[0]);
    const text = stated(cells[1]);
    const ownSource = stated(cells[2]);
    if (!name) throw new Error(`line ${where}: no name`);
    if (!text) throw new Error(`line ${where}: ${name} has no words`);
    const key = normalizeName(name);
    if (!key) throw new Error(`line ${where}: ${name} has no letters the register can join on`);
    const earlier = seen.get(key);
    if (earlier !== undefined) {
      throw new Error(
        `line ${where}: ${name} is the same name as line ${earlier}, and nothing here chooses between two lives`,
      );
    }
    if (!ownSource && !fileSource) {
      throw new Error(`line ${where}: ${name} has no source and no --source names the file's collection`);
    }
    seen.set(key, where);
    rows.push({ name, text, ...(ownSource ? { source: ownSource } : {}) });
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
    const { file, report } = convertBiographies(tsv, { version: args.version, source: args.source });
    if (!args.dryRun) {
      mkdirSync(path.dirname(path.resolve(args.out)), { recursive: true });
      writeFileSync(args.out, `${JSON.stringify(file, null, 2)}\n`, "utf8");
    }
    console.log(
      `read ${report.people} people from ${args.input}; wrote ${FILE}` +
        `${args.dryRun ? " (dry run, nothing written)" : ` to ${args.out}`}`,
    );
    console.log(
      `version: ${file.version}; source: ${file.source ?? `${report.sourcedPerRow} per-row sources`}`,
    );
    return 0;
  } catch (error) {
    console.error(`build-biographies: ${error.message}`);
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
