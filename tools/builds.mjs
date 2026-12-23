// The three builds' fences, checked against `cargo tree` and the source.
//
//     node tools/builds.mjs                 # every build, against the real trees
//     node tools/builds.mjs --self-test     # prove each rule goes red when broken
//     node tools/builds.mjs --offline       # never fall back to the network
//     node tools/builds.mjs --wasm-binary ksav/wasm/pkg/ksav_wasm_bg.wasm
//
// # What this is for
//
// The merge plan's step 2 (`decisions/2026-12-22-merge-plan.md`) asks for the
// feature and crate boundaries to stop being prose:
//
// * `girsa-only` — `girsa/app/src-tauri` — links no Typst and no fonts;
// * `ksav-only` — `ksav/app/src-tauri` (which links `ksav/engine`) — links no
//   `girsa-corpus`, `girsa-search`, `girsa-lane` or `girsa-link`;
// * `wasm` — `ksav/wasm` for `wasm32-unknown-unknown` — names no file system and
//   no Girsa;
// * `both` — the new `both/` crate — links both engines, and its own test runs
//   it with no corpus and hears the library say so.
//
// The first three and the last's tree are read with `cargo tree`. One question
// a tree cannot answer — whether one of our own modules reached for `std::fs`
// on the wasm target — is read from the modules that target compiles, and the
// built module's own imports are checked with `--wasm-binary` in the wasm job.
//
// # Why offline first
//
// A developer at a desk has the crates cached; CI may not. Offline is tried
// first so a laptop needs no network, with the ordinary `cargo tree` as the
// fallback on a cold cache — the same shape `girsa/tools/notices.mjs` uses.
// `--offline` forces the first and never the second.

import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import {
  parseTree,
  ruleBoth,
  ruleGirsaOnly,
  ruleKsavOnly,
  ruleWasm,
  ruleWasmBinary,
  scanRustText,
  scanWasmSources,
} from "./builds-rules.mjs";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, "..");

const readRel = (rel) => readFileSync(path.join(ROOT, rel), "utf8");
const existsRel = (rel) => existsSync(path.join(ROOT, rel));

const findings = [];

function say(id, ok, said) {
  findings.push({ id, ok, said });
  console.log(`${ok ? "✓" : "✗"} ${id} ${said}`);
}

/** Every font file or embedded font in Girsa's own Rust tree. */
function girsaFonts() {
  const found = [];
  const walk = (rel) => {
    const at = path.join(ROOT, rel);
    if (!existsSync(at)) return;
    const st = statSync(at);
    if (st.isDirectory()) {
      for (const name of readdirSync(at)) {
        if (name === "target" || name === "node_modules") continue;
        walk(`${rel}/${name}`);
      }
      return;
    }
    if (/\.(ttf|otf|ttc|woff2?)$/i.test(rel)) found.push(rel);
    if (!rel.endsWith(".rs")) return;
    for (const [n, line] of readRel(rel).split(/\r?\n/).entries()) {
      const code = line.trim();
      if (code.startsWith("//")) continue;
      if (/include_(?:bytes|str|dir)!/.test(code) && /\.(?:ttf|otf|ttc|woff2?)\b/i.test(code)) {
        found.push(`${rel}:${n + 1}`);
      }
    }
  };
  walk("girsa/crates");
  walk("girsa/app/src-tauri");
  return found;
}

