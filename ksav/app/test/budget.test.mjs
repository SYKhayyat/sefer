// The keystroke budget, held to the bench it is written about.
//
// The budget is not a CI measurement: `bench-keystroke.mjs` types in the
// built application in headless Chromium and is far too slow for the fast
// suite. What can go wrong without anybody noticing is the pair drifting
// apart — the bench grows a window (or renames one) and the ruling in
// `decisions/` still names only the old set, so "every window the bench types
// in" quietly stops meaning what was agreed. This fence reads both: the
// windows the bench types in, and the windows the ruling names.

import { check, ok } from "./harness.mjs";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import { ROOT, APP } from "../tools/paths.mjs";

const RECORD = path.join(ROOT, "decisions", "2026-12-27-the-keystroke-budget.md");
const BENCH = path.join(APP, "tools", "bench-keystroke.mjs");

/** The top-level keys of the bench's `WINDOWS` object: the windows it can type in. */
function benchWindows(source) {
  const at = source.indexOf("const WINDOWS = {");
  if (at < 0) return null;
  const end = source.indexOf("\n};", at);
  const block = source.slice(at, end < 0 ? undefined : end);
  const names = [];
  for (const line of block.split("\n")) {
    const m = /^ {2}(?:"([\w-]+)"|([\w-]+)):/.exec(line);
    if (m) names.push(m[1] ?? m[2]);
  }
  return names;
}

/** The window names the ruling names, in the sentence that says what it holds. */
function namedWindows(record) {
  const at = record.indexOf("The windows the bench types in");
  if (at < 0) return null;
  const end = record.indexOf("\n\n", at);
  const sentence = record.slice(at, end < 0 ? undefined : end);
  return [...sentence.matchAll(/`([\w-]+)`/g)].map((m) => m[1]);
}

export async function run() {
  const bench = readFileSync(BENCH, "utf8");
  const record = readFileSync(RECORD, "utf8");

  const typed = benchWindows(bench);
  ok("the bench still declares the windows it types in", Array.isArray(typed) && typed.length > 0, typed?.length ?? 0);
  const named = namedWindows(record);
  ok("the ruling names the windows it holds to the budget", Array.isArray(named) && named.length > 0);

  check("the ruling is under 8 ms a keystroke at 634 KB, medians of five alternated rounds", [
    record.includes("Under 8 ms per keystroke at 634 KB"),
    record.includes("medians of five alternated rounds"),
  ], [true, true]);

  check(
    "every window the bench types in is a window the ruling names",
    (typed ?? []).filter((w) => !(named ?? []).includes(w)),
    [],
  );
  check(
    "and the ruling names no window the bench cannot type in",
    (named ?? []).filter((w) => !(typed ?? []).includes(w)),
    [],
  );

  // The `note` window's box is opened from the engine's note index, so a
  // static bundle cannot arrange it. The bench must say which build it needs
  // before it opens a browser, rather than wait for a click that never lands.
  const bare = mkdtempSync(path.join(os.tmpdir(), "ksav-bench-note-"));
  try {
    writeFileSync(path.join(bare, "index.html"), "<!doctype html><html></html>");
    mkdirSync(path.join(bare, "assets"));
    const r = spawnSync(process.execPath, [BENCH, bare, "--window", "note", "--rounds", "1"], { encoding: "utf8" });
    check("the note window on a bundle without the engine is refused up front", r.status, 2);
    ok(
      "…naming the engine build it needs",
      /window note/.test(r.stderr) && /VITE_WASM=1/.test(r.stderr),
      r.stderr,
    );
  } finally {
    rmSync(bare, { recursive: true, force: true });
  }
}
