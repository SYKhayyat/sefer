// The workflows run other people's code with this repository's token (#301): an
// action outside `actions/` is named by the commit, not by a tag its owner can
// move, and CI's token can only read.
//
// Also the shape of what runs when (#5): a push checks only the branches merge
// work lands on, a tag run is never cancelled, and the first job says which
// top-level areas changed so a change to one tree does not pay for the other
// two.
//
// Run with: node test/run.mjs workflows

import { spawnSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { check } from "./harness.mjs";

const dir = new URL("../../../.github/workflows/", import.meta.url);
const root = fileURLToPath(new URL("../../../", import.meta.url));
const files = readdirSync(dir).filter((f) => f.endsWith(".yml"));
const uses = files.flatMap((f) =>
  [...readFileSync(new URL(f, dir), "utf8").matchAll(/^\s*-?\s*uses:\s*([^\s#]+)/gm)].map((m) => `${f}: ${m[1]}`),
);
const ci = readFileSync(new URL("ci.yml", dir), "utf8").replace(/\r\n?/g, "\n");

/**
 * Mapping keys a YAML mapping repeats.
 *
 * GitHub rejects a whole workflow file when one mapping carries the same key
 * twice. A merge left two `if:` keys on three jobs, and every job in the file
 * stopped running. The files here are block-style YAML, so walking their
 * indents finds each mapping scope without a parser dependency; `run: |`
 * bodies are skipped rather than read as mappings.
 */
function duplicateKeys(text) {
  const found = [];
  const lines = text.replace(/\r\n?/g, "\n").split("\n");
  const scopes = [];
  let blockScalarIndent = -1;
  const keyOf = (s) => {
    const m = /^(?:"([^"]+)"|'([^']+)'|([A-Za-z0-9_.$][\w.$-]*))\s*:(?=\s|$)/.exec(s);
    return m ? (m[1] ?? m[2] ?? m[3]) : null;
  };
  const opensBlockScalar = (s) => /^[|>][+-]?\d*\s*$/.test(s.slice(s.indexOf(":") + 1).trim());
  for (let i = 0; i < lines.length; i++) {
    const raw = lines[i];
    if (!raw.trim()) continue;
    const indent = raw.length - raw.trimStart().length;
    if (blockScalarIndent >= 0) {
      if (indent > blockScalarIndent) continue;
      blockScalarIndent = -1;
    }
    const content = raw.trimStart();
    if (content.startsWith("#")) continue;
    const item = /^-(\s+)(.*)$/.exec(content);
    let keyIndent = indent;
    let body = content;
    if (item) {
      while (scopes.length && scopes[scopes.length - 1].indent > indent) scopes.pop();
      keyIndent = indent + 1 + item[1].length;
      body = item[2];
    }
    const key = keyOf(body);
    if (key === null) continue;
    while (scopes.length && scopes[scopes.length - 1].indent > keyIndent) scopes.pop();
    if (!scopes.length || scopes[scopes.length - 1].indent < keyIndent) {
      scopes.push({ indent: keyIndent, keys: new Map() });
    }
    const scope = scopes[scopes.length - 1];
    if (scope.keys.has(key)) {
      found.push(`line ${i + 1}: "${key}" repeats the key on line ${scope.keys.get(key)}`);
    } else {
      scope.keys.set(key, i + 1);
    }
    if (opensBlockScalar(body)) blockScalarIndent = indent;
  }
  return found;
}

/** What `areas.mjs` answers for one event, as `{ area: "true" }`. */
function areas(env) {
  const done = spawnSync(process.execPath, [path.join(root, ".github/scripts/areas.mjs")], {
    env: { ...process.env, GITHUB_OUTPUT: "", GITHUB_EVENT_PATH: "", ...env },
    encoding: "utf8",
  });
  const out = {};
  for (const m of done.stdout.matchAll(/\b(ksav|girsa|crates|shared)=(true|false)/g)) out[m[1]] = m[2];
  return out;
}

export function run() {
check("the workflows use actions at all", uses.length > 0, true);
check(
  "every action outside actions/ is pinned to a commit",
  uses.filter((u) => !/: (actions\/|\.\/)/.test(u) && !/@[0-9a-f]{40}$/.test(u)),
  [],
);
check("CI's token can only read", /^permissions:\n  contents: read$/m.test(ci), true);
const repeated = files.flatMap((f) =>
  duplicateKeys(readFileSync(new URL(f, dir), "utf8")).map((where) => `${f}: ${where}`),
);
check("no workflow repeats a mapping key", repeated, []);

// What runs when (#5).
const push = ci.slice(ci.indexOf("\non:"), ci.indexOf("pull_request:"));
check(
  "a push runs for main, work/gmerge and tags",
  push.includes("branches: [main, work/gmerge]") && push.includes('tags: ["**"]'),
  true,
);
check(
  "a tag run is never cancelled",
  /cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) \}\}/u.test(ci),
  true,
);
const everything = { ksav: "true", girsa: "true", crates: "true", shared: "true" };
check("the nightly schedule checks every area", areas({ GITHUB_EVENT_NAME: "schedule" }), everything);
check(
  "a tag checks every area",
  areas({ GITHUB_EVENT_NAME: "push", GITHUB_REF: "refs/tags/v1.0.0" }),
  everything,
);
// Every job that can be skipped has to name the changes job. The installer job
// is already gated on a tag and the nightly job on the schedule, and `changes`
// itself is the first.
const jobs = [...ci.slice(ci.indexOf("\njobs:")).split(/^ {2}(?=[A-Za-z][\w-]*:$)/m).slice(1)];
check("the first job is the one that says what changed", jobs[0]?.startsWith("changes:"), true);
check(
  "the editor job asks whether ksav changed",
  /^ {4}if: needs\.changes\.outputs\.ksav == 'true'$/mu.test(jobs.find((b) => b.startsWith("app:")) ?? ""),
  true,
);
const unasked = jobs
  .filter((b) => !/^changes:/.test(b) && !/^bundle:/.test(b) && !/^nightly:/.test(b))
  .filter((b) => !/^ {4}needs: (?:changes|\[[^\]]*\bchanges\b[^\]]*\])$/m.test(b))
  .map((b) => b.slice(0, b.indexOf(":")));
check("every job that can be skipped needs the changes job", unasked, []);
}
