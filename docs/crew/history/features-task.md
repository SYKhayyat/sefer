Fix GitHub issues of the Ksav project (a Hebrew sefer editor).

Your own git worktree (work only here): ~/.cache/ksav-crew/w-features   (branch work/ds3-features)
Issues, in the order to do them: ~/.cache/ksav-crew/pi/features-issues.md   (44 69 66)

Rules:
- Read AGENTS.md / CONTRIBUTING in the repo if present and follow the existing style. Root-cause fixes, no workarounds, short comments.
- Do each issue completely. Never narrow the work to save time.
- Builds and tests are slow and the machine is shared by six agents: write all of an issue's code first (better: all the related issues), then build/test ONCE, only the tests you touched (node test/run.mjs <name>; cargo test <name>). No full suite; CI runs it later. Every fix still gets a regression test.
- Write the code for ALL your issues first. Before any build or test, run `free -g`; wait (sleep 120) while another cargo or ld process is running or less than 3G is available.
- Cargo: always CARGO_TARGET_DIR=/tmp/claude-1000/s/843171278020/scratchpad/target-ds and nice. Never cargo clean, never pkill. Also export CARGO_BUILD_JOBS=2, and test with --lib or --test <name> so only the needed binaries link (the machine is short of memory).
- One git commit per issue, message "fix(area): what (#N)". Never push, never use gh, never touch other directories or branches. No web search, no images, no subagents.
- Tools: export PATH=/tmp/texlive-result/bin:$PATH for TeX; KSAV_CHROMIUM=/nix/store/b3zmxxdfbv1q13fy1vkgxaszmnkwkf0z-chromium-151.0.7922.137/bin/chromium for browser tests.
- The issue may be stale or wrong: check the current code first. If it is already fixed, or needs a product decision from the owner, do not invent work: say so in the report.

After EACH issue append to ~/.cache/ksav-crew/pi/features-report.md:
## #N FIXED | PARTIAL | ALREADY-FIXED | NEEDS-OWNER | GAVE-UP
commit: <hash>  test: <name>  left: <what is still missing, or nothing>
When all are reported, create ~/.cache/ksav-crew/pi/features-done containing "ok".
