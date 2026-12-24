# Girsa #21 item 4 — offline app update from a USB stick

**DONE** — the signed offline app update, the release signing step, the throwaway-key tests and the documentation are written and committed on `merge-g21`. Nothing was built or run (writer-only rules); `cargo fmt --all -- --check` and `node --check` on the edited `.mjs` files pass. No private key was generated, stored or committed.

## Commits

| commit | what |
|---|---|
| `b131256e` | `girsa-app: verify a signed offline app update against a compiled-in key (#21)` — `crates/girsa-app/src/update.rs`, `crates/girsa-app/src/bin/girsa-update.rs`, `lib.rs`, `Cargo.toml` (`ring`), `Cargo.lock` |
| `1b587493` | `release: sign the installer for the offline updater from a CI secret (#21)` — `tools/sign-release.mjs`, `.github/workflows/ci.yml` (`bundle` job) |
| `07b55eda` | `docs: the offline signed app update — the folder, the release key and the refusals (#21)` — `docs/updating-the-app.md` (new), `docs/tools.md`, `docs/the-libraries.md`, `docs/not-yet.md`, `docs/troubleshooting.md`, `docs/README.md`, `README.md` (bin count 17), `tools/offline-update.mjs`, `.comtai` |

`comtai#1` is closed in the docs commit. Nothing was pushed, no `gh`, no network, no subagents.

## What was built

**`girsa_app::update`** (`girsa/crates/girsa-app/src/update.rs`, compiled into the shell through the `girsa-app` dependency):

- **Ed25519 verification with `ring` 0.17** (already in `girsa/Cargo.lock` through `rustls`; only named as a direct dependency — no second crypto stack, no hand-written cryptography). SHA-256 is `ring::digest` too.
- **Compiled-in key:** `pub const RELEASE_PUBLIC_KEY_HEX: &str = "";` — empty in this checkout. `decode_key` refuses `NoKey` *before reading any file*, with the sentence: `this build has no release signing key compiled in (RELEASE_PUBLIC_KEY_HEX is empty), so every update is refused and nothing was installed`. A malformed configured key is refused as `BadKey`.
- **Folder layout (flat):**
  - `girsa-update-<target>.json` — `{ "format": 1, "version": "0.2.0", "target": "linux-x86_64", "file": "Girsa_0.2.0_amd64.AppImage", "sha256": "<64 hex>" }`
  - `girsa-update-<target>.json.sig` — 128 hex characters (64 raw Ed25519 signature bytes) over the manifest's exact bytes.
  - the installer named by `file`.
