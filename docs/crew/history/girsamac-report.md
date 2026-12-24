# girsamac report

Status: **FIXED**

## Root cause

`tools/build-a-shelf.mjs` unpacked `otzaria_latest.zip` by trying extractors in
order: `unzip`, `tar`, `powershell` (`Expand-Archive`). On the Linux CI runner
there is no `powershell`, so `unzip` and GNU `tar` both failing on the corrupt
second entry ended the run with "could not unpack" and the library left standing.

On the macOS runner (proven by the full job log):
- `unzip -q -o … -d …` failed (`unzip could not do it, trying the next`);
- `tar -xf … -C …` failed (`tar could not do it, trying the next`);
- `powershell -NoProfile -Command Expand-Archive …` was printed, then **no**
  `(no powershell here, …)` or `(powershell could not do it, …)` line appeared
  and the tool went on to run all five steps and printed `Done.`

So `powershell` exists on the macOS runner and exited 0 on the corrupt zip. The
inferred part (cannot run macOS here): PowerShell's `Expand-Archive` uses
.NET's `ZipArchive`, which extracts stored/deflated entries without verifying
their CRC32, so a corrupt entry is written out and the command succeeds. The
accepted tree was then renamed into the library's place, destroying the older
library — exactly the failure the test guards against.

The deeper product bug: the unpack path trusted whichever extractor returned
exit 0, with no independent check that the archive's own entry checksums hold.

## Fix (commit 3082a9f1)

In `tools/build-a-shelf.mjs`:
1. `verifyZip(archive)` reads the zip central directory (including zip64
   records) and checks every stored or deflated entry against its recorded
   CRC32 and uncompressed size before any extractor runs. A truncated archive
   (no central directory / short read) fails too. Encrypted, directory, and
   non-0/8-method entries are left to the extractor. `unzip()` calls it for
   `.zip` archives up front, so `unpackBeside` cleans `.arriving` and keeps the
   existing library and its `.done` record.
2. `powershell` is now only tried on `win32`; it is a Windows fallback and must
   not be a macOS fallback that bypasses the platform's real extractors.

No test was weakened, skipped, or edited.

## Verification

- `node --check tools/build-a-shelf.mjs` — passes.
- Emulated the macOS runner's decisive behaviour with a fake `powershell` on
  PATH that exits 0 (the old code path):
  - old `unzip()` ACCEPTED `bad.zip` via `powershell` (reproducing the log);
  - fixed `unzip()` REFUSED `bad.zip` ("…/second.txt: fails its checksum")
    and truncated zip ("no end-of-central-directory record") before trying any
    extractor;
  - valid stored and deflate zips still ACCEPTED; corrupt deflate REFUSED.
- Single test run with
  `CARGO_TARGET_DIR=/tmp/claude-1000/s/168637437387/scratchpad/target-girsa CARGO_BUILD_JOBS=2 nice cargo test -p girsa-app --test an_update_that_stopped_says_so_and_the_shelf_still_reads an_unpacking_that_fails_leaves_the_library_that_was_there`
  → `1 passed; 0 failed` (build 14m13s, test 0.81s).
- Checked manually that the exact source strings asserted by
  `the_extractor_that_matches_the_archive_is_tried_first_and_failures_stay_quiet`
  are unchanged; did not run that second test (task limit).

## What is left

- macOS itself was not run (not available here); the log + emulation prove the
  mechanism and the new code path is platform-independent Node.
- The real 1.28 GB Otzaria zip was not downloaded/unpacked here; `verifyZip`
  handles stored/deflate (the common cases) and zip64 headers, but no zip64 or
  multi-GB archive was exercised.
