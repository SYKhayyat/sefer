// The smallest gate that covers a change, selected from the diff.
//
//     node tools/quick.mjs <base>
//     node tools/quick.mjs --list <base>
//
// `tools/verify.mjs` is the gate and stays the gate: it builds everything,
// tests everything, and is what runs before a branch is finished. It is also
// several minutes even on a warm cache, so it is not what a person runs after
// changing one function. This asks the same question on the part of the tree
// that changed.
//
// # What it selects
//
// `git diff --name-only <base>` gives the changed files. Each file is mapped to
// the workspace package that owns it, or to a path dependency such as one of
// the sefer-crates, and the package's reverse dependencies are added: if
// `girsa-corpus` changed, every crate that compiles it is affected too. For the
// selected packages it runs the same three Rust checks as the gate — fmt,
// clippy with warnings denied, and tests — only for those packages.
//
// `app/` is handled as the window rather than as a package: a change under
// `app/src`, `app/test` or the app's configuration selects the TypeScript
// check and the window test runner; a change under `app/src-tauri` selects the
// shell's clippy and fmt. The shell is deliberately not pulled in transitively
// when a library crate changes: it links Tauri and is the single slowest clippy
// in the tree, and the full gate is where it is checked.
//
// # What it does not replace
//
// The full gate still has to pass before the work is handed over. This is for
// the loop between edits, and its target is a cold result in under five
// minutes: the selected checks only, no unrelated crate's tests, no shell build
// unless the shell itself changed.
//
// The tests run under `cargo nextest run` when cargo-nextest is installed, and
// fall back to `cargo test` when it is not. Nextest starts a process per test
// and runs the binaries beside each other: measured on the girsa-app crate,
// 88s against 204s for `cargo test`, while a single small crate was a couple of
// seconds slower (docs/crew/CYCLE.md). Nextest does not run doctests, so
// `cargo test --doc` follows it as its own step.
//
// A change to the root `Cargo.toml` or `Cargo.lock` can affect every package,
// so that is what it selects. A change to files outside the workspace and the
// window selects nothing and says so rather than pretending to have checked
// them.
//
// # The numbers in the documentation
//
// `the_numbers_in_the_readme_are_measurements` recounts every marked number in
// `README.md`, `docs/tools.md`, `spec.md` and `docs/coverage.md` against the
// tree. Merged work moves line and file counts without touching those pages, so
// any change under `girsa/` runs that test here — even when the change selects
// no crate — and its failure names the one command that repairs it:
// `tools/readme-numbers.sh`.
//
// `--list` prints the plan and exits without running it. There is no `--skip`.

import { spawnSync } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, "..");

const args = process.argv.slice(2);
const list = args.includes("--list");
const base = args.find((arg) => !arg.startsWith("--")) ?? "HEAD";

if (args.includes("--help") || args.includes("-h")) {
  console.log("usage: node tools/quick.mjs [--list] [<base>]");
  console.log("  <base> is passed to `git diff --name-only <base>` (default HEAD)");
  process.exit(0);
}

/** Run a command and return it whole; the caller decides how to report it. */
function run(command, commandArgs, { cwd = ROOT, capture = false } = {}) {
  const result = spawnSync(command, commandArgs, {
    cwd,
    encoding: "utf8",
    stdio: capture ? ["ignore", "pipe", "pipe"] : "inherit",
  });
  if (result.error) {
    console.error(`quick: could not run ${command}: ${result.error.message}`);
    process.exit(1);
  }
  return result;
}

/**
 * Cargo, through the slot wrapper when the environment names one.
 *
 * The wrapper is how concurrent local builds share this machine; it is not
 * part of the tool and has no effect when the variable is unset.
 */
function cargoInvocation(cargoArgs) {
  const slot = process.env.GIRSA_CARGO_SLOT;
  if (slot) {
    return { command: "sh", args: [slot, ...cargoArgs] };
  }
  return { command: "cargo", args: cargoArgs };
}

