# Updating Girsa itself, offline, from a USB stick

Girsa's library updates from a folder brought by hand — see
[`the-libraries.md`](the-libraries.md#the-assets-a-release-publishes) — and so
does the application. This page is how the application update is signed,
carried, verified and handed to the platform's installer.

Nothing here fetches anything. The update is a folder somebody put on a stick;
the build checks it against a public key compiled into the application and
refuses it unless every check passes. The one gesture is a person running
`girsa-update` (or pressing the button the window will have — see
[`not-yet.md`](not-yet.md)).

## What is in the folder

Three files for the platform being updated, flat in one folder:

| file | what it is |
|---|---|
| `girsa-update-<target>.json` | the manifest: version, platform, installer name, installer sha256 |
| `girsa-update-<target>.json.sig` | 128 hex characters: the Ed25519 signature over the manifest's exact bytes |
| the installer the manifest names | e.g. `Girsa_0.2.0_x64-setup.exe`, `Girsa_0.2.0_aarch64.dmg`, `Girsa_0.2.0_amd64.AppImage` |

`<target>` is the release workflow's platform slug: `windows-x86_64`,
`macos-arm64` or `linux-x86_64`. A stick carrying another platform's files is
refused by name, not misread.

The manifest looks like this:

```json
{
  "format": 1,
  "version": "0.2.0",
  "target": "linux-x86_64",
  "file": "Girsa_0.2.0_amd64.AppImage",
  "sha256": "…64 lowercase hex characters…"
}
```

The signature is over the manifest bytes, so the version, the platform and the
installer's hash are signed together. A signature over a version alone could be
moved from one file to another; this one cannot.

## Running it

```sh
girsa-update /media/usb/girsa --check   # every check, nothing launched
girsa-update /media/usb/girsa           # verify, then hand to the platform installer
```

`--check` verifies the signature, the manifest's format, the platform, that the
manifest's version is **strictly newer** than the version running, that the
file name is a plain name in the folder, that the extension is one this
platform's installer opens, and that the installer's SHA-256 is the one the
signed manifest names. It prints the version, platform and installer it would
hand over and launches nothing. Without `--check` the same checks run and then
the platform's own installer is started:

| target | extension | what is started |
|---|---|---|
| `windows-*` | `.msi` | `msiexec /i <installer>` |
| `windows-*` | `.exe` (NSIS) | the installer itself |
| `macos-*` | `.dmg`, `.pkg` | `open <installer>` |
| `linux-*` | `.deb`, `.AppImage` | `xdg-open <installer>` |

Girsa writes nothing to the system itself; the platform installer does the
installing. If it cannot be started, the refusal names the command to run by
hand.

The corpus tools archive a release publishes (`girsa-tools-<platform>`) carries
`girsa-update` beside `girsa-companions` and the rest. Build it from source
with:

```sh
cargo run -p girsa-app --bin girsa-update -- /media/usb/girsa --check
```

## Why an unsigned update is not a fallback

An updater that ran whatever a stick held would be the worst thing in the
application. So there is no *trust anything* setting:

- With **no public key compiled into the build** (`RELEASE_PUBLIC_KEY_HEX` is
  empty in `crates/girsa-app/src/update.rs`), every folder is refused before a
  byte is read, and the refusal says there is no release signing key compiled
  in. This checkout ships with no key, so `girsa-update` refuses everything and
  says so.
- A manifest whose signature does not verify against the compiled-in key is
  refused **before** it is parsed. It is untrusted input until the signature
  says otherwise.
- A manifest for another platform, an older or equal version, a file name that
  leaves the folder, an extension the platform does not install, or bytes whose
  hash is not the signed one are each refused with a sentence naming what
  failed.

The cryptography is not this repository's: Ed25519 verification and SHA-256 are
`ring` (already in the tree through `rustls`). The signing tool uses Node's
`crypto`. The tests generate a throwaway key inside each test; no private key
is generated, stored or committed by this repository.

## Creating the release key — the owner's steps

Do this once. The private key belongs in the CI secret and nowhere in the
repository; the public key belongs in one line of source.

1. Create an Ed25519 private key on your own machine (not in the checkout):

   ```sh
   openssl genpkey -algorithm ed25519 -out ~/girsa-release-key.pem
   chmod 600 ~/girsa-release-key.pem
   ```

   Back it up somewhere safe. It is the only key that can sign a Girsa release
   the application will accept.

2. Read the 32-byte seed as 64 hex characters — this is the **secret**:

   ```sh
   openssl pkey -in ~/girsa-release-key.pem -outform DER | tail -c 32 | xxd -p -c 64
   ```

3. Put that hex string in the GitHub Actions repository secret
   **`GIRSA_RELEASE_SIGNING_KEY`** (Settings → Secrets and variables → Actions).
   The release workflow (`bundle` in `.github/workflows/ci.yml`) reads it to
   sign each platform's installer and **fails a tag release if it is missing**
   rather than cutting a release with no signed update. A PEM PKCS#8 value
   works there too, if you prefer the key file's contents.

4. Derive the 64-character **public** key hex from the private key:

   ```sh
   GIRSA_RELEASE_SIGNING_KEY="$(cat ~/girsa-release-key.pem)" \
     node girsa/tools/sign-release.mjs --public-key
   ```

   (or pass the seed hex from step 2 instead of `cat`).

5. Paste that hex between the quotes in `RELEASE_PUBLIC_KEY_HEX` in
   `girsa/crates/girsa-app/src/update.rs`, and commit. That is the public key
   every future build compiles in.

6. Tag a release (`v0.2.0`, say). The release workflow builds the installers,
   runs `tools/sign-release.mjs` for each platform's installer, and attaches
   `girsa-update-<target>.json` and `girsa-update-<target>.json.sig` to the
   release beside the installer, the tools archive and the shell binary.

Until step 5 is done, the application's updater refuses everything and says
why; that is the intended state, not a defect.

**Rotation.** A new key means a new secret and a new line of source. A build
carrying the old key refuses a release signed with the new one, so the release
that rotates the key must be installed the old way (the download page, or a
release signed with the old key whose manifest points at the installer signed
with the new one — the current manifest format does not express that chain, so
install the rotating release by hand).

## A folder the updater refuses

| It said | What to do |
|---|---|
| `this build has no release signing key compiled in …` | no public key has been configured in `RELEASE_PUBLIC_KEY_HEX` (see the owner's steps above). Nothing was installed and nothing was read |
| `there is no update for <target> in <folder>: expected girsa-update-<target>.json and its .sig beside it` | the folder has no manifest for this platform. Copy all three files for it, not another platform's |
| `the update manifest for <target> is not signed by the key compiled into this build` | the manifest was changed after signing, damaged on the stick, or signed by another key. Copy it again; it is not installed |
| `the update is for <offered>, and this is <here>` | another platform's manifest. Use the one named for this build's target |
| `the update is version <offered>, which is not newer than the running <running>` | the stick is the version already installed or older. Nothing was installed |
| `<file> is not the file the signed manifest names: expected sha256 … got …` | the installer's bytes are not the ones that were signed — a truncated copy or a different file. Copy it again |
| `the manifest names <file>, and it is not in <folder>` | the manifest is there but the installer is not. Put it beside the manifest |
| `<file> is not an installer this platform opens …` | the manifest names an extension this platform does not install (for example a `.exe` on Linux) |
| `could not hand <installer> to <program> … Run it by hand: …` | the platform's opener is missing or refused to start; the sentence names the command to run yourself |