const BUILDS = [
  {
    id: "girsa-only",
    manifest: "girsa/Cargo.toml",
    args: ["-p", "girsa-shell"],
    why: "the library with no pen",
    check: (packages) => ruleGirsaOnly(packages, girsaFonts()),
    pass: (packages) =>
      `${packages.length} crates, no Typst, no font crate and no font asset`,
  },
  {
    id: "ksav-only",
    manifest: "ksav/app/src-tauri/Cargo.toml",
    why: "the pen with no library",
    check: (packages) => ruleKsavOnly(packages),
    pass: (packages) =>
      `${packages.length} crates, no Girsa application crate (the shared sefer-crates contracts are not the application)`,
  },
  {
    id: "wasm",
    manifest: "ksav/wasm/Cargo.toml",
    args: ["--target", "wasm32-unknown-unknown"],
    why: "the browser build",
    check: (packages) =>
      ruleWasm(packages, scanWasmSources(ROOT, readRel, existsRel)),
    pass: (packages) =>
      `${packages.length} crates for wasm32, no file-system name in our source, only girsa-hebrew from sefer-crates`,
  },
  {
    id: "both",
    manifest: "both/Cargo.toml",
    why: "the combined build",
    check: (packages) => ruleBoth(packages),
    pass: (packages) => `${packages.length} crates, both engines in one tree`,
  },
];

/** Run `cargo tree` for one build, offline first and online second. */
function cargoTree(build, offlineOnly) {
  const base = [
    "tree",
    "--manifest-path",
    build.manifest,
    ...(build.args ?? []),
    "-e",
    "normal",
    "--prefix",
    "none",
  ];
  const offline = ["tree", "--offline", ...base.slice(1)];
  const attempts = offlineOnly ? [offline] : [offline, base];
  let last;
  for (const args of attempts) {
    try {
      return execFileSync("cargo", args, {
        cwd: ROOT,
        stdio: ["ignore", "pipe", "pipe"],
        maxBuffer: 64 * 1024 * 1024,
      }).toString();
    } catch (e) {
      last = e;
    }
  }
  throw new Error(
    `cargo ${attempts.at(-1).join(" ")} failed:\n` +
      (last?.stderr?.toString?.() ?? last?.message ?? "unknown error"),
  );
}

function runBuilds(offlineOnly) {
  for (const build of BUILDS) {
    let packages;
    try {
      packages = parseTree(cargoTree(build, offlineOnly));
    } catch (e) {
      say(build.id, false, `could not read the tree (${build.why}):\n   ${e.message}`);
      continue;
    }
    const bad = build.check(packages);
    if (bad.length === 0) {
      say(build.id, true, build.pass(packages));
    } else {
      say(build.id, false, `${build.why}:\n   ${bad.join("\n   ")}`);
    }
  }

  const red = findings.filter((one) => !one.ok);
  if (red.length > 0) {
    console.log(`\n✗ ${red.length} of ${findings.length} build rules are red\n`);
    return 1;
  }
  console.log(
    `\n✓ ${findings.length} build rules green: girsa-only, ksav-only, wasm and both keep their boundaries\n`,
  );
  return 0;
}

// --------------------------------------------------------------- wasm binary

/** A tiny wasm module with one import and one export, for the self-test. */
function syntheticWasm({ module, field, exportName }) {
  const u = (n) => {
    const out = [];
    do {
      let b = n & 0x7f;
      n >>>= 7;
      if (n) b |= 0x80;
      out.push(b);
    } while (n);
    return out;
  };
  const str = (s) => [...u(Buffer.byteLength(s)), ...Buffer.from(s, "utf8")];
  const section = (id, body) => [id, ...u(body.length), ...body];
  const importBody = [
    ...u(1),
    ...str(module ?? "env"),
    ...str(field ?? "__wbindgen_throw"),
    0x00,
    ...u(0),
  ];
  const exportBody = [...u(1), ...str(exportName ?? "ksav_call"), 0x00, ...u(0)];
  return Buffer.from([
    0x00,
    0x61,
    0x73,
    0x6d,
    0x01,
    0x00,
    0x00,
    0x00,
    ...section(2, importBody),
    ...section(7, exportBody),
  ]);
}

function checkWasmBinary(file) {
  const bytes = readFileSync(path.join(ROOT, file));
  const bad = ruleWasmBinary(bytes);
  if (bad.length === 0) {
    say("wasm-binary", true, `${file} imports no file system and names no Girsa`);
    console.log("\n✓ the built wasm module keeps its boundary\n");
    return 0;
  }
  say("wasm-binary", false, `${file}:\n   ${bad.join("\n   ")}`);
  console.log(`\n✗ ${bad.length} wasm import/export rule(s) are red\n`);
  return 1;
}