/** A path as the forward-slash, lower-case key the comparisons use. */
function key(file) {
  return path.resolve(file).replaceAll("\\", "/").toLowerCase();
}

function relative(file) {
  return path.relative(ROOT, file).replaceAll("\\", "/");
}

const top = run("git", ["rev-parse", "--show-toplevel"], { capture: true });
if (top.status !== 0) {
  console.error(top.stderr.trim() || "quick: not inside a git checkout");
  process.exit(1);
}
const gitRoot = top.stdout.trim();

const diff = run("git", ["diff", "--name-only", base], {
  cwd: gitRoot,
  capture: true,
});
if (diff.status !== 0) {
  console.error(diff.stderr.trim() || `quick: git diff against ${base} failed`);
  process.exit(1);
}
const changedFiles = diff.stdout
  .split(/\r?\n/)
  .filter(Boolean)
  .map((one) => path.resolve(gitRoot, one));

// The package graph comes from cargo rather than from parsing manifests by
// hand. `--no-deps` reads the workspace's own metadata and compiles nothing.
const metadataArgs = ["metadata", "--no-deps", "--format-version", "1"];
const metadataCall = cargoInvocation(metadataArgs);
const metadata = run(metadataCall.command, metadataCall.args, { capture: true });
if (metadata.status !== 0) {
  console.error(metadata.stderr.trim() || "quick: cargo metadata failed");
  process.exit(1);
}
const graph = JSON.parse(metadata.stdout);
const byName = new Map(graph.packages.map((one) => [one.name, one]));

// Directory owning a workspace package, and directory owning a path
// dependency outside the workspace (sefer-crates). Longest prefix wins.
const owners = [];
for (const pkg of graph.packages) {
  owners.push({ dir: key(path.dirname(pkg.manifest_path)), name: pkg.name });
  for (const dependency of pkg.dependencies) {
    if (dependency.path) {
      owners.push({ dir: key(dependency.path), name: dependency.name });
    }
  }
}
owners.sort((a, b) => b.dir.length - a.dir.length);

// Reverse edges over every dependency name, workspace member or not. The shell
// is excluded here on purpose: it is checked only when its own files change.
const dependents = new Map();
for (const pkg of graph.packages) {
  if (pkg.name === "girsa-shell") {
    continue;
  }
  for (const dependency of pkg.dependencies) {
    const set = dependents.get(dependency.name) ?? new Set();
    set.add(pkg.name);
    dependents.set(dependency.name, set);
  }
}

const affected = new Set();
let girsaChanged = false;
let appChecks = false;
let shellChecks = false;
let everything = false;

for (const file of changedFiles) {
  const rel = relative(file);
  const lower = key(file);

  // Any change inside girsa/ can move a number the documentation marks, so it
  // runs the measurement test below even when no crate or app check is selected.
  if (rel !== "" && !rel.startsWith("..") && !path.isAbsolute(rel)) {
    girsaChanged = true;
  }

  // The root manifest or its lock can change what every package compiles.
  if (rel === "Cargo.toml" || rel === "Cargo.lock") {
    everything = true;
    continue;
  }

  // `app/` is the window. A change inside `src-tauri` is the shell; everything
  // else under `app` is TypeScript, the window test runner or its build config.
  if (rel.startsWith("app/src-tauri/")) {
    shellChecks = true;
    continue;
  }
  if (rel.startsWith("app/")) {
    appChecks = true;
    continue;
  }

  const owner = owners.find(
    (one) => lower === one.dir || lower.startsWith(`${one.dir}/`),
  );
  if (owner) {
    affected.add(owner.name);
  }
}

if (everything) {
  for (const pkg of graph.packages) {
    if (pkg.name !== "girsa-shell") {
      affected.add(pkg.name);
    }
  }
}

// Reverse closure: a package that depends on a changed one is affected too.
let grew = true;
while (grew) {
  grew = false;
  for (const name of [...affected]) {
    for (const dependent of dependents.get(name) ?? []) {
      if (!affected.has(dependent) && byName.has(dependent)) {
        affected.add(dependent);
        grew = true;
      }
    }
  }
}

