#!/usr/bin/env node
// Turn the Aramaic half of OpenScriptures' Brown-Driver-Briggs XML into the
// dictionary file the shelf's `aramaic` lookup reads.
//
//     node tools/build-aramaic-dictionary.mjs <BrownDriverBriggs.xml> <aramaic.json>
//     node tools/build-aramaic-dictionary.mjs BrownDriverBriggs.xml corpus/aramaic.json \
//         --version bdb-openscriptures
//
// The source is the OpenScriptures Hebrew Bible Project's `BrownDriverBriggs.xml`:
// Brown-Driver-Briggs itself is public domain, the XML is CC BY 4.0, and every
// row this writes says so in its own `source`. The XML is read as data and
// nothing else — no DTD, no external entity, no markup is executed.
//
// # Only the Aramaic parts
//
// BDB keeps its Hebrew entries under `<part xml:lang="heb">` and its Aramaic
// entries under `<part xml:lang="arc">`. Only the latter are read: the same
// spelling can be a different word in each language (`אֵב` is "freshness" in
// the Hebrew part and "fruit" in the Aramaic one), and a dictionary that mixed
// them would answer with the other language's gloss.
//
// # What a row is
//
// `girsa_corpus::dictionary::aramaic` reads:
//
//     {"version": "…", "source": "…", "entries": [
//       {"headword": "…", "meaning": "…", "source": "…"}
//     ]}
//
// Headwords are the `<w>` forms at the head of the entry — BDB writes more than
// one when a word has alternate forms (`[אַב, אַבָּא]`), and each form is
// written as its own row so both find the gloss under the lookup's normalizer.
// The meaning is the rest of the entry as plain text (its part of speech,
// definitions, stems and senses), with the headword and the `<status>` marker
// left out. An entry that says nothing after its headword — a bare root stub
// with only `<status>new</status>` — is skipped and counted in the report,
// because the loader refuses an empty meaning rather than hiding it.
//
// Nothing else is added and nothing is guessed: no gloss is invented, no
// spelling is corrected, and no entry from the Hebrew parts is borrowed.

/* eslint-disable no-console */

import { mkdirSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

/** The file's name under the corpus root. */
export const FILE = "aramaic.json";

/** What every row says about where it came from. */
export const SOURCE =
  "Brown-Driver-Briggs (public domain); XML CC BY 4.0; Open Scriptures Hebrew Bible Project";

/** The edition written when the caller names none. */
export const DEFAULT_VERSION = "bdb-openscriptures";

const USAGE = `usage: node tools/build-aramaic-dictionary.mjs <BrownDriverBriggs.xml> <aramaic.json> [options]

  Reads the Aramaic entries of OpenScriptures' Brown-Driver-Briggs XML and
  writes the versioned, sourced dictionary file the shelf's aramaic lookup
  reads.

  --version <label>  the edition written into the file (default: ${DEFAULT_VERSION})
  --dry-run          report what would be written and write nothing
  --help             this page`;

const ENTITIES = new Map([
  ["amp", "&"],
  ["lt", "<"],
  ["gt", ">"],
  ["quot", '"'],
  ["apos", "'"],
]);

/** Decode the five XML entities and numeric character references. */
function unescapeXml(text) {
  return text.replace(/&(#x[0-9a-fA-F]+|#\d+|[A-Za-z]+);/gu, (whole, code) => {
    if (code.startsWith("#")) {
      const hex = code[1] === "x" || code[1] === "X";
      const number = Number.parseInt(hex ? code.slice(2) : code.slice(1), hex ? 16 : 10);
      return Number.isFinite(number) ? String.fromCodePoint(number) : whole;
    }
    return ENTITIES.has(code) ? ENTITIES.get(code) : whole;
  });
}

const ATTRIBUTE = /([A-Za-z_][\w:.-]*)\s*=\s*(?:"([^"]*)"|'([^']*)')/gu;

function parseAttributes(text) {
  const attrs = Object.create(null);
  ATTRIBUTE.lastIndex = 0;
  let match;
  while ((match = ATTRIBUTE.exec(text)) !== null) {
    attrs[match[1]] = unescapeXml(match[2] ?? match[3] ?? "");
  }
  return attrs;
}

