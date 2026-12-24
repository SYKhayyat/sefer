# Task kmenu: slow menus, and find/replace with notes

Work only in ~/.cache/ksav-crew/w-kmenu (branch work/kmenu). Read entries 5, 6, 7 of ~/.cache/ksav-crew/pi/uatfind-report.md.
1. A menu click takes ~8 s: the menu asks the engine once per row (53 requests) and the clicked command queues behind them.
   Keep the greyed-out rows with their reasons, but make it one batched question to the engine, and make sure a clicked command
   never waits behind menu prefetches (abort them). Check every other place that asks per row (ribbon, palette, context menus).
   Also find why ONE insert takes 0.6-4 s (see pi/uatretype-report.md) and fix what you can.
2. Replace in a notes box does nothing when the query also matches the body: replace inside what the box shows and say in the status
   line how many matches are outside it. Find in a box should not step to matches the box cannot show.
3. Find in the body box that lands inside a hidden note must show it: go into the note the same way pressing its note key does.
Fix whole families, one commit each, with tests. You may rebuild the front end (npm run build:lex && npx vite build) and drive it
with headless Chrome; engine at ~/.cache/ksav-crew/uat-bin/ksav serve 127.0.0.1:7911. Do NOT run cargo: write Rust with care
(read the types), and let the app still work against the old engine. No new controls or redesign. No screenshots. Never push, gh, web,
subagents, bare git stash or pkill; stop only your own processes by pid.
Report to ~/.cache/ksav-crew/pi/kmenu-report.md