// --------------------------------------------------------------- the self-test

function selfTest() {
  const failures = [];
  const expectRed = (name, bad) => {
    if (!Array.isArray(bad) || bad.length === 0) failures.push(name);
  };
  const expectGreen = (name, bad) => {
    if (!Array.isArray(bad) || bad.length !== 0) failures.push(`${name} (said ${JSON.stringify(bad)})`);
  };

  // girsa-only: the rule and its two shapes of break.
  const girsaClean = ["girsa-shell", "girsa-app", "girsa-corpus", "girsa-hebrew"];
  expectGreen("girsa-only clean tree", ruleGirsaOnly(girsaClean, []));
  expectRed("girsa-only with typst", ruleGirsaOnly([...girsaClean, "typst"], []));
  expectRed("girsa-only with a typst crate", ruleGirsaOnly([...girsaClean, "typst-layout"], []));
  expectRed("girsa-only with a font crate", ruleGirsaOnly([...girsaClean, "fontdb"], []));
  expectRed("girsa-only with a font asset", ruleGirsaOnly(girsaClean, ["girsa/crates/x/a.ttf"]));
  expectRed("girsa-only selecting the wrong package", ruleGirsaOnly(["something-else"], []));

  // ksav-only: the four named crates and every other Girsa application crate.
  const ksavClean = ["app", "ksav-engine", "girsa-hebrew", "girsa-ksav", "girsa-post"];
  expectGreen("ksav-only clean tree", ruleKsavOnly(ksavClean));
  expectRed("ksav-only with girsa-corpus", ruleKsavOnly([...ksavClean, "girsa-corpus"]));
  expectRed("ksav-only with girsa-search", ruleKsavOnly([...ksavClean, "girsa-search"]));
  expectRed("ksav-only with girsa-lane", ruleKsavOnly([...ksavClean, "girsa-lane"]));
  expectRed("ksav-only with girsa-link", ruleKsavOnly([...ksavClean, "girsa-link"]));
  expectRed("ksav-only with girsa-app", ruleKsavOnly([...ksavClean, "girsa-app"]));
  expectRed("ksav-only with no ksav-engine", ruleKsavOnly(["app", "girsa-hebrew"]));

  // wasm: the shared character tables are allowed, everything else Girsa is not.
  const wasmClean = ["ksav-wasm", "ksav-engine", "girsa-hebrew"];
  expectGreen("wasm clean tree and source", ruleWasm(wasmClean, []));
  expectRed("wasm with girsa-corpus", ruleWasm([...wasmClean, "girsa-corpus"], []));
  expectRed("wasm with girsa-source", ruleWasm([...wasmClean, "girsa-source"], []));
  expectRed("wasm with girsa-app", ruleWasm([...wasmClean, "girsa-app"], []));
  expectRed(
    "wasm source naming std::fs",
    ruleWasm(wasmClean, [{ file: "ksav/wasm/src/lib.rs", at: 1, what: "std::fs" }]),
  );

  // both: it must hold both engines.
  const bothClean = [
    "both",
    "girsa-app",
    "girsa-corpus",
    "girsa-search",
    "girsa-lane",
    "girsa-link",
    "ksav-engine",
    "typst",
  ];
  expectGreen("both clean tree", ruleBoth(bothClean));
  expectRed("both without typst", ruleBoth(bothClean.filter((n) => n !== "typst")));
  expectRed("both without girsa-lane", ruleBoth(bothClean.filter((n) => n !== "girsa-lane")));
  expectRed("both without girsa-corpus", ruleBoth(bothClean.filter((n) => n !== "girsa-corpus")));

  // The tree parser: dedup `(*)`, ignore a blank line, keep the crate name only.
  const parsed = parseTree(
    "ksav-engine v0.1.1 (/x)\ntypst v0.15.0\n  typst v0.15.0 (*)\nserde v1.0.0 (proc-macro)\n",
  );
  if (parsed.join(",") !== "ksav-engine,serde,typst") {
    failures.push(`parseTree read ${JSON.stringify(parsed)}`);
  }

  // The source reader: an off-for-wasm block is not read, a live one is.
  const skipped = [
    '#[cfg(not(target_arch = "wasm32"))]',
    "fn native() {",
    '    let _ = std::fs::read("x");',
    "}",
    "#[cfg(test)]",
    "mod tests { fn t() { let _ = std::fs::read_dir(\".\"); } }",
    "fn live() { let _ = 1; }",
  ].join("\n");
  if (scanRustText(skipped, "sample.rs").length !== 0) {
    failures.push("the source reader did not skip a cfg(not(wasm32)) or test item");
  }
  if (scanRustText('fn live() { let _ = std::fs::read("x"); }', "sample.rs").length !== 1) {
    failures.push("the source reader did not see std::fs in live code");
  }
  if (scanRustText("use girsa_source::SourcePacket;", "sample.rs").length !== 1) {
    failures.push("the source reader did not see a Girsa crate in live code");
  }
  if (scanRustText("use girsa_hebrew::is_mark;", "sample.rs").length !== 0) {
    failures.push("the source reader called girsa-hebrew a Girsa application crate");
  }

  // The module walker: a native-only module's file is not visited.
  const files = {
    "ksav/engine/src/lib.rs": [
      "pub mod live;",
      '#[cfg(not(target_arch = "wasm32"))]',
      "pub mod native;",
    ].join("\n"),
    "ksav/engine/src/live.rs": 'pub fn nope() { let _ = std::fs::read("x"); }',
    "ksav/engine/src/native.rs": 'pub fn nope() { let _ = std::fs::read("x"); }',
    "ksav/engine/src/wasm.rs": "",
  };
  const read = (f) => files[f] ?? "";
  const exists = (f) => f in files;
  const seen = scanWasmSources(ROOT, read, exists).map((h) => h.file);
  if (seen.includes("ksav/engine/src/native.rs")) {
    failures.push("the module walker read a cfg(not(wasm32)) module");
  }
  if (!seen.includes("ksav/engine/src/live.rs")) {
    failures.push("the module walker did not read a live module");
  }

  // The wasm binary reader, both ways: a clean module passes, each break fails.
  expectGreen("clean wasm module", ruleWasmBinary(syntheticWasm({})));
  expectRed(
    "wasm importing a WASI file call",
    ruleWasmBinary(syntheticWasm({ module: "wasi_snapshot_preview1", field: "fd_read" })),
  );
  expectRed(
    "wasm importing a file-system field",
    ruleWasmBinary(syntheticWasm({ module: "env", field: "fs.readFile" })),
  );
  expectRed(
    "wasm importing a Girsa name",
    ruleWasmBinary(syntheticWasm({ module: "env", field: "girsa_source" })),
  );
  expectRed(
    "wasm exporting a Girsa name",
    ruleWasmBinary(syntheticWasm({ exportName: "girsa_library" })),
  );

  if (failures.length > 0) {
    console.log("\n✗ the check does not fail when it should:");
    for (const one of failures) console.log(`   · ${one}`);
    console.log("");
    return 1;
  }
  console.log(
    "\n✓ the check fails on all of its rules when they are broken, " +
      "and the instruments read both ways\n",
  );
  return 0;
}

function main(argv) {
  if (argv.includes("--self-test")) return selfTest();
  const at = argv.indexOf("--wasm-binary");
  if (at >= 0) {
    const file = argv[at + 1];
    if (!file) {
      console.error("--wasm-binary needs a path");
      return 1;
    }
    return checkWasmBinary(file);
  }
  return runBuilds(argv.includes("--offline"));
}

process.exit(main(process.argv.slice(2)));
