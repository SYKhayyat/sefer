// The rules the three builds have to keep, and the readers they are read with.
//
// The claims come from the merge plan (`decisions/2026-12-22-merge-plan.md`,
// step 2) and the proposal beside it:
//
//   girsa-only  links no typst or fonts
//   ksav-only   links no girsa corpus, search, lane or link
//   wasm        names no file system and no Girsa
//   both        links both sides, and runs with no corpus (the last is a
//               Rust test in `both/tests/no_corpus.rs`, not a tree rule)
//
// Every rule is a pure function over what `cargo tree` or the source walk
// reads, so `--self-test` can break one rule at a time without touching a
// manifest. `tools/builds.mjs` is the runner and the self-test.

/**
 * The crates that come from `sefer-crates/` and are shared by both
 * applications. They are not Girsa the library — they are the contract
 * between the two halves — so a `ksav-only` build containing them is right.
 */
export const SHARED = new Set([
  "girsa-alive",
  "girsa-cite",
  "girsa-hebrew",
  "girsa-ksav",
  "girsa-post",
  "girsa-ref",
  "girsa-source",
  // Merge-session's one settings/session schema, shared by Ksav's shell and
  // Girsa's app; named `ksav-settings` so neither side mistakes it for the
  // other application.
  "ksav-settings",
]);

/**
 * The one shared crate the browser build may contain.
 *
 * `girsa-hebrew` is pure character tables — no I/O, no Girsa application, and
 * the authority for what a Hebrew word boundary is in the speller the browser
 * runs (its own header in `ksav/engine/src/spell/hebrew.rs` says so). The other
 * six shared crates are native-only in `ksav/engine/Cargo.toml`; a wasm tree
 * that grew one of them back would be the leak this rule exists for.
 */
export const WASM_SHARED = new Set(["girsa-hebrew"]);

/** Crates that are Typst's engine or that bring a font stack with them. */
export const TYPST_OR_FONTS = [
  "typst",
  "typst-as-lib",
  "typst-assets",
  "typst-eval",
  "typst-html",
  "typst-ide",
  "typst-layout",
  "typst-library",
  "typst-macros",
  "typst-pdf",
  "typst-realize",
  "typst-svg",
  "typst-syntax",
  "typst-timing",
  "typst-utils",
  "krilla",
  "krilla-svg",
  "usvg",
  "resvg",
  "fontdb",
  "fontconfig",
  "fontconfig-parser",
  "font-kit",
  "syntect",
  "two-face",
];
// `ttf-parser` is deliberately not on that list: Girsa has it through `lopdf`,
// which parses the fonts embedded in a PDF to read its page count. It is a
// reader of somebody else's document, not a font this build carries or lays
// text with — and the asset half of the rule is checked separately, over every
// `.ttf`/`.otf`/`.woff` and every `include_bytes!` that names one.

/** The crate names in a `cargo tree --prefix none` output, sorted and unique. */
export function parseTree(text) {
  const names = new Set();
  for (const line of String(text).split(/\r?\n/)) {
    // `crate v1.2.3 (/path)` and `crate v1.2.3 (/path) (*)` are one crate.
    const m = /^([A-Za-z0-9_-]+) v\d/.exec(line.trim());
    if (m) names.add(m[1]);
  }
  return [...names].sort();
}

/** Why a `girsa-only` tree is wrong, or an empty list. */
export function ruleGirsaOnly(packages, fontAssets = []) {
  const bad = [];
  for (const name of packages) {
    if (
      TYPST_OR_FONTS.includes(name) ||
      name.startsWith("typst-") ||
      name.startsWith("typst_")
    ) {
      bad.push(`links \`${name}\`, which is Typst's engine or its fonts`);
    }
  }
  for (const asset of fontAssets) {
    bad.push(`carries a font asset (${asset}) in a build that should link no font`);
  }
  if (!packages.includes("girsa-shell") && !packages.includes("girsa-app")) {
    bad.push("the tree has neither girsa-shell nor girsa-app in it — wrong package selected?");
  }
  return bad;
}

