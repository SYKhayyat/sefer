# Girsa #21 — hash-verified library updates, daily cadence, offline updater

Worktree `~/.cache/ksav-crew/w-g21`, branch `merge-g21`.
Commit: `e75434e8` — `build-a-shelf: a refresh asks once, and an offline bundle is held to its provenance (#21)`.

Nothing was built, compiled or executed (writer-only rules): `rustfmt --check` on the edited test file passes; the JS was not run, so a runtime/syntax mistake is not ruled out by a run. Tests are written alongside the code and are unrun. No network was used, no library content/biographies/attributions were invented, and `sefer-crates` / Girsa's Source Packet code (#64) were not touched.

## Already in the tree before this task (skipped, not re-done)

- Archive hash verification before unpacking: `otzaria_latest.zip` is held to the sha256/size recorded when it was downloaded and to the release's `otzaria_release_provenance.json` (`#90`), and every zip entry is CRC-checked before extraction (verify-before apply).
- Stop-safe atomic update: the library is unpacked beside `otzaria_latest` into `otzaria_latest.arriving` and renamed into place only when whole; `library.done` records the archive sha256; step markers name the library they were done for; `<step>.started` marks an unfinished step and every run/`--dry-run` says where a shelf between two libraries stands.
- Refusal of an archive with no recorded hash, or a record with no archive (never silently re-fetched/deleted).
- Daily cadence sentence and the release asset table in `docs/the-libraries.md`, and the decision that `lines_snapshot.db.zst` is not an import path.
- F19's first half (`95681f30`): link import invalidates derived caches before touching the first shard.

## Per item

### 1. Content-hash-verified updates (verify before/after, atomic swap, explicit full-download fallback) — **DONE** (with one caveat below)

Commit `e75434e8`.
- Verify-before already existed; this commit adds a second verification **after** the offline copy (`--otzaria-bundle` measures the source against `otzaria_release_provenance.json`, copies to `.part`, measures the copy against the same sha256/size, only then writes the record and renames it into place).
- Refresh (`--refresh-otzaria`) verifies the downloaded bytes against the release provenance sha256/size (`download`) before anything is kept.
- Atomic swap is the existing beside-and-rename for the tree plus record-then-rename for the archive.
- Explicit fallback to a full download: when the release's provenance differs from the standing library, the whole archive is fetched; if the release publishes no provenance (`expected === null`), the tool says so, fetches the whole archive and compares what arrives with the standing hash before replacing anything. When the provenance agrees with the standing library, nothing is downloaded.
- **Caveat / decision:** there is no separate "logical content hash of the imported shelf" computed after the five steps; the post-apply guarantee is archive sha256 + zip entry CRC + the per-step markers naming the archive sha. If the owner wants a shelf-level logical hash recomputed after import, its definition (which files/fields count) is a decision.

### 2. Delta patches (SQLite patch DBs) — **PARTIAL** (hash-compare avoids a re-download when unchanged; no patch application)

Commit `e75434e8`.
- `--refresh-otzaria` avoids the 1.28 GB download entirely when the release provenance sha256 equals the library's recorded sha256, which is the cheap half of the delta idea and needs no new data.
- Applying a delta is **not implemented**: Otzaria's patch DBs (`fromContentHash`/`toContentHash`) target `lines_snapshot.db.zst` / its SQLite schema v15, which `docs/the-libraries.md` already decided is **not** an import path for Girsa; the text archive has no per-file manifest or delta published with it. Implementing a patch schema/loader with fake fixtures would invent a protocol not present in the repo.
- **Needs owner decision / real data:** (a) provide real `SeforimLibrary` patch/manifest samples and rule whether the snapshot becomes a *cache* or stays excluded; or (b) ask upstream for a text-level manifest/delta. Until then full download is the explicit fallback.

### 3. `schema_meta.db_version` as the source of truth — **SKIPPED (not applicable)**

Girsa has no `schema_meta` SQLite table (its source of truth is the `.txt` tree + `works/index.jsonl`; the snapshot is excluded per §4.1). Library identity is the archive sha256 in `otzaria_latest.zip.done` / `otzaria_latest.done` and in every step marker. No code change; if the snapshot ever becomes a cache, this becomes relevant then.

### 4. Offline updater (USB stick) — **PARTIAL: library DONE, app update SKIPPED**

Commit `e75434e8`.
- `tools/build-a-shelf.mjs --otzaria-bundle <folder>` reads `otzaria_latest.zip` + `otzaria_release_provenance.json` from a folder brought by hand. It refuses an archive with no provenance beside it, refuses an archive not matching the provenance (naming expected/on-disk hashes), never touches the standing library on refusal, makes **no network request**, stages the archive into the libraries folder, then runs the existing unpack-and-rename + step-marker update.
- `tools/offline-update.mjs <usb-folder> <corpus> [options]` is the standalone one-command USB entry point; it forwards build-a-shelf flags and delegates all verification/update logic to `build-a-shelf.mjs` (one implementation).
- **App update from USB is not implemented (SKIPPED):** replacing the installed Girsa binary/installer requires a release signing/verification decision (`crates/girsa-app/src/newer.rs` deliberately does not install anything because signature verification needs a private key, and the repo ships no installer/checksum convention for offline app replacement). Needs owner decision.

### 5. "Refresh library" affordance (button somebody presses, never background) — **PARTIAL: CLI DONE, window button SKIPPED by task rule**

