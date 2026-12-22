#!/usr/bin/env node
// Sign a Girsa installer for the offline updater (`girsa-update`).
//
//     GIRSA_RELEASE_SIGNING_KEY=… node tools/sign-release.mjs \
//       --installer <installer> --target <slug> --out <folder>
//
// Writes `girsa-update-<slug>.json` and `girsa-update-<slug>.json.sig` into
// <folder>. The manifest carries the product version, the platform slug, the
// installer's file name and its sha256; the signature is Ed25519 over the
// manifest's exact bytes, so the version and platform cannot be edited after
// signing and the installer cannot be swapped for another file. `girsa-update`
// reads both files with the public key compiled into the application.
//
// # The key
//
// GIRSA_RELEASE_SIGNING_KEY is the release signing key, read from the CI secret
// of the same name and never written anywhere in this repository. It is either
// the 64 hex characters of the 32-byte Ed25519 seed or the PEM PKCS#8 private
// key. `--public-key` prints the 64-character public key hex to paste into
// RELEASE_PUBLIC_KEY_HEX in crates/girsa-app/src/update.rs:
//
//     GIRSA_RELEASE_SIGNING_KEY=… node tools/sign-release.mjs --public-key
//
// docs/updating-the-app.md has the owner's steps for creating the key with
// openssl. This tool only signs with a key that already exists; it never
// creates one.
//
// The signing is Node's own `crypto` (Ed25519, raw 64-byte signature), not a
// hand-written construction. What is written here is the PKCS#8 wrapper around
// a raw seed — the twelve-byte header RFC 8410 names — so a CI secret can be
// the seed hex rather than a multi-line PEM.

import { createHash, createPrivateKey, createPublicKey, sign } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const ROOT = resolve(HERE, "..");

/** The manifest format `girsa-update` reads. */
const FORMAT = 1;

/**
 * PKCS#8 v1 DER prefix for an Ed25519 private key (RFC 8410): a SEQUENCE
 * holding version 0, the Ed25519 OID 1.3.101.112, and an OCTET STRING that
 * wraps the 32-byte seed OCTET STRING. The seed is appended to this.
 */
const ED25519_PKCS8_PREFIX = Buffer.from(
  "302e020100300506032b657004220420",
  "hex",
);

const USAGE = `usage: node tools/sign-release.mjs --installer <file> --target <slug> --out <folder> [--version <v>]
       node tools/sign-release.mjs --public-key

  --installer  the installer to sign; its sha256 and file name go in the manifest
  --target     the platform slug, e.g. windows-x86_64, macos-arm64, linux-x86_64
  --out        the folder to write girsa-update-<slug>.json and its .sig into
  --version    the application version; defaults to app/src-tauri/tauri.conf.json
  --public-key print the public key hex for RELEASE_PUBLIC_KEY_HEX and exit

GIRSA_RELEASE_SIGNING_KEY must hold the private key: 64 hex characters (the
32-byte Ed25519 seed) or a PEM PKCS#8 private key.`;

function die(message, code = 1) {
  console.error(`sign-release: ${message}`);
  process.exit(code);
}

function option(argv, name) {
  const at = argv.indexOf(name);
  if (at < 0) return null;
  const value = argv[at + 1];
  if (value === undefined || value.startsWith("--")) {
    die(`${name} takes a value`, 2);
  }
  return value;
}

/** The private key from the environment, in whichever spelling it was given. */
function privateKey() {
  const raw = (process.env.GIRSA_RELEASE_SIGNING_KEY ?? "").trim();
  if (!raw) {
    die(
      "GIRSA_RELEASE_SIGNING_KEY is not set. Create the release key and put " +
        "it in the CI secret of that name — see docs/updating-the-app.md. " +
        "Nothing was signed.",
    );
  }
  const text = raw.replace(/\\n/g, "\n");
  if (text.includes("BEGIN")) {
    try {
      return createPrivateKey(text);
    } catch (error) {
      die(`GIRSA_RELEASE_SIGNING_KEY is not a private key PEM: ${error.message}`);
    }
  }
  const hex = text.replace(/\s+/g, "");
  if (!/^[0-9a-fA-F]{64}$/.test(hex)) {
    die(
      "GIRSA_RELEASE_SIGNING_KEY has to be 64 hex characters (the 32-byte " +
        "Ed25519 seed) or a PEM PKCS#8 private key",
    );
  }
  const der = Buffer.concat([ED25519_PKCS8_PREFIX, Buffer.from(hex, "hex")]);
  try {
    return createPrivateKey({ key: der, format: "der", type: "pkcs8" });
  } catch (error) {
    die(`GIRSA_RELEASE_SIGNING_KEY is not an Ed25519 seed: ${error.message}`);
  }
}

/** The raw 32-byte Ed25519 public key, hex, from a private key. */
function publicKeyHex(key) {
  const spki = createPublicKey(key).export({ format: "der", type: "spki" });
  return spki.subarray(spki.length - 32).toString("hex");
}

const argv = process.argv.slice(2);
if (argv.includes("--help") || argv.includes("-h")) {
  console.log(USAGE);
  process.exit(0);
}
if (argv.includes("--public-key")) {
  console.log(publicKeyHex(privateKey()));
  process.exit(0);
}

const installer = option(argv, "--installer");
const target = option(argv, "--target");
const out = option(argv, "--out");
if (!installer || !target || !out) {
  console.error(USAGE);
  process.exit(2);
}

let version = option(argv, "--version");
if (!version) {
  const conf = JSON.parse(
    readFileSync(join(ROOT, "app", "src-tauri", "tauri.conf.json"), "utf8"),
  );
  version = conf.version;
}
if (!version) {
  die("no version: pass --version or set a version in app/src-tauri/tauri.conf.json");
}

const key = privateKey();
const installerPath = resolve(installer);
const bytes = readFileSync(installerPath);
const sha256 = createHash("sha256").update(bytes).digest("hex");
const manifest = {
  format: FORMAT,
  version,
  target,
  file: basename(installerPath),
  sha256,
};
const manifestBytes = Buffer.from(`${JSON.stringify(manifest, null, 2)}\n`, "utf8");
const signature = sign(null, manifestBytes, key);
if (signature.length !== 64) {
  die(`the Ed25519 signature was ${signature.length} bytes, not 64`);
}

const outDir = resolve(out);
mkdirSync(outDir, { recursive: true });
const manifestName = `girsa-update-${target}.json`;
writeFileSync(join(outDir, manifestName), manifestBytes);
writeFileSync(join(outDir, `${manifestName}.sig`), `${signature.toString("hex")}\n`);
console.log(`${manifestName}: ${manifest.version} for ${manifest.target}, ${manifest.file}`);
console.log(`sha256 ${sha256}`);
console.log(`public key ${publicKeyHex(key)}`);
