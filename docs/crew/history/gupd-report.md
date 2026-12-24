# Report — #21 hash-verified library updates and the offline updater (worktree `work/gupd`)

Branch `work/gupd` at `c708d3a8`, one new commit: `9712bc62`.

## What the tree already had (not redone)

- Archive hash check before unpacking (sha256 + size from
  `otzaria_release_provenance.json`, recorded in `otzaria_latest.zip.done`),
  refusal of an archive with no record, a record with no archive, or a changed
  archive; checksum check of the zip itself (`verifyZip`).
- Stop-safe update: unpack beside (`…arriving`) and rename into place, record
  `otzaria_latest.done` naming the archive, per-step markers
  (`corpus/.shelf-build/<step>.done` / `.started`) naming the library, and
  `--dry-run`/every run reporting a shelf between two libraries.
- `--refresh-otzaria` (one release-API ask, skips download when the provenance
  sha256 equals the library's), `--otzaria-bundle <folder>` (provenance checked
  before and after copy, no network), `tools/offline-update.mjs` (same path as
  one command for a USB stick), and the signed app updater `girsa-update`
  (`crates/girsa-app/src/update.rs`, docs `updating-the-app.md`).
- Daily cadence + asset table in `docs/the-libraries.md`; F19 fixed (shards
  written beside and renamed in).

## What this commit adds

1. **Verify after the extractor, not only before it.** `zipEntries` now shares
   the central-directory reader between `verifyZip` and the new
   `verifyUnpacked`: after unpacking, every file the archive names must exist
   inside the tree, with the length and CRC32 the archive records, before the
   tree is renamed into the library's place. A lax extractor exiting 0 over a
   short or altered file is refused and the library that stood is left alone.
2. **Logical content hash (verify after apply / verify every reuse).**
   `libraryContent` walks the unpacked tree and hashes every file's relative
   path, length and sha256 in a fixed order (`library.json` excluded). The
   aggregate hash is written into `otzaria_latest.done`
   (`content: {sha256, files, bytes}`) and `library.json`
   (`content: "sha256:…"`). Every later run re-hashes the standing tree and
   refuses it (naming both hashes) when it is not the content the record names.
   Step markers now carry the content hash as well as the archive sha, and a
   step is considered done when the content matches — so a repackaged archive
   with the same seforim runs no step again. `--otzaria <path>` is hashed the
   same way and named by its content when it has no archive record (and is
   checked against `<path>.done`'s content hash when that exists).
3. **Delta record where upstream publishes no patch.** When an update replaces a
   standing library, `otzaria_latest.delta.json` is written beside it with the
   `from`/`to` archive and content hashes, counts, and one row per added,
   changed or removed file (sha256 on both sides for a changed file); the run
   prints `the delta from the library that stood: N added, M changed, K removed,
   U unchanged`. An unchanged content set prints 0/0/0 and re-runs no step.
   Upstream publishes only the whole `otzaria_latest.zip` + provenance, so the
   full download remains the explicit fallback and the delta is computed
   locally.
4. **Docs and ledger.** `docs/the-libraries.md` (verified before/after, content
   hash, delta, content-keyed steps), `docs/tools.md`, `docs/troubleshooting.md`
   (two new refusal rows), `PLAN.md` #21 entry and
   `docs/PLAN-2026-12-17.md` item 16 updated to what is actually left.

Files changed:
- `girsa/tools/build-a-shelf.mjs`
- `girsa/crates/girsa-app/tests/an_update_that_stopped_says_so_and_the_shelf_still_reads.rs`
- `girsa/docs/the-libraries.md`, `girsa/docs/tools.md`, `girsa/docs/troubleshooting.md`
- `girsa/PLAN.md`, `girsa/docs/PLAN-2026-12-17.md`

## Tests

Written (not run, per the writer-only rule):
- `a_library_changed_after_it_was_unpacked_is_refused_and_told_why`
- `an_update_writes_a_delta_naming_each_added_changed_and_removed_sefer`
- `a_repackaged_archive_with_the_same_seforim_runs_no_step_again`
- `the_tree_the_extractor_wrote_is_held_to_the_archives_own_manifest` (runs
  `verifyUnpacked` through node on a good tree, an altered same-length file and
  a missing file)

`cargo fmt` was run. `node --check tools/build-a-shelf.mjs` passes. The JS
behaviour was verified by hand with small archives in `/tmp` (not committed):
verifyZip / verifyUnpacked / libraryContent / deltaOf, a full build flow with
stub tools (first build, unchanged rebuild, tampered tree refused, update with
delta, repackaged archive re-running no step), and the `offline-update.mjs`
bundle path plus `--dry-run`. Not verified: the Rust tests compiled or run, a
real Otzaria archive, Windows.

## No UI changes were made (collect for the one design pass)

1. **Refresh library** — a button (never a background check, §14) that runs the
   `--refresh-otzaria` path: show current edition/provenance and content hash;
   on press ask once, then say either "already the newest (sha256 …)" or show
   the new release tag + provenance sha256/size and the expected download
   (~1.3 GB) for confirmation; progress; on completion show the delta counts.
2. **Offline update from a USB folder** — a "Update from folder…" picker for
   the app installer (same checks as `girsa-update`, including "this build has
   no release signing key compiled in") and the library bundle
   (`--otzaria-bundle`), showing the folder's provenance sha256/size and tag
   before anything is copied; nothing fetched.
3. **Shelf-between-two-libraries notice** — when `.shelf-build/*.started` or
   markers name another library, show the per-step "done for X / began and did
   not finish" account the tool already prints, plus the delta after a finished
   update.
4. **Content-hash refusal** — when the tree on disk does not match the recorded
   content hash, show expected vs on-disk hash and two actions: "Unpack from
   the archive again" (delete `.done`, re-unpack) and "Use this folder as it is"
   (`--otzaria <path>`).
5. **Library info** — edition, provenance URL, release tag and content hash in
   the library/about panel, and the per-work source/edition already recorded.

## Left / not done

- No downloadable delta patch: the maintained release publishes only
  `otzaria_latest.zip` and `otzaria_release_provenance.json` (no patch DB or
  per-file manifest); the local `otzaria_latest.delta.json` records what
  changed and the whole-archive download stays the explicit fallback.
- Nothing runs on a schedule; `--refresh-otzaria` is the button.
- OtzarLib's clone still has no recorded hash.
- No UI changes (above list).
- Not run on a real shelf or Windows; Rust tests unrun here.
