Fix GitHub issues of the Ksav project (a Hebrew sefer editor).

Your own git worktree (work only here): ~/.cache/ksav-crew/w-measure   (branch work/ds4-measure)
Issues, in the order to do them: ~/.cache/ksav-crew/pi/measure-issues.md   (238 443)
This is a MEASUREMENT, not a migration. The owner's words: measure first, "but i would lean as much rust as possible".
Compare two designs for the typing path at sefer size (~576 KB and larger): (a) the engine stays behind a request and re-reads only what changed; (b) the engine runs in-process inside the editor (wasm), answering synchronously. Include today's TypeScript path as the baseline.
Build the smallest honest prototype/harness for each (real engine code, real corpus documents), report per-keystroke milliseconds, bytes moved, startup cost and bundle size, on browser, desktop (Tauri) and plain server builds where each design applies, and what each would cost to adopt. Take timings only when no other build is running, repeat them, and give the spread.
Write the findings to ksav/decisions/2026-12-22-typing-path-measurement.md with a recommendation; the owner decides. Commit the harness. No regression test is needed for a measurement.

Rules:
- Read AGENTS.md / CONTRIBUTING in the repo if present and follow the existing style. Root-cause fixes, no workarounds, short comments.
- Do each issue completely. Never narrow the work to save time.
- Builds and tests are slow and the machine is shared by five agents: write ALL the code for ALL your issues first, then build/test ONCE, only the tests you touched (node test/run.mjs <name>; cargo test --test <name>). No full suite; CI runs it later. Every fix still gets a regression test.
- Before any build or test (cargo, tsc, a browser test), run `free -g`; wait (sleep 120) while another cargo or ld process is running or less than 3G is available.
- Cargo: always CARGO_TARGET_DIR=/tmp/claude-1000/s/843171278020/scratchpad/target-ds CARGO_BUILD_JOBS=2 and nice. Never cargo clean, never pkill.
- One git commit per issue, message "fix(area): what (#N)". Never push, never use gh, never touch other directories or branches. No web search, no images, no subagents.
- Tools: export PATH=/tmp/texlive-result/bin:$PATH for TeX; KSAV_CHROMIUM=/nix/store/b3zmxxdfbv1q13fy1vkgxaszmnkwkf0z-chromium-151.0.7922.137/bin/chromium for browser tests.
- The issue may be stale: check the current code first. If it is already fixed, say so.

After EACH issue append to ~/.cache/ksav-crew/pi/measure-report.md:
## #N FIXED | PARTIAL | ALREADY-FIXED | NEEDS-OWNER | GAVE-UP
commit: <hash>  test: <name>  left: <what is still missing, or nothing>
When all are reported, create ~/.cache/ksav-crew/pi/measure-done containing "ok".
