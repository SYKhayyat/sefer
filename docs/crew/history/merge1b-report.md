# Merge plan step 1 — report

**FIXED.** Branch `merge` in ~/sefer-merge, tree clean. No UI changes.

## Commits

From the earlier runs (reviewed, kept):
- 27be2724 Depend on sefer-crates by path inside the one source tree
- 15daa1b6 Run Ksav's, Girsa's and sefer-crates' jobs from one root CI
- 6ae6655a Fence the manifest, CI and documentation rules in the merged tree
- f5073e17 Point the NixOS CI job, the dependents check and the docs at the merged tree
- d5799140 Correct the CI and release comments that still said the shared crates are pinned by commit

This run:
- edfd4da1 Finish pointing the remaining prose at the one tree (.gitignore comment, Girsa's record of its layout, sefer-crates ONBOARDING, dependents-script message)
- 320deb44 Say in the last two Girsa pages that the packet check reads Ksav inside this repository (coverage-manifest Ksav-interop row, CONTRIBUTING, check-ksav-fixture wording)
- 432512cb Point the last workflow mentions in Girsa's flake and docs at the root CI that now exists

## Section 1, item by item

1. **sefer-crates by path, not by git + rev.**
   - Manifests: `ksav/engine/Cargo.toml` (girsa-hebrew, girsa-source, girsa-ksav, girsa-post, girsa-ref), `ksav/app/src-tauri/Cargo.toml` (girsa-post), `girsa/Cargo.toml` workspace table (girsa-source, girsa-ref, girsa-hebrew, girsa-cite, girsa-ksav, girsa-post) all use `path = ".../sefer-crates/crates/<name>"`, exact `=0.5.6` kept beside the path. No `git =` / `rev =` remains in any manifest.
   - Lock files: `girsa/Cargo.lock`, `ksav/engine/Cargo.lock`, `ksav/app/src-tauri/Cargo.lock`, `ksav/wasm/Cargo.lock` all have the `sefer-crates` git source lines removed and the path packages recorded; no lock file contains `sefer-crates`.
   - Callers vs the newer crates: `sefer-crates/crates` at HEAD is byte-identical to Girsa's 7d64cba pin. From Ksav's 826ec5ad pin the only code change is additive girsa-ref API (`is_section_word`, `resolve_labels_as_names`, private `Reading`), plus docs/toolchain. No caller adaptation was needed, and **no crate behaviour was changed**.
   - Rev assertions updated: Girsa `crates/girsa-app/tests/manifests.rs` (asserts path inside the repo, no git/rev, lock records path entries), Ksav `engine/tests/manifests.rs` (same for Ksav's two manifests and three locks), Ksav app `test/{aptdeps,docfacts,gate,prohibitions,skips,toolchain}.test.mjs` (root CI filtering for Ksav's jobs, its own pages and sources). Tools/config updated: `girsa/tools/check-ksav-fixture.sh`, `girsa/tools/check-dependents.sh` (in sefer-crates), `girsa/tools/nixos-ci.sh`, `girsa/tools/verify.mjs` comment, `.cargo/config.toml.example`, `.gitignore`, `girsa/.cargo/config.toml` comment. Docs corrected: root README, `ksav/README.md`, `ksav/DESIGN.md`, `docs/girsa.md`, `girsa/HANDOFF.md`, `girsa/docs/troubleshooting.md`, `girsa/docs/coverage.md`, `girsa/docs/record/{the-shape-of-it,building-and-checking}.md`, `girsa/CONTRIBUTING.md`, `girsa/tools/coverage-manifest.json`, `sefer-crates/README.md`, `sefer-crates/docs/{ONBOARDING,TROUBLESHOOTING}.md`. No `deny.toml` exists in any of the three trees; `flake.nix` files assert no rev.
2. **One root CI.** `.github/workflows/ci.yml` holds 19 jobs; `girsa/.github` and `sefer-crates/.github` deleted. Root `deploy.yml` unchanged; `release.yml` comments corrected only (its paths never broke — Ksav's tree stayed at the repository root, so its `ksav/...` paths are unchanged).
   - Before (3 workflows): Ksav 11 jobs — `app` (editor), `engine`, `latex`, `fmt`, `macos` (engine on macOS), `windows` (engine on Windows), `wasm` (browser engine matrix browser/browser-slow), `acceptance` (assembled app), `emacs`, `emacs-current`, `desktop` (shell). Girsa 6 jobs — `rust` (cargo build/test/clippy/fmt, commands + gates fences with self-tests, packet fixture check, shortcut-card check), `licences` (3-platform matrix notices), `shell` (npm ci/test/eyes/build, shell cargo check/clippy/fmt/test --lib), `nixos` (docker nixos/nix + nixos-ci.sh + window screenshot artifact), `macos` (cargo test, npm ci/build, shell cargo check), `bundle` (installers + corpus tools, 3 platforms). sefer-crates 2 jobs — `crates` (cargo build/test/clippy/fmt), `dependents` (`tools/check-dependents.sh`).
   - After (1 workflow, 19 jobs): the 11 Ksav jobs unchanged at `./ksav`; Girsa's 6 under `working-directory: girsa` (its macOS job renamed `girsa-macos`; bundle paths `girsa/...`; nixos mounts the whole repository at `/w` and runs `-w /w/girsa`); sefer-crates' 2 under `working-directory: sefer-crates`. Every check from the three workflows is present; cross-repo `actions/checkout` steps are gone (one checkout), and the packet-fixture and dependents checks now read the trees inside this repository.
3. **Subdirectory assumptions.** Girsa's manifest/doc tests resolve the git root with `git rev-parse --show-toplevel` (fallback: parent directory without `.git`) and read the root `.github/workflows/ci.yml`; `check-ksav-fixture.sh` and `check-dependents.sh` resolve `../ksav` / `../girsa` in the merged layout and the old sibling layout when run stand-alone; `nixos-ci.sh` and the nixos job operate in `/w/girsa` with the repo root beside it; Girsa's `notices.mjs` `git ls-files` (run from `girsa/`) already yields Girsa-relative paths. No hooks assumed a root.

## Gate — what ran and the result

All logs in `~/.cache/ksav-crew/pi/`:

- **sefer-crates**: `cargo fmt --all -- --check` ok (this run); `cargo clippy --all-targets --all-features -- -D warnings` ok and `cargo test` ok (merge1b-crates.log, run after the last code commit; all unit/integration/doc tests passed).
- **ksav/engine**: `cargo fmt --check` ok (this run); `cargo clippy --all-targets -- -D warnings` ok and `cargo test` ok (merge1b-ksavengine.log, every integration binary and doc test passed); `cargo test --test manifests` re-run green after the later doc commits (merge1b-enginemanifests.log, 5 passed).
- **ksav/app**: `npx tsc --noEmit` ok; `node test/run.mjs` **215 files · 16,916 passed, 0 failed** (merge1b-ksavapp4.log, run this session with `KSAV_CHROMIUM=/nix/store/b3zm...-chromium-151.../bin/chromium` — the Playwright-managed browser cannot start on this NixOS box; `node_modules` is an untracked symlink to ~/ksav/ksav/app/node_modules).
- **girsa**: `nix develop` + `node tools/verify.mjs` → **"✓ the gate is green — 20 of 20"** (merge1b-girsa.log): build, test, clippy, fmt, shell clippy, shell fmt, types, window tests, coverage, commands, mutation self-test, offline (+self-test), shape (+self-test), notices (+self-test), resolver, eyes. The verify.mjs process from the previous run was still alive and was allowed to finish rather than duplicated. After the later doc-only commits, the doc/manifest tests were re-run green (merge1b-girsa-docs.log, 60 tests across 5 binaries: manifests 27, documentation 11, numbers 5, shelf order 8/9, rules 9 — all 0 failed) and `node tools/check-coverage.mjs` is green.

Not run (not part of the stated gate): `cargo test --release -- --ignored` in Girsa (needs the 2.2 GB corpus), `sefer-crates/tools/check-dependents.sh` end-to-end (builds both apps; it is the CI `dependents` job), and the CI workflows themselves (no push). The previous run's logs and this run's re-runs cover every command the gate names.

Notes: `girsa/flake.lock` and `girsa/app/dist`, `ksav/app/dist`, `node_modules` are ignored/untracked and not committed. Disk was checked before each build (never below ~110 GB free; no `cargo clean`, no `pkill`). Other sessions were building in sibling worktrees; our cargo runs used `flock ~/.cache/ksav-crew/build.lock` and `CARGO_TARGET_DIR=~/.cache/ksav-crew/target-merge` (Girsa: `target-girsa`).

## What is left

Nothing in section 1. Steps 2-5 of the merge plan are out of scope for this task.