/** Why a `ksav-only` tree is wrong, or an empty list. */
export function ruleKsavOnly(packages) {
  const bad = [];
  if (!packages.includes("ksav-engine")) {
    bad.push("the tree has no ksav-engine in it — wrong package selected?");
  }
  for (const name of packages) {
    if (!name.startsWith("girsa-")) continue;
    if (SHARED.has(name)) continue;
    bad.push(
      `links \`${name}\`, which is the Girsa application — ` +
        "the pen must not need the library to build",
    );
  }
  return bad;
}

/** Why a `wasm` tree (or the source that compiles for it) is wrong. */
export function ruleWasm(packages, sourceHits = []) {
  const bad = [];
  if (!packages.includes("ksav-wasm") || !packages.includes("ksav-engine")) {
    bad.push("the wasm tree has no ksav-wasm/ksav-engine in it — wrong package selected?");
  }
  for (const name of packages) {
    if (!name.startsWith("girsa-")) continue;
    if (WASM_SHARED.has(name)) continue;
    bad.push(
      `names \`${name}\` in the browser build — the wasm module may hold only ` +
        "girsa-hebrew, the shared character tables, and no Girsa application",
    );
  }
  for (const hit of sourceHits) {
    bad.push(
      `${hit.file}:${hit.at} names \`${hit.what}\` in a module the wasm target compiles`,
    );
  }
  return bad;
}

/** Why the combined build's tree is not both engines, or an empty list. */
export function ruleBoth(packages) {
  const bad = [];
  for (const need of [
    "girsa-app",
    "girsa-corpus",
    "girsa-search",
    "girsa-lane",
    "girsa-link",
    "ksav-engine",
    "typst",
  ]) {
    if (!packages.includes(need)) {
      bad.push(`the combined build does not link \`${need}\``);
    }
  }
  return bad;
}

// --------------------------------------------------------------- the source
//
// A dependency tree says which crates are compiled; it cannot say that one of
// our own modules reached for `std::fs` on a target that has no disk. This is
// the second half of the wasm fence, and it reads the modules that actually
// compile for `wasm32-unknown-unknown`, with `#[cfg(not(target_arch =
// "wasm32"))]` and `#[cfg(test)]` items elided.

/** Strip Rust comments while keeping every newline, so line numbers survive. */
export function stripComments(source) {
  const out = [];
  let i = 0;
  let inString = false;
  let quote = "";
  while (i < source.length) {
    const c = source[i];
    const next = source[i + 1];
    if (inString) {
      out.push(c);
      if (c === "\\") {
        out.push(next ?? "");
        i += 2;
        continue;
      }
      if (c === quote) inString = false;
      i += 1;
      continue;
    }
    if (c === '"' || c === "'") {
      // A lifetime `'a` is not a string literal; it has no closing quote near.
      if (c === "'" && /[A-Za-z_]/.test(next ?? "")) {
        out.push(c);
        i += 1;
        continue;
      }
      inString = true;
      quote = c;
      out.push(c);
      i += 1;
      continue;
    }
    if (c === "/" && next === "/") {
      while (i < source.length && source[i] !== "\n") {
        out.push(" ");
        i += 1;
      }
      continue;
    }
    if (c === "/" && next === "*") {
      let depth = 1;
      out.push("  ");
      i += 2;
      while (i < source.length && depth > 0) {
        if (source[i] === "/" && source[i + 1] === "*") {
          depth += 1;
          out.push("  ");
          i += 2;
        } else if (source[i] === "*" && source[i + 1] === "/") {
          depth -= 1;
          out.push("  ");
          i += 2;
        } else {
          out.push(source[i] === "\n" ? "\n" : " ");
          i += 1;
        }
      }
      continue;
    }
    out.push(c);
    i += 1;
  }
  return out.join("");
}

/** Whether a `#[cfg(...)]` line turns the item after it off for wasm. */
function cfgIsOffForWasm(line) {
  const m = /^\s*#\s*\[\s*cfg\s*\((.*)\)\s*\]\s*$/.exec(line.trim());
  if (!m) return false;
  const c = m[1].replace(/\s+/g, "");
  if (c.includes('not(target_arch="wasm32")')) return true;
  if (c === "test") return true;
  if (c.startsWith("all(test") || c.startsWith("test,")) return true;
  return false;
}

