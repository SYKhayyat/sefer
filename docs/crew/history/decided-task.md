Fix GitHub issues of the Ksav project (a Hebrew sefer editor).

Your own git worktree (work only here): ~/.cache/ksav-crew/w-decided   (branch work/ds3-decided)
Issues, in the order to do them: ~/.cache/ksav-crew/pi/decided-issues.md   (277 66 264)
The owner has ruled on the product questions; implement to these and do not re-ask:
- #277: support both one-file and two-document parallel texts; the writer picks.
- #66: the writer chooses each time how much to insert, with a preview.
- #264: a plain bug, no ruling needed.

Rules:
- Read AGENTS.md / CONTRIBUTING in the repo if present and follow the existing style. Root-cause fixes, no workarounds, short comments.
- Do each issue completely. Never narrow the work to save time.
- Builds and tests are slow and the machine is shared by five agents: write ALL the code for ALL your issues first, then build/test ONCE, only the tests you touched (node test/run.mjs <name>; cargo test --test <name>). No full suite; CI runs it later. Every fix still gets a regression test.
- Before any build or test (cargo, tsc, a browser test), run `free -g`; wait (sleep 120) while another cargo or ld process is running or less than 3G is available.
- Cargo: always CARGO_TARGET_DIR=/tmp/claude-1000/s/843171278020/scratchpad/target-ds CARGO_BUILD_JOBS=2 and nice. Never cargo clean, never pkill.
- One git commit per issue, message "fix(area): what (#N)". Never push, never use gh, never touch other directories or branches. No web search, no images, no subagents.
- Tools: export PATH=/tmp/texlive-result/bin:$PATH for TeX; KSAV_CHROMIUM=/nix/store/b3zmxxdfbv1q13fy1vkgxaszmnkwkf0z-chromium-151.0.7922.137/bin/chromium for browser tests.
- The issue may be stale: check the current code first. If it is already fixed, say so.

After EACH issue append to ~/.cache/ksav-crew/pi/decided-report.md:
## #N FIXED | PARTIAL | ALREADY-FIXED | NEEDS-OWNER | GAVE-UP
commit: <hash>  test: <name>  left: <what is still missing, or nothing>
When all are reported, create ~/.cache/ksav-crew/pi/decided-done containing "ok".