- **Checks in order** (`verify_in` → private `verify_from`, so callers outside the module can only use the compiled-in key and `current_target()`):
  1. key present and 32 bytes (else `NoKey` / `BadKey`, before reading anything);
  2. signature over the manifest bytes verified **before** parsing the manifest (else `BadSignature`);
  3. manifest format must be `1` (`UnknownFormat`);
  4. `target` must equal `current_target()` — `windows-x86_64`, `macos-arm64`, `macos-x86_64`, `linux-x86_64`, `linux-aarch64` (`WrongTarget`);
  5. `version` must be **strictly newer** than running, using `girsa_app::newer::is_newer` (`NotNewer`), so older/equal/non-numeric versions are refused;
  6. `file` must be a plain name in the folder — no `/`, `\`, `:`, `.`, `..` (`UnsafeFile`);
  7. extension must be one this platform installs: Windows `.exe`/`.msi`, macOS `.dmg`/`.pkg`, Linux `.deb`/`.appimage` (case-insensitive) (`WrongKind`);
  8. installer must exist (`MissingInstaller`) and its SHA-256 must equal the signed `sha256` (`HashMismatch`, naming expected and got).
- **Hand-off** (`apply_in`, or `apply_from`-style split via `launch_command`, testable without spawning): Windows `.msi` → `msiexec /i <path>`; `.exe` → run the installer; macOS `.dmg`/`.pkg` → `open <path>`; Linux `.deb`/`.AppImage` → `xdg-open <path>`. If the opener cannot be started, `Handoff` names the exact command to run by hand. Girsa itself writes nothing to the system.
- **Version read without drift:** `app_version()` parses `app/src-tauri/tauri.conf.json` included with `include_str!` at compile time (same number as the shell's `env!("CARGO_PKG_VERSION")`, held equal by `manifests.rs::the_version_is_the_same_number_everywhere`).
- **`girsa-update` binary** (`crates/girsa-app/src/bin/girsa-update.rs`): `girsa-update <folder> [--check]`; uses `girsa_plain::argv`; `--check` verifies and launches nothing; exit 1 on a refusal (printed sentence), exit 2 on wrong invocation. Built into the release tools archive by the `bundle` job.

**Signing** (`girsa/tools/sign-release.mjs`): Node `crypto` Ed25519 (established; no own crypto). Reads `GIRSA_RELEASE_SIGNING_KEY` as either 64 hex chars (the 32-byte seed, wrapped with the RFC 8410 PKCS#8 prefix) or a PEM PKCS#8 private key; signs the exact manifest bytes with `crypto.sign(null, …)`; writes `girsa-update-<target>.json` + `.json.sig`; `--public-key` prints the matching 64-hex public key. Never creates a key.

**Release workflow** (`.github/workflows/ci.yml`, `bundle` job — the Girsa release job; there is no separate Girsa release.yml):
- builds `girsa-update` and puts it in `tools-out/` (the tools archive);
- on a `v*` tag, new step **“Sign the installer for the offline updater”** runs `node tools/sign-release.mjs --installer <msi/exe|dmg|AppImage> --target <matrix.slug> --out update-out` with `GIRSA_RELEASE_SIGNING_KEY: ${{ secrets.GIRSA_RELEASE_SIGNING_KEY }}`. A tag with no secret **fails the step** rather than cutting a release no updater can verify;
- `update-out/*` is uploaded as an artifact and attached to the GitHub release beside the bundles and tools archive (`gh release upload … girsa/update-out/*`).

**Tests** (inside `update.rs`, `#[cfg(test)]`, unrun): a throwaway key is generated in each test with `ring::rand::SystemRandom` + `Ed25519KeyPair::generate_pkcs8` (never stored), and the private helper is given that key/trusted platform so tests can exercise other platforms too. Tests cover: a valid newer signed update verifies; **no key refuses everything and the refusal says so**; malformed key; the configured constant is either empty or 32 bytes; manifest changed after signing; signature from another key; equal and older versions refused; another platform's manifest refused; missing manifest; installer bytes not the signed hash; file name escaping the folder; missing installer; wrong installer kind; and the exact hand-off command per platform (Linux/deb, Windows msi/exe, macOS dmg, wrong kind, unsupported target). No test launches an installer.

## What is unsure to compile / untested

- **Rust was not compiled** (writer-only rule). `cargo fmt --all -- --check` passes. Read real signatures in the cached `ring-0.17.14` source before using `UnparsedPublicKey::new(&ED25519, …)`, `Ed25519KeyPair::generate_pkcs8/from_pkcs8/sign/public_key`, `digest(&SHA256, …)`; the code uses no `unwrap`/`expect` outside tests and no `mut` that is unused. Most likely places for a compile error if any: the move of `release.file`/`release.sha256` into error structs on diverging branches in `verify_from` (reviewed as valid flow-sensitive moves), `include_str!` path resolution (`../../../app/src-tauri/tauri.conf.json` from `crates/girsa-app/src/update.rs`), and the `matches!(&refused, … { offered, running } if offered.as_str() == …)` patterns in tests.
- **`girsa/Cargo.lock` was hand-updated** by adding `"ring",` to the `girsa-app` package's dependency list (ring 0.17.14 is already a locked package via rustls). Cargo will confirm or rewrite this on the next build; no new crate should be downloaded.
- **`sign-release.mjs` was syntax-checked with `node --check` only**, not executed; the seed-hex → PKCS#8 DER prefix (`302e020100300506032b657004220420` + 32 bytes) and Node↔ring Ed25519 interop are standard but not run here. No key was generated to try it.
- **The CI workflow was not run or YAML-parsed** (no PyYAML here). The signing step's bash glob paths (`target/release/bundle/nsis/*.exe`, `.../dmg/*.dmg`, `.../appimage/*.AppImage`) match the existing `bundle` job's artifact globs; the `gh release upload` change assumes the release-attach step's cwd is the repo root (it has no `working-directory`), which matches the existing `girsa/target/...` globs.
- No real installer was handed off; no Windows/macOS/Linux platform test; no real release was signed. Tests use fake installer bytes and generated keys.
- Not changed: the Tauri command surface (no UI changes allowed) and the online “download and run” path (still refused by design).

## Exact steps the owner must take to create the key

Do this once on your own machine, not in the checkout. The private key must never be committed; the public key goes into one line of source. Until step 4/5 the app refuses every update and says so.

```sh
# 1. Create the Ed25519 release key (keep it safe, chmod 600)
openssl genpkey -algorithm ed25519 -out ~/girsa-release-key.pem
chmod 600 ~/girsa-release-key.pem

# 2. The secret value: the 32-byte seed as 64 hex chars
openssl pkey -in ~/girsa-release-key.pem -outform DER | tail -c 32 | xxd -p -c 64
```

3. In GitHub: repository **Settings → Secrets and variables → Actions → New repository secret**, name **`GIRSA_RELEASE_SIGNING_KEY`**, value = the 64-hex line from step 2 (the PEM file contents also work, if you prefer). This is what the release `bundle` job reads; a `v*` tag release fails at the signing step if the secret is absent.

4. Derive the **public** key hex (either form of the env var works):

```sh
GIRSA_RELEASE_SIGNING_KEY="$(cat ~/girsa-release-key.pem)" \
  node girsa/tools/sign-release.mjs --public-key
# or: GIRSA_RELEASE_SIGNING_KEY=<the 64-hex seed from step 2> node girsa/tools/sign-release.mjs --public-key
```

5. Paste the printed 64-character hex between the quotes in `pub const RELEASE_PUBLIC_KEY_HEX: &str = "";` in `girsa/crates/girsa-app/src/update.rs`, commit, and cut the next release (`git tag v0.2.0 && git push origin v0.2.0`, after bumping the version in the three places `manifests.rs` checks).

6. After that release, a USB stick folder holds the three files for a platform (the installer from the release, plus `girsa-update-<target>.json` and `.sig` from `update-out`, which are attached to the release). `girsa-update <folder> --check` verifies; `girsa-update <folder>` hands it to the platform installer. The existing `tools/offline-update.mjs` remains the library updater; the application update is `girsa-update`.

**Rotation:** a new key means a new secret and a new `RELEASE_PUBLIC_KEY_HEX`. A build carrying the old public key refuses a release signed with the new one; install the rotating release by hand (or via a release signed with the old key), because the manifest format does not chain keys.

## UI needed (for the single UI pass; not changed here)

Nothing in `girsa/app/src/` or `girsa/app/src-tauri/src/` was touched: the Tauri command surface, `api.ts`, the browser shim and `say.ts` are unchanged, so `tools/commands.mjs` stays green.

What the window needs is one explicit gesture in **Settings** beside the existing “Check for a newer version” row:

1. A button, e.g. **“Update from a USB stick / folder…”**, with a one-line explanation that it verifies a signed installer from a folder and never contacts the network.
2. Clicking it opens the existing `dialog:allow-open` folder picker (`tauri-plugin-dialog` is already a dependency and permission; the chosen path goes through a new Tauri command, like the semantic-lane folder picker).
3. A new `#[tauri::command(async)]` (e.g. `verify_update_from_folder(folder: String) -> Result<girsa_app::update::Release, String>` and/or `apply_update_from_folder(folder: String) -> Result<girsa_app::update::Applied, String>`) in `app/src-tauri/src/commands/updates.rs`, calling `girsa_app::update::verify_in(&folder, env!("CARGO_PKG_VERSION"))` / `apply_in(&folder, env!("CARGO_PKG_VERSION"))` and mapping `UpdateError` through `trouble::refuse(...)` (add a code for the update refusals, and sentences in `app/src/trouble.ts` + `say.ts`; the no-key refusal is the one a pre-key build shows and must be readable, not a generic failure). Adding a command also means registering it in `lib.rs` `generate_handler!`, adding the `call<T>` wrapper in `api.ts` (and the browser shim `case` label + `commands-manifest.json` handling) so `tools/commands.mjs` passes.
4. Show the verified `release.version` and `release.target` and the hand-off message (`applied.handed_to`) after verification, and the refusal sentence on failure; a confirm step before `apply_in` is sensible since it launches the platform installer. The installer takes over from there; Girsa does not restart itself.
5. No network strings or URLs are needed for this; the CSP and offline manifest need no change because the updater reads a local folder only.
