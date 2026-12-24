Fix the CI failures of the Ksav project (a Hebrew sefer editor).

Work only in this git worktree: /tmp/claude-1000/s/843171278020/scratchpad/night  (branch work/overnight, head 8fa6b05d).
Failing local checks are in: /tmp/claude-1000/s/168637437387/scratchpad/ci5.log
Known: context.rs:461 and latex.rs:467 write! into model::tex::Out (use the escaped tex! writer of #329); prohibitions.test (Hebrew mark block written by hand); modulesurface.test (unused exports); asyncaction.test (void buildPrinted). Also run afterwards: cargo test --test facts, --doc, --test headings, --test build, and node test/run.mjs printed windowmenu revealclick exports.
Rules:
- Root-cause fixes; never weaken or delete a fence to get green. A count or list in a fence changes only when the new code is truly right, with the reason written.
- Generated files after engine changes: (cd ksav/engine && KSAV_BLESS=1 cargo test --test facts), then (cd ksav/app && npm run fixtures && node tools/emit-emacs.mjs).
- Cargo: CARGO_TARGET_DIR=/tmp/claude-1000/s/843171278020/scratchpad/target, CARGO_BUILD_JOBS=2, nice. Never cargo clean or pkill. Run only the failing tests (node test/run.mjs <name>; cargo test --doc / --test <name>), never the full suite. Run free -g first; wait while less than 3G is free. Other agents are using the machine.
- Before committing: cargo fmt, cargo clippy --all-targets -- -D warnings, npx tsc --noEmit, npx eslint src.
- export PATH=/tmp/texlive-result/bin:$PATH ; KSAV_CHROMIUM=/nix/store/b3zmxxdfbv1q13fy1vkgxaszmnkwkf0z-chromium-151.0.7922.137/bin/chromium
- Commit as "fix(ci): what (#N)". Never push, never use gh. No web search, no images, no subagents.
Append to ~/.cache/ksav-crew/pi/ci5-report.md what failed, why, and the fix or what is left. Then create ~/.cache/ksav-crew/pi/ci5-done containing "ok".
