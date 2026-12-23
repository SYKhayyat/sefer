// Write the client's copy of Girsa's command registry, from the registry's facts.
//
// The registry is `app/src-tauri/src/services.rs`. Its own table serialises to
// `app/src-tauri/services.gen.json` (the Rust fence is
// `services::tests::the_committed_services_are_this_crates_services`), and this
// script is the one reader that turns those facts into TypeScript. The surface
// test (`tools/commands.mjs`) reads the same facts, so the Rust and TypeScript
// halves of every migrated command are stated once and checked in both
// directions.
//
//   node tools/emit-services.mjs          # rewrite src/services.gen.ts
//   node tools/emit-services.mjs --check  # fail when it is stale

import { readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const APP = path.resolve(HERE, "..");
const FACTS = path.join(APP, "src-tauri", "services.gen.json");
const OUT = path.join(APP, "src", "services.gen.ts");

/** The wire key Tauri reads for a parameter: `from_char` → `fromChar`. */
function keyOf(name) {
  return name.replace(/_([a-z0-9])/g, (_, ch) => ch.toUpperCase());
}

/** Split a top-level comma-separated list, respecting brackets. */
function splitTop(text) {
  const parts = [];
  let at = 0;
  let depth = 0;
  for (let i = 0; i < text.length; i++) {
    const ch = text[i];
    if ("<([".includes(ch)) depth++;
    else if (">)]".includes(ch)) depth--;
    else if (ch === "," && depth === 0) {
      parts.push(text.slice(at, i));
      at = i + 1;
    }
  }
  parts.push(text.slice(at));
  return parts.map((s) => s.trim()).filter(Boolean);
}

/**
 * A Rust argument type, in TypeScript.
 *
 * Only the shapes a command's argument actually uses get a concrete spelling;
 * anything else is `unknown`, which still checks the key name and makes the
 * value hand-written at the call site rather than guessed here.
 */
function tsType(rust) {
  const t = rust.trim();
  if (t === "String" || t === "&str" || t === "SegmentId") return "string";
  if (/^(u8|u16|u32|u64|usize|i8|i16|i32|i64|isize|f32|f64|PaneId)$/.test(t)) return "number";
  if (t === "bool") return "boolean";
  const option = /^Option\s*<\s*([\s\S]*)\s*>$/.exec(t);
  if (option) return `${tsType(option[1])} | null`;
  const vec = /^Vec\s*<\s*([\s\S]*)\s*>$/.exec(t);
  if (vec) return `(${tsType(vec[1])})[]`;
  const tuple = /^\(\s*([\s\S]*)\s*\)$/.exec(t);
  if (tuple) return `[${splitTop(tuple[1]).map(tsType).join(", ")}]`;
  return "unknown";
}

/** The registry facts, checked for the emptiness a stale artefact hides. */
function read() {
  let facts;
  try {
    facts = JSON.parse(readFileSync(FACTS, "utf8"));
  } catch (e) {
    console.error(
      `cannot read ${FACTS}: ${e.message}\n` +
        "Regenerate it with GIRSA_BLESS=1 cargo test --lib the_committed_services_are_this_crates_services",
    );
    process.exit(1);
  }
  const services = Array.isArray(facts.services) ? facts.services : [];
  if (services.length === 0) {
    console.error(
      `read 0 services out of ${FACTS}\n` +
        "Regenerate it with GIRSA_BLESS=1 cargo test --lib the_committed_services_are_this_crates_services",
    );
    process.exit(1);
  }
  const names = new Set();
  for (const service of services) {
    if (!/^[a-z][a-z0-9_]*$/.test(service.name)) {
      console.error(`bad service name in ${FACTS}: ${JSON.stringify(service.name)}`);
      process.exit(1);
    }
    if (names.has(service.name)) {
      console.error(`twice in ${FACTS}: ${service.name}`);
      process.exit(1);
    }
    names.add(service.name);
    for (const param of service.params) {
      if (!/^[a-z][a-z0-9_]*$/.test(param.name)) {
        console.error(`bad param name on ${service.name}: ${JSON.stringify(param.name)}`);
        process.exit(1);
      }
    }
  }
  return services;
}

/** One line of the runtime table, with the wire keys already computed. */
function defRow(service) {
  const params = service.params
    .map(
      (p) =>
        `{ name: ${JSON.stringify(p.name)}, key: ${JSON.stringify(keyOf(p.name))}, ` +
        `optional: ${p.optional}, rust: ${JSON.stringify(p.rust)} }`,
    )
    .join(", ");
  return (
    `  { name: ${JSON.stringify(service.name)}, family: ${JSON.stringify(service.family)}, ` +
    `params: [${params}] },`
  );
}

function argsType(service) {
  if (service.params.length === 0) return "{}";
  const rows = service.params.map((p) => {
    const key = keyOf(p.name);
    const name = /^[A-Za-z_$][A-Za-z0-9_$]*$/.test(key) ? key : JSON.stringify(key);
    const type = tsType(p.rust);
    if (p.optional) return `    ${name}?: ${type} | null;`;
    return `    ${name}: ${type};`;
  });
  return `{\n${rows.join("\n")}\n  }`;
}

function svcMethod(service) {
  if (service.params.length === 0) {
    return (
      `  ${service.name}: (): ServiceRequest => ` +
      `({ name: ${JSON.stringify(service.name)}, args: {} as Record<string, unknown> }),`
    );
  }
  return (
    `  ${service.name}: (args: ServiceArgs[${JSON.stringify(service.name)}]): ServiceRequest => ` +
    `({ name: ${JSON.stringify(service.name)}, ` +
    `args: args as unknown as Record<string, unknown> }),`
  );
}

function emit(services) {
  const union = services.map((s) => JSON.stringify(s.name)).join(" | ");
  const defs = services.map(defRow).join("\n");
  const args = services.map((s) => `  ${JSON.stringify(s.name)}: ${argsType(s)};`).join("\n");
  const methods = services.map(svcMethod).join("\n");
  return `// Generated by app/tools/emit-services.mjs from app/src-tauri/services.gen.json,
// which app/src-tauri/src/services.rs serialises out of its SERVICES table.
// Do not edit by hand: run \`node tools/emit-services.mjs\`.
// \`node tools/commands.mjs\` fails when this file and the registry disagree.
//
// One source for the Rust–TypeScript command pairing: a command moved onto the
// registry loses its \`#[tauri::command]\` declaration and its name and argument
// keys appear here as types and as \`svc\` methods. A name or key that drifts
// from the Rust facts is a \`tsc\` error at the call site, not a click that
// throws a runtime \`invalid args\`.

/** Every command the window reaches through \`girsa_call\`. */
export type ServiceName = ${union};

export interface ServiceParam {
  /** The Rust parameter name, as \`service!\` declares it. */
  readonly name: string;
  /** The camelCase key Tauri puts on the wire and the window passes. */
  readonly key: string;
  readonly optional: boolean;
  /** The Rust type, so the generated argument type is not guessed. */
  readonly rust: string;
}

export interface ServiceDef {
  readonly name: ServiceName;
  readonly family: string;
  readonly params: readonly ServiceParam[];
}

export const SERVICES: readonly ServiceDef[] = [
${defs}
];

/** One object per service: the keys the window may pass, typed. */
export interface ServiceArgs {
${args}
}

/** One call to a registry service, ready for \`call()\`. */
export interface ServiceRequest {
  readonly name: ServiceName;
  readonly args: Record<string, unknown>;
}

/**
 * The typed constructors. \`call<T>(svc.split({ pane, axis, slug, follow }))\`
 * checks both the service name and every argument key against the facts.
 */
export const svc = {
${methods}
} as const;
`;
}

const services = read();
const built = emit(services);

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  if (process.argv.includes("--check")) {
    let have = "";
    try {
      have = readFileSync(OUT, "utf8");
    } catch {
      /* a missing generated file is stale */
    }
    if (have !== built) {
      console.error(
        "src/services.gen.ts is stale — regenerate with:\n  node tools/emit-services.mjs",
      );
      process.exit(1);
    }
    console.log("services up to date");
  } else {
    writeFileSync(OUT, built);
    console.log("wrote src/services.gen.ts");
  }
}
