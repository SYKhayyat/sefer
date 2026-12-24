# Task kapp: make the merged app green

Work only in ~/.cache/ksav-crew/w-kapp (branch work/kapp). Logs of the full run: ~/.cache/ksav-crew/gate-kint/{tsc,eslint,node}.log: one unused name in src/scanmirror.ts (check whether it should have been USED, don't just delete it), 13 failing checks, and 5 files that asserted nothing (likely KSAV_CHROMIUM). Run tests with KSAV_CHROMIUM=/etc/profiles/per-user/shaul/bin/google-chrome. You MAY run npm run build:lex, npx tsc --noEmit, npx eslint src and node tests. Do NOT run cargo: another worker owns the build. Do not edit ksav/engine. Each failure is a product bug or a wrong test: fix the right one and say why; never weaken a test. Commit each fix by path. Never push, gh, web, subagents, bare git stash or pkill. No UI changes; list any needed.

Write your report to ~/.cache/ksav-crew/pi/kapp-report.md

## Restarted
A connection drop cut off an earlier run of this task. Any uncommitted changes in this worktree are yours from that run: read `git status` and `git diff`, then continue from them. Commit each fix as soon as it passes; do not hold them to the end.
