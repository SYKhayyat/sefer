#!/usr/bin/env node
// Bring a shelf up to a library carried on a USB stick, with no network.
//
//     node tools/offline-update.mjs /media/usb/girsa corpus
//
// # Why this is a tool of its own
//
// `tools/build-a-shelf.mjs` already brings a library on disk through the five
// steps and says where a shelf between two libraries stands. What a reader with
// no usable internet has is a folder somebody else downloaded for them: the
// release's `otzaria_latest.zip` and the `otzaria_release_provenance.json` that
// sits beside it. Handing that folder to `build-a-shelf --otzaria-bundle` is
// the whole of it, so this is the one command that does not also say
// *--libraries*, *--index* and *--personal* are somewhere else — it forwards
// those flags, and nothing else, to the one implementation.
//
// # What it does not do
//
// It does not verify differently: the archive is held to the sha256 and size in
// the provenance file before anything is copied and again after the copy, by
// `build-a-shelf.mjs` itself. It does not fetch: the bundle path never asks a
// server for anything. And it updates the **library**, not the Girsa
// application — the application update is `girsa-update <usb-folder>`, which
// verifies a signed manifest against the key compiled into the build and hands
// the installer to the platform's installer (see docs/updating-the-app.md).

import { spawnSync } from "node:child_process";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const argv = process.argv.slice(2);
const usage = `usage: node tools/offline-update.mjs <usb-folder> <corpus> [options]

  <usb-folder>   a folder holding otzaria_latest.zip and
                 otzaria_release_provenance.json — the two assets a release
                 publishes, carried on a stick
  <corpus>       the shelf the library is carried through

Everything else is passed to tools/build-a-shelf.mjs (--libraries, --index,
--personal, --tools, --skip-search, --dry-run). Nothing is fetched from the
network. This updates the library; it does not replace the Girsa application —
for that run girsa-update <usb-folder> (see docs/updating-the-app.md).`;

// build-a-shelf's flags that take a value, so a value is not mistaken for a
// positional word when the two positional words are picked out.
const TAKES_A_VALUE = new Set([
  "--otzaria",
  "--otzaria-repo",
  "--otzaria-url",
  "--otzaria-bundle",
  "--index",
  "--personal",
  "--libraries",
  "--tools",
]);

// The first two positional words are the bundle and the corpus, in that order,
// wherever the flags stand among them.
const positional = [];
for (let at = 0; at < argv.length; at += 1) {
  const word = argv[at];
  if (word.startsWith("--")) {
    if (TAKES_A_VALUE.has(word)) at += 1;
    continue;
  }
  positional.push({ word, at });
}
if (argv.includes("--help") || argv.includes("-h") || positional.length !== 2) {
  console.log(usage);
  process.exit(positional.length === 2 ? 0 : 2);
}

const [usb, corpus] = positional;
const usbDir = resolve(usb.word);
const corpusDir = resolve(corpus.word);
// Everything except the two positional words is forwarded as given; they are
// replaced by the two arguments build-a-shelf takes.
const forwarded = argv.filter((_, at) => at !== usb.at && at !== corpus.at);

const here = dirname(fileURLToPath(import.meta.url));
const result = spawnSync(
  process.execPath,
  [join(here, "build-a-shelf.mjs"), corpusDir, "--otzaria-bundle", usbDir, ...forwarded],
  { stdio: "inherit" },
);
if (result.error) throw result.error;
process.exit(result.status ?? 1);