Commit `e75434e8`.
- `--refresh-otzaria` on `tools/build-a-shelf.mjs`: one explicit user gesture asks the release API once (release list + provenance), compares provenance sha256 with the standing library, downloads only when different, then reuses the existing update path. No timer, no on-start check (§14 respected).
- **UI change needed (not made):** there is no refresh-library button or command in the Tauri window. Needed: a button (e.g. in Settings/About beside the existing Girsa app release check) wired to a new Tauri command that runs the shelf refresh/updater (or launches `node tools/build-a-shelf.mjs <corpus> --download-otzaria --refresh-otzaria` / `tools/offline-update.mjs`), a progress/result message, and a way to point it at the corpus/libraries folder; also the window still does not say a shelf is between two libraries (noted in `PLAN.md`). Needs owner decision on placement and how the app invokes the Node tool (bundle vs spawn vs rewrite in Rust).

### 6. `tools/build-a-shelf.mjs` verify-before/after + provenance recording — **DONE**

Commit `e75434e8` (plus pre-existing work).
- Verify-before/after: see item 1.
- Provenance recording: archive `.done` records now include the release tag for the offline path too (`from` is the GitHub release tag URL when the provenance names a tag); `declareUnpacked` writes `library.json` with `edition: "Otzaria"` and provenance pointing at `https://github.com/<repo>/releases/tag/<tag>` for offline/refresh downloads (previously a hand-brought archive had no release tag path). Source + edition per work was already recorded.
- Per-work `Version` (`works/index.jsonl`) schema was **not** changed (no archive-sha field added); library.json/provenance URL carries the tag and markers carry the sha. If the owner wants sha256 on every work record, that is a schema change across `girsa-corpus` and a decision (not made here).

### 7. Document daily cadence + asset table in `docs/the-libraries.md` — **DONE**

Commit `e75434e8`.
- The daily cadence and asset table were already present and kept; added the `--refresh-otzaria` button description (no schedule per §14, provenance hash compare, full-download fallback because no delta is published), the offline bundle/USB path, and updated `docs/tools.md` and the `docs/troubleshooting.md` refusal table for the new stops/messages.

### 8. F19 remaining half (outgoing link shards rewrite in place) — **SKIPPED**

Not changed: the derived-cache invalidation fix is already in the tree (`95681f30`); rewriting outgoing edge shards beside-and-rename is the other half recorded in `FINDINGS.md` and wants measuring on a real graph, and touches `girsa-link`'s writer. Out of this task's scope (and unrelated to the Source Packet change on `merge-bugs`).

## Tests written (unrun)

`girsa/crates/girsa-app/tests/an_update_that_stopped_says_so_and_the_shelf_still_reads.rs`:
- `a_refresh_asks_for_the_newest_release_and_fetches_nothing_when_the_library_is_it` — provenance sha equals standing -> no `GET`, no step, libraries unchanged.
- `a_refresh_brings_the_newer_release_through_every_step` — canned stand-in answer for a newer tag/archive; downloads it, records tag+sha, unpacks beside/renames, runs all five steps, rewrites `library.json` provenance; a second refresh asks for no archive and runs no step.
- `an_archive_brought_by_hand_is_verified_against_its_provenance_and_carried_in` — runs `tools/offline-update.mjs` over a fake USB folder; verifies bytes staged, record, tree record, all five steps, no `GET`.
- `a_bundle_that_is_not_its_provenance_is_refused_and_the_library_stands` — refusal names expected sha, shelf still reads, no step, libraries folder byte-for-byte unchanged.
- `a_bundle_without_its_provenance_is_refused_before_anything_is_used`.
Helpers added: `sha256_of_bytes`, `hex_lines`, `the_answer_for` (rewrites the checked-in canned response for another tag/archive), `Place::offline`.

These tests use the existing `tests/stand-in/a-download-that-answers-from-a-file.mjs` fake network (no real server/TLS/redirect) and clearly fake zip fixtures (`first.txt` etc.). They were **not compiled or run** here.

## Uncertain / not verified

- Rust test file formatting was checked with `rustfmt --edition 2021 --check`; it has not been compiled. Possible type/borrow mistakes are untested (I reviewed moves manually; `json!` borrows its expressions).
- JS changes (`build-a-shelf.mjs`, `offline-update.mjs`) were read back but not run; `node --check` was not run per writer-only rules. The integration tests invoking them are likewise unrun.
- Nothing ran against a real release, a real 1.28 GB archive, a real shelf, or Windows; existing tests cover only fake fixtures/stand-ins. No real network fetch was made.

## Decisions / real data the owner must make or supply

1. **Delta**: provide real patch/manifest asset samples and rule whether `lines_snapshot.db.zst` + patch DBs becomes a cache (contradicting the current "not an import path" decision) or whether only full-archive fallback is wanted. No delta apply was invented.
2. **App update from USB**: signature/installer verification design, and whether `tools/offline-update.mjs` should be shipped in the release tools archive (Node/runtime availability on a reader's machine).
3. **Window UI**: where the refresh-library button lives, how the window invokes the Node updater (bundled tool vs Rust reimplementation vs shell command), and how progress/failure is shown (including the existing "shelf between two libraries" message).
4. **Per-work provenance fields**: whether to extend `Version`/`works/index.jsonl` with archive sha256/release beyond the current library.json provenance URL and `.done`/marker hashes.
5. **Shelf-level logical content hash after apply**: definition if wanted; currently verify-after is archive sha + zip entry CRC + markers, not a post-import logical hash of the shelf.
6. **Schedule/reminder**: §14 forbids a background check; if a human-visible reminder of the daily cadence is wanted, say where (CLI help/docs now only).
