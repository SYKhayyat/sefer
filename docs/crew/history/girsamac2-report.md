# girsamac2 report

Worktree: `~/.cache/ksav-crew/w-girsa-mac`, branch `work/macos-unpack`.
New commit: `e6a34365` — "Check zip entries in bounded chunks instead of one buffer each" (not pushed).

## What changed in `tools/build-a-shelf.mjs`

- `verifyZip` no longer reads an entry's compressed bytes into one Buffer or calls `inflateRawSync`.
  - Stored entries are read in bounded `ENTRY_CHUNK` (256 KiB) chunks via `chunksAt`/`readAt`.
  - Deflated entries are streamed through `createInflateRaw()` with `stream/promises.pipeline`, from a `Readable.from(chunksAt(...), { objectMode: false })` source into a `Writable` sink that only counts output bytes and updates the CRC32 per chunk.
  - CRC32 uses `node:zlib`'s `crc32(chunk, previous)` incrementally (the repo's `.nvmrc` minimum Node 26.4.0 has it; verified it also matches this machine's Node 22.23.4). The hand-written table was removed.
  - Same error texts and checks as before: byte count vs central-directory uncompressed size, CRC32 vs recorded checksum, truncated/missing central directory, missing local header, entry past EOF.
- `verifyZip`, `unzip` and `unpackBeside` are now `async`; `main` awaits `unpackBeside`. `export { settleLfs, unzip, verifyZip }` (existing exports kept, `verifyZip` added for direct testing).
- Zip64 handling checked and tightened:
  - The extended-information field is read in fixed order (uncompressed size, compressed size, local-header offset), consuming only slots whose central-directory value is `0xffffffff`, matching APPNOTE — verified with fixtures where only one slot or a non-contiguous subset is sentinel.
  - Added bounds checks: central-directory name+extra+comment must fit the directory, each extra field payload must fit `extraEnd`, and the zip64 field must exist and be long enough for every sentinel slot; otherwise a named refusal is thrown instead of reading past the entry or throwing a raw range error.

## Verification run

Custom Node script (scratch dir, deleted after) importing `verifyZip`:

- accepted: valid stored, deflate, unicode name, empty stored and empty deflate entries
- refused: stored bad CRC, deflate bad CRC, corrupt deflate stream, truncated (no EOCD, zero length, cut central directory), central directory past EOF
- zip64 accepted: uncompressed-only sentinel, compressed-only sentinel, local-offset-only sentinel, uncompressed+local sentinel with real compressed, all three sentinels
- zip64 refused: extra field too short, extra field runs past central directory
- 1.1 GB entry from zeros: deflated entry accepted in 4.1s with peak RSS 82.0 MB (61.1 MB before); stored sparse entry accepted in 1.9s with peak RSS 101.6 MB (82.0 MB before). Scratch zips deleted.

Rust tests (existing target dir `/tmp/claude-1000/s/168637437387/scratchpad/target-girsa`, `CARGO_BUILD_JOBS=2 nice`):

- `an_archive_that_is_not_the_one_recorded_is_refused`: 10 passed
- `an_update_that_stopped_says_so_and_the_shelf_still_reads`: 10 passed
- `the_shelf_build_order_is_written_once`: 9 passed

Full Rust suite and clippy were not run; this change is only in the Node tool and the affected tests/source-string checks were run.
