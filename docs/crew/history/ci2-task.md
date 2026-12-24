In the worktree /tmp/claude-1000/s/843171278020/scratchpad/night (work only there, ksav/app), the last three commits (git log -3; #253, #251) broke two checks:
1. `npx eslint src` — 8 errors in src/placement.ts around lines 620-700 (unsafe `any`, unnecessary assertions). Type the values properly; no eslint-disable.
2. `node test/run.mjs boundary` — 83 modules import the grammar, limit 82. It passed before those three commits. Find the new importer and remove the need (import the value from a non-grammar module, or move what it needs); raise READERS only if the reading is truly necessary, with the reason.
Then run: npx tsc --noEmit -p . ; npx eslint src ; node test/run.mjs boundary ; boxlayers ; views ; keyhint ; help. No cargo, no full suite.
One commit "fix(layers): type the placements and keep the grammar boundary (#251)". Never push, no gh, no web, no subagents.
When done create ~/.cache/ksav-crew/pi/ci2-done containing "ok".