/** The index just past the item that starts after the attribute line `i`. */
function skipItemEnd(lines, i) {
  let j = i + 1;
  while (j < lines.length) {
    const t = lines[j].trim();
    if (t === "" || t.startsWith("#")) {
      j += 1;
      continue;
    }
    break;
  }
  if (j >= lines.length) return lines.length;
  let depth = 0;
  let seenBrace = false;
  let inString = false;
  let quote = "";
  for (let k = j; k < lines.length; k += 1) {
    const line = lines[k];
    for (let p = 0; p < line.length; p += 1) {
      const c = line[p];
      if (inString) {
        if (c === "\\") {
          p += 1;
          continue;
        }
        if (c === quote) inString = false;
        continue;
      }
      if (c === '"' || (c === "'" && !/[A-Za-z_]/.test(line[p + 1] ?? ""))) {
        inString = true;
        quote = c;
        continue;
      }
      if (c === "{") {
        seenBrace = true;
        depth += 1;
      } else if (c === "}") {
        depth -= 1;
        if (seenBrace && depth <= 0) return k + 1;
      }
    }
    if (!seenBrace && line.trim().endsWith(";")) return k + 1;
  }
  return lines.length;
}

/** The source with comments gone and wasm-off/test items blanked out. */
export function activeLines(source) {
  const lines = stripComments(source).split("\n");
  const out = lines.slice();
  let i = 0;
  while (i < lines.length) {
    if (cfgIsOffForWasm(lines[i])) {
      const end = skipItemEnd(lines, i);
      for (let k = i; k < end; k += 1) out[k] = "";
      i = end;
      continue;
    }
    i += 1;
  }
  return out;
}

const FORBIDDEN = [
  { what: "std::fs", re: /\bstd::fs\b/ },
  { what: "std::process", re: /\bstd::process\b/ },
  { what: "std::net", re: /\bstd::net\b/ },
  { what: "FileSystemResolver", re: /\bFileSystemResolver\b/ },
  { what: "std::env::current_exe", re: /\bstd::env::current_exe\b/ },
  { what: "std::env::current_dir", re: /\bstd::env::current_dir\b/ },
  // Any Girsa crate except the shared Hebrew character tables.
  { what: "a Girsa crate", re: /\bgirsa_(?!hebrew\b)[a-z_]+/ },
];

/** Every forbidden name in one file's wasm-active code. */
export function scanRustText(source, file) {
  const hits = [];
  const lines = activeLines(source);
  lines.forEach((line, i) => {
    for (const { what, re } of FORBIDDEN) {
      const m = re.exec(line);
      if (m) hits.push({ file, at: i + 1, what: m[0] || what });
    }
  });
  return hits;
}

/**
 * The Rust files of `ksav/engine` and `ksav/wasm` that compile for wasm.
 *
 * Follows `mod name;` declarations through `#[cfg]`-elided text, because a
 * module that is native-only is a different file from the one that is not and
 * reading all of `src/` would fail on `server.rs` for a reason that is the
 * opposite of a defect.
 */
export function wasmSources(root, readFile, exists) {
  const files = [];
  const seen = new Set();

  const visit = (file, name) => {
    const key = `${file}`;
    if (seen.has(key)) return;
    seen.add(key);
    files.push({ file, name });
    const active = activeLines(readFile(file));
    const text = active.join("\n");
    const base = file.endsWith("/mod.rs") || file.endsWith("/lib.rs")
      ? file.slice(0, file.lastIndexOf("/"))
      : file.slice(0, file.length - 3);
    for (const m of text.matchAll(/^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+([A-Za-z_][A-Za-z0-9_]*)\s*;/gm)) {
      const child = m[1];
      const flat = `${base}/${child}.rs`;
      const nested = `${base}/${child}/mod.rs`;
      if (exists(flat)) visit(flat, child);
      else if (exists(nested)) visit(nested, child);
    }
  };

  visit("ksav/engine/src/lib.rs", "ksav-engine");
  visit("ksav/wasm/src/lib.rs", "ksav-wasm");
  for (const file of [
    "sefer-crates/crates/girsa-hebrew/src/lib.rs",
  ]) {
    visit(file, "girsa-hebrew");
  }
  return files;
}

