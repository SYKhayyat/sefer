# Task: verifyZip must not hold whole entries in memory

Worktree (your cwd): ~/.cache/ksav-crew/w-girsa-mac, branch work/macos-unpack, your commit 3082a9f1 in tools/build-a-shelf.mjs.
The fix is right, but verifyZip reads each entry's compressed bytes into one Buffer and inflates the whole entry synchronously. The real library zip is 1.28 GB and may hold multi-GB entries: that exceeds Buffer/memory limits and would refuse or crash on a VALID library. Make the check stream in bounded chunks (createInflateRaw / chunked reads, incremental CRC32; zlib.crc32 if the repo's minimum Node has it, else the table). Keep behaviour otherwise, including all tests' expectations about source strings. Also check how zip64 extra fields are ordered and handled for the case where only some fields are 0xffffffff.
Verify with node: valid stored/deflate zips accepted, corrupt and truncated refused, and an entry larger than 1 GB (generate from zeros in your scratch dir, then delete it) passes with low peak memory. Only rebuild the Rust test if you must (CARGO_TARGET_DIR=/tmp/claude-1000/s/168637437387/scratchpad/target-girsa CARGO_BUILD_JOBS=2 nice).
One new commit. Never push, never use gh, the web or subagents.
Report to ~/.cache/ksav-crew/pi/girsamac2-report.md, then create ~/.cache/ksav-crew/pi/girsamac2-done.