const crates = [...affected].filter((name) => byName.has(name)).sort();

function withPackages(flag) {
  return crates.flatMap((one) => [flag, one]);
}

const nextest = run("cargo", ["nextest", "--version"], { capture: true }).status === 0;

const steps = [];
if (girsaChanged && !affected.has("girsa-app")) {
  // The full girsa-app test step below already includes this test; running it
  // on its own is what covers a docs-only change or a change to another crate.
  steps.push({
    say: "readme numbers",
    ...cargoInvocation([
      "test",
      "-p",
      "girsa-app",
      "--test",
      "the_numbers_in_the_readme_are_measurements",
    ]),
    hint:
      "the documentation's marked numbers are stale: run " +
      "`bash tools/readme-numbers.sh` in girsa/ and commit the result " +
      "(it is the one fix; the test's own failure message names it too)",
  });
}
if (crates.length > 0) {
  const fmt = cargoInvocation(["fmt", ...withPackages("-p"), "--", "--check"]);
  steps.push({ say: "fmt", ...fmt });
  const clippy = cargoInvocation([
    "clippy",
    ...withPackages("-p"),
    "--all-targets",
    "--all-features",
    "--",
    "-D",
    "warnings",
  ]);
  steps.push({ say: "clippy", ...clippy });
  const test = nextest
    ? cargoInvocation(["nextest", "run", ...withPackages("-p")])
    : cargoInvocation(["test", ...withPackages("-p")]);
  steps.push({ say: "test", ...test });
  if (nextest) {
    const doc = cargoInvocation(["test", ...withPackages("-p"), "--doc"]);
    steps.push({ say: "doc tests", ...doc });
  }
}
if (shellChecks) {
  const shellDir = path.join(ROOT, "app", "src-tauri");
  const clippy = cargoInvocation([
    "clippy",
    "--all-targets",
    "--",
    "-D",
    "warnings",
  ]);
  steps.push({ say: "shell clippy", cwd: shellDir, ...clippy });
  const fmt = cargoInvocation(["fmt", "--", "--check"]);
  steps.push({ say: "shell fmt", cwd: shellDir, ...fmt });
}
if (appChecks) {
  const appDir = path.join(ROOT, "app");
  steps.push({
    say: "types",
    cwd: appDir,
    command: process.execPath,
    args: ["node_modules/typescript/bin/tsc", "--noEmit"],
  });
  steps.push({
    say: "window tests",
    cwd: appDir,
    command: process.execPath,
    args: ["test/run.mjs"],
  });
}

const changedName = `against ${base}`;
if (crates.length === 0 && steps.length === 0) {
  console.log(
    `quick: no checked crate or app file changed ${changedName}` +
      (changedFiles.length
        ? ` (${changedFiles.length} file(s) selected no check)`
        : " (no changed files)"),
  );
  process.exit(0);
}

console.log(
  `quick: ${changedFiles.length} changed file(s) ${changedName}; ` +
    `crates: ${crates.length ? crates.join(", ") : "none"}` +
    `${appChecks ? "; app checks" : ""}${shellChecks ? "; shell checks" : ""}`,
);
if (list) {
  for (const step of steps) {
    console.log(`  ${step.say}: ${step.command} ${step.args.join(" ")}`);
  }
  process.exit(0);
}

let total = 0;
for (const step of steps) {
  const began = Date.now();
  console.log(`\nquick: ${step.say}`);
  const result = run(step.command, step.args, { cwd: step.cwd ?? ROOT });
  total += Date.now() - began;
  if (result.status !== 0) {
    console.error(
      `quick: ${step.say} failed (${((Date.now() - began) / 1000).toFixed(1)}s); ` +
        "the full gate is still `node tools/verify.mjs`",
    );
    if (step.hint) {
      console.error(`quick: fix: ${step.hint}`);
    }
    process.exit(result.status ?? 1);
  }
}
console.log(`\nquick: ok in ${(total / 1000).toFixed(1)}s (${steps.length} check(s))`);