/** Every forbidden name in our own source that wasm compiles. */
export function scanWasmSources(root, readFile, exists) {
  const hits = [];
  for (const { file } of wasmSources(root, readFile, exists)) {
    hits.push(...scanRustText(readFile(file), file));
  }
  return hits;
}

// ------------------------------------------------------------ the wasm binary
//
// The source fence above is about our code. This one is about what the built
// module actually *imports*: a browser module must import no WASI or
// file-system function, and no import or export may name Girsa. A string
// literal in the data section is not an import — the engine's own refusal
// sentences say "Girsa" on purpose, telling a reader where the application is.

function leb(bytes, at) {
  let result = 0;
  let shift = 0;
  for (;;) {
    if (at >= bytes.length) throw new Error("truncated LEB128");
    const b = bytes[at];
    at += 1;
    result |= (b & 0x7f) << shift;
    if ((b & 0x80) === 0) break;
    shift += 7;
  }
  return [result >>> 0, at];
}

function wasmString(bytes, at) {
  const [len, after] = leb(bytes, at);
  const text = Buffer.from(bytes.slice(after, after + len)).toString("utf8");
  return [text, after + len];
}

function skipLimits(bytes, at) {
  const [flags, after] = leb(bytes, at);
  let p = after;
  let r = leb(bytes, p);
  p = r[1];
  if (flags & 1) {
    r = leb(bytes, p);
    p = r[1];
  }
  return p;
}

/** Read the import and export names out of a `.wasm` file. */
export function wasmNames(bytes) {
  if (bytes.length < 8 || bytes[0] !== 0x00 || bytes[1] !== 0x61 || bytes[2] !== 0x73 || bytes[3] !== 0x6d) {
    throw new Error("not a WebAssembly module (no \\0asm magic)");
  }
  const imports = [];
  const exports = [];
  let pos = 8;
  while (pos < bytes.length) {
    const id = bytes[pos];
    pos += 1;
    const [size, after] = leb(bytes, pos);
    const end = after + size;
    let p = after;
    if (id === 2) {
      let [count, at] = leb(bytes, p);
      p = at;
      for (let i = 0; i < count; i += 1) {
        const [module, a] = wasmString(bytes, p);
        const [field, b] = wasmString(bytes, a);
        p = b;
        const kind = bytes[p];
        p += 1;
        if (kind === 0 || kind === 4) p = leb(bytes, p)[1];
        else if (kind === 1) {
          p += 1; // element type
          p = skipLimits(bytes, p);
        } else if (kind === 2) p = skipLimits(bytes, p);
        else if (kind === 3) p += 2;
        imports.push({ module, field, kind });
      }
    } else if (id === 7) {
      let [count, at] = leb(bytes, p);
      p = at;
      for (let i = 0; i < count; i += 1) {
        const [name, a] = wasmString(bytes, p);
        p = a;
        p += 1; // kind
        p = leb(bytes, p)[1];
        exports.push({ name });
      }
    }
    pos = end;
  }
  return { imports, exports };
}

const FS_IMPORT = /(wasi|filesystem|file_system|(^|[._-])(fs|fd_read|fd_write|fd_close|fd_seek|path_open|read_file|write_file)([._-]|$))/i;

/** Why a wasm module breaks the rule, or an empty list. */
export function ruleWasmBinary(bytes) {
  const bad = [];
  let names;
  try {
    names = wasmNames(bytes);
  } catch (e) {
    return [`not a readable wasm module: ${e.message}`];
  }
  for (const { module, field } of names.imports) {
    const full = `${module}.${field}`;
    if (FS_IMPORT.test(module) || FS_IMPORT.test(field)) {
      bad.push(`imports \`${full}\`, which reads a file system`);
    }
    if (/girsa/i.test(full)) {
      bad.push(`imports \`${full}\`, which names Girsa`);
    }
  }
  for (const { name } of names.exports) {
    if (/girsa/i.test(name)) bad.push(`exports \`${name}\`, which names Girsa`);
    if (FS_IMPORT.test(name)) bad.push(`exports \`${name}\`, which names a file system`);
  }
  return bad;
}
