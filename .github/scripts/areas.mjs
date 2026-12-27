// Which top-level areas of this repository a run has to care about (#5).
//
// The one repository holds three code trees that only loosely depend on each
// other — `ksav/`, `girsa/` and `sefer-crates/` — plus everything that is
// shared by all of them (the workflow files themselves, `both/`, the flake, the
// root configuration). A change to `girsa/` has no way to affect the engine on
// Windows; a change to `sefer-crates/` cannot break the Emacs package. Running
// every job for every change made the run spend most of its time on code the
// commit never touched, and the queue behind those jobs is what turned a normal
// push into 2h40m (run 52026302395).
//
// So the first job of the workflow runs this script and every other job asks it
// one question: was my area touched? The answers are written to `$GITHUB_OUTPUT`
// as `true`/`false`:
//
//   ksav    — anything under ksav/
//   girsa   — anything under girsa/
//   crates  — anything under sefer-crates/
//   shared  — anything else: .github/, both/, tools/, flake.nix, root files…
//
// A shared change is a change to something every job can be affected by, so it
// turns the other three on as well. And there are four events where the question
// is not asked at all because the answer is always "run everything": a tag (the
// commit handed to other people), the nightly schedule, workflow_dispatch, and
// any diff this script cannot read. Guessing "nothing changed" on a failed diff
// would skip a job that was needed, so it fails towards "run everything".
//
// A shallow clone has no `before` commit to diff against. The job checks out
// full history (`fetch-depth: 0`); for a new branch, whose `before` is all
// zeros, there is nothing to diff and every area is reported as changed.

import { execFileSync } from "node:child_process";
import { readFileSync, appendFileSync } from "node:fs";

const AREAS = ["ksav", "girsa", "crates", "shared"];

function everything(reason) {
  console.log(`all areas: ${reason}`);
  return { ksav: true, girsa: true, crates: true, shared: true };
}

function git(args) {
  return execFileSync("git", args, { encoding: "utf8" }).split(/\r?\n/).filter(Boolean);
}

function eventPayload() {
  const at = process.env.GITHUB_EVENT_PATH;
  if (!at) return {};
  try {
    return JSON.parse(readFileSync(at, "utf8"));
  } catch {
    return {};
  }
}

function changedFiles() {
  const event = process.env.GITHUB_EVENT_NAME ?? "";
  const ref = process.env.GITHUB_REF ?? "";
  if (event === "schedule" || event === "workflow_dispatch") return null;
  if (ref.startsWith("refs/tags/")) return null;
  const payload = eventPayload();
  if (event === "pull_request") {
    const base = payload.pull_request?.base?.sha;
    if (!base) return null;
    return git(["diff", "--name-only", `${base}...HEAD`]);
  }
  if (event === "push") {
    const before = payload.before;
    const after = payload.after ?? process.env.GITHUB_SHA;
    if (!before || !after || /^0+$/.test(before)) return null;
    return git(["diff", "--name-only", `${before}`, `${after}`]);
  }
  return null;
}

function script() {
  let files;
  try {
    files = changedFiles();
  } catch (e) {
    return everything(`the diff could not be read (${e.message})`);
  }
  if (files === null) return everything("not a diff we can trust to be complete");
  const areas = { ksav: false, girsa: false, crates: false, shared: false };
  for (const file of files) {
    if (file.startsWith("ksav/")) areas.ksav = true;
    else if (file.startsWith("girsa/")) areas.girsa = true;
    else if (file.startsWith("sefer-crates/")) areas.crates = true;
    else areas.shared = true;
  }
  if (areas.shared) {
    console.log("shared files changed:");
    for (const file of files) {
      if (!/^(ksav|girsa|sefer-crates)\//.test(file)) console.log(`  ${file}`);
    }
    return { ksav: true, girsa: true, crates: true, shared: true };
  }
  if (!files.length) return everything("the diff is empty");
  return areas;
}

const answer = script();
const out = process.env.GITHUB_OUTPUT;
const lines = AREAS.map((area) => `${area}=${answer[area] ? "true" : "false"}`);
console.log(lines.join(" "));
if (out) appendFileSync(out, lines.join("\n") + "\n");
else console.log("(GITHUB_OUTPUT is not set; nothing to write)");