// Comments, declarations, CDATA, tags and text. Every branch is one of those
// five; a `<` that is not any of them stays text only in malformed input, and
// the parser leaves it in the tree rather than guessing at markup.
const TOKEN =
  /<!--[\s\S]*?-->|<\?[\s\S]*?\?>|<!\[CDATA\[([\s\S]*?)\]\]>|<!DOCTYPE[^>]*>|<(\/?)([A-Za-z_][\w:.-]*)((?:\s+[\w:.-]+\s*=\s*(?:"[^"]*"|'[^']*'))*)\s*(\/?)>|([^<]+)/gu;

/**
 * A small XML reader for this file: elements, attributes, text and entities.
 * It does not resolve schemas, external entities or anything else that would
 * execute rather than read.
 */
function parseXml(xml) {
  const root = { name: "#document", attrs: Object.create(null), children: [] };
  const stack = [root];
  const pushText = (text) => {
    if (!text) return;
    const parent = stack[stack.length - 1];
    const last = parent.children.length - 1;
    if (last >= 0 && typeof parent.children[last] === "string") {
      parent.children[last] += text;
    } else {
      parent.children.push(text);
    }
  };
  TOKEN.lastIndex = 0;
  let match;
  while ((match = TOKEN.exec(xml)) !== null) {
    const whole = match[0];
    if (whole.startsWith("<!--") || whole.startsWith("<?") || whole.startsWith("<!DOCTYPE")) {
      continue;
    }
    if (whole.startsWith("<![CDATA[")) {
      pushText(match[1] ?? "");
      continue;
    }
    if (match[3] !== undefined) {
      const name = match[3];
      if (match[2] === "/") {
        for (let i = stack.length - 1; i > 0; i -= 1) {
          if (stack[i].name === name) {
            stack.length = i;
            break;
          }
        }
      } else {
        const node = { name, attrs: parseAttributes(match[4] ?? ""), children: [] };
        stack[stack.length - 1].children.push(node);
        if (match[5] !== "/") stack.push(node);
      }
      continue;
    }
    if (match[6] !== undefined) pushText(unescapeXml(match[6]));
  }
  return root;
}

/** Every element called `name` under `node`, in document order. */
function under(node, name, found = []) {
  for (const child of node.children) {
    if (typeof child === "string") continue;
    if (child.name === name) found.push(child);
    under(child, name, found);
  }
  return found;
}

/** All text under a node, tags dropped. */
function textOf(node) {
  if (typeof node === "string") return node;
  let out = "";
  for (const child of node.children) out += textOf(child);
  return out;
}

const collapse = (text) => text.replace(/\s+/gu, " ").trim();

/** The plain text of a rendered part of an entry, skipping status and headwords. */
function renderNode(node, skipped) {
  if (typeof node === "string") return node;
  if (node.name === "status" || skipped.has(node)) return "";
  let out = "";
  for (const child of node.children) out += renderNode(child, skipped);
  return out;
}

// In the head of an entry, brackets, commas and spaces only frame the
// headwords: `[<w>אֵב</w>]`, `[<w>אַב</w>, <w>אַבָּא</w>]`. The first text with
// anything else in it (like `n.m.` or `v.`) is where the entry's gloss starts.
const HEAD_FRAMING = /^[\s[\],;:]*/u;

/**
 * One BDB entry as the headword forms it gives and the gloss that follows,
 * or a skipped entry with the reason.
 */
function readEntry(entry) {
  const headwords = [];
  const meaning = [];
  const skipped = new Set();
  let inHead = true;

  for (const child of entry.children) {
    if (typeof child === "string") {
      if (inHead) {
        const framing = child.match(HEAD_FRAMING)[0];
        const rest = child.slice(framing.length);
        if (rest.length === 0) continue;
        inHead = false;
        meaning.push(rest);
      } else {
        meaning.push(child);
      }
      continue;
    }
    if (child.name === "status") continue;
    if (inHead) {
      if (child.name === "w" && !("src" in child.attrs)) {
        const word = collapse(textOf(child));
        if (word) headwords.push(word);
        skipped.add(child);
        continue;
      }
      inHead = false;
    }
    meaning.push(renderNode(child, skipped));
  }

  const id = entry.attrs.id ?? "(no id)";
  if (headwords.length === 0) {
    return { id, skipped: "no headword", entries: [] };
  }
  const gloss = collapse(meaning.join(""));
  if (gloss.length === 0) {
    return { id, skipped: "nothing after the headword", entries: [] };
  }

  const seen = new Set();
  const entries = [];
  for (const headword of headwords) {
    if (seen.has(headword)) continue;
    seen.add(headword);
    entries.push({ headword, meaning: gloss, source: SOURCE });
  }
  return { id, skipped: null, entries };
}

/**
 * Convert BDB XML text into the object written to `aramaic.json`.
 *
 * Returns the document and a small report of what was read, written and
 * skipped. Throws when the XML has no Aramaic part at all, since that is a
 * different file rather than an empty dictionary.
 */
export function convertBdb(xml, version = DEFAULT_VERSION) {
  const edition = version.trim();
  if (!edition) throw new Error("a version is required: the lookup refuses a file with no edition");

  const root = parseXml(xml);
  const parts = under(root, "part");
  const aramaicParts = parts.filter((part) => part.attrs["xml:lang"] === "arc");
  if (aramaicParts.length === 0) {
    throw new Error('no Aramaic part (`<part xml:lang="arc">`) in the XML — is this BrownDriverBriggs.xml?');
  }

  const entries = [];
  const skipped = [];
  let read = 0;
  for (const part of aramaicParts) {
    for (const entry of under(part, "entry")) {
      read += 1;
      const one = readEntry(entry);
      if (one.skipped !== null) {
        skipped.push({ id: one.id, why: one.skipped });
        continue;
      }
      entries.push(...one.entries);
    }
  }
  if (entries.length === 0) {
    throw new Error("the Aramaic parts held no entry with a gloss to write");
  }

  return {
    file: { version: edition, source: SOURCE, entries },
    report: {
      aramaicParts: aramaicParts.length,
      entriesRead: read,
      entriesWritten: entries.length,
      headwords: new Set(entries.map((entry) => entry.headword)).size,
      skipped,
    },
  };
}

function parseArgs(argv) {
  const words = [];
  let version = DEFAULT_VERSION;
  let dryRun = false;
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === "--help" || arg === "-h") return { help: true };
    if (arg === "--dry-run") {
      dryRun = true;
    } else if (arg === "--version") {
      i += 1;
      if (i >= argv.length) throw new Error("--version needs a label");
      version = argv[i];
    } else if (arg.startsWith("--")) {
      throw new Error(`unknown option: ${arg}`);
    } else {
      words.push(arg);
    }
  }
  if (words.length !== 2) throw new Error("name the XML to read and the JSON file to write");
  return { xml: words[0], out: words[1], version, dryRun };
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
    const xml = readFileSync(args.xml, "utf8");
    const { file, report } = convertBdb(xml, args.version);
    if (!args.dryRun) {
      mkdirSync(path.dirname(path.resolve(args.out)), { recursive: true });
      writeFileSync(args.out, `${JSON.stringify(file, null, 2)}\n`, "utf8");
    }
    console.log(
      `read ${report.entriesRead} Aramaic entries in ${report.aramaicParts} parts; ` +
        `wrote ${report.entriesWritten} rows under ${report.headwords} headwords` +
        `${args.dryRun ? " (dry run, nothing written)" : ` to ${args.out}`}`,
    );
    console.log(`version: ${file.version}; source: ${file.source}`);
    if (report.skipped.length > 0) {
      console.log(
        `skipped ${report.skipped.length} Aramaic entries: ` +
          report.skipped.map((one) => `${one.id} (${one.why})`).join(", "),
      );
    }
    return 0;
  } catch (error) {
    console.error(`build-aramaic-dictionary: ${error.message}`);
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
