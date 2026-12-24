Finish GitHub issue #66 of the Ksav project (a Hebrew sefer editor). Text of the issue: ~/.cache/ksav-crew/pi/ruled-issues.md (the #66 section).

Your own git worktree (work only here): ~/.cache/ksav-crew/w-ruled   (branch work/ds4-ruled)
Commit d453aa99 built only the engine parser (ksav/engine/src/nav.rs). Still missing, all of it required: the editor's input box, the preview, the choice the owner ruled on (the writer chooses each time how much to insert), and fetching the shelf text.
The previous report said Girsa has no by-reference text endpoint. That is wrong: Girsa's loopback answers "/quote" (read-only: ~/ink-land/girsa/app/src-tauri/src/post.rs, fn quote), body {ref, style}. Ksav already talks to that loopback in ksav/engine/src/post.rs via girsa_post::send; add the call there, with its service and Emacs door as the other services have. Where there is no Girsa (browser build, or Girsa not running), the box must say so plainly.

Rules:
- Read AGENTS.md / CONTRIBUTING in the repo if present and follow the existing style. Root-cause fixes, no workarounds, short comments.
- Do each issue completely. Never narrow the work to save time.
- Builds and tests are slow and the machine is shared by five agents: write ALL the code for ALL your issues first, then build/test ONCE, only the tests you touched (node test/run.mjs <name>; cargo test --test <name>). No full suite; CI runs it later. Every fix still gets a regression test.
- Before any build or test (cargo, tsc, a browser test), run `free -g`; wait (sleep 120) while another cargo or ld process is running or less than 3G is available.
- Cargo: always CARGO_TARGET_DIR=/tmp/claude-1000/s/843171278020/scratchpad/target-ds CARGO_BUILD_JOBS=2 and nice. Never cargo clean, never pkill.
- One git commit per issue, message "fix(area): what (#N)". Never push, never use gh, never touch other directories or branches. No web search, no images, no subagents.
- Tools: export PATH=/tmp/texlive-result/bin:$PATH for TeX; KSAV_CHROMIUM=/nix/store/b3zmxxdfbv1q13fy1vkgxaszmnkwkf0z-chromium-151.0.7922.137/bin/chromium for browser tests.
- The issue may be stale: check the current code first. If it is already fixed, say so.

After EACH issue append to ~/.cache/ksav-crew/pi/ruled2-report.md:
## #N FIXED | PARTIAL | ALREADY-FIXED | NEEDS-OWNER | GAVE-UP
commit: <hash>  test: <name>  left: <what is still missing, or nothing>
When all are reported, create ~/.cache/ksav-crew/pi/ruled2-done containing "ok".
