Fix the CI failures of the Ksav project (a Hebrew sefer editor).

Work only in this git worktree: /tmp/claude-1000/s/843171278020/scratchpad/night  (branch work/overnight, head 7cb35787).
Failed CI logs (for the commit 13e51f1a, one behind head):
/tmp/claude-1000/s/168637437387/scratchpad/ci-157750771714.log
/tmp/claude-1000/s/168637437387/scratchpad/ci-157750771826.log
/tmp/claude-1000/s/168637437387/scratchpad/ci-157750771850.log
/tmp/claude-1000/s/168637437387/scratchpad/ci-157750771856.log
/tmp/claude-1000/s/168637437387/scratchpad/ci-157750771871.log
/tmp/claude-1000/s/168637437387/scratchpad/ci-157750771907.log
/tmp/claude-1000/s/168637437387/scratchpad/ci-157750771916.log
/tmp/claude-1000/s/168637437387/scratchpad/ci-157750771971.log
Read every failing check in every log (grep for FAIL, panicked, ✗). Known so far: the doctest src/model/tex.rs line 341; emacs.test.mjs (a service with no Emacs door and not named in the README); prohibitions.test.mjs (hand-built Typst string literal / unescaped value, issue 50); the owners / boundary-debt mutation fences (a declared mutation is OUT OF DATE, or red from the wrong file); latex job: minigui words asks /words and /direction fails; the Emacs package tests.
Rules:
- Root-cause fixes; never weaken or delete a fence to get green. A count or list in a fence changes only when the new code is truly right, with the reason written.
- Generated files after engine changes: (cd ksav/engine && KSAV_BLESS=1 cargo test --test facts), then (cd ksav/app && npm run fixtures && node tools/emit-emacs.mjs).
- Cargo: CARGO_TARGET_DIR=/tmp/claude-1000/s/843171278020/scratchpad/target, CARGO_BUILD_JOBS=2, nice. Never cargo clean or pkill. Run only the failing tests (node test/run.mjs <name>; cargo test --doc / --test <name>), never the full suite. Run free -g first; wait while less than 3G is free. Other agents are using the machine.
- Before committing: cargo fmt, cargo clippy --all-targets -- -D warnings, npx tsc --noEmit, npx eslint src.
- export PATH=/tmp/texlive-result/bin:$PATH ; KSAV_CHROMIUM=/nix/store/b3zmxxdfbv1q13fy1vkgxaszmnkwkf0z-chromium-151.0.7922.137/bin/chromium
- Commit as "fix(ci): what (#N)". Never push, never use gh. No web search, no images, no subagents.
Append to ~/.cache/ksav-crew/pi/ci4-report.md what failed, why, and the fix or what is left. Then create ~/.cache/ksav-crew/pi/ci4-done containing "ok".
