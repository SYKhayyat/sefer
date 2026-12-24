# Task retype2: rerun the retyping harness on the CURRENT app and fix what still fails

Work only in ~/.cache/ksav-crew/w-retype2 (branch work/retype2). Read pi/uatretype-report.md in ~/.cache/ksav-crew.
IMPORTANT: that run used an OLD built UI. Many fixes have since landed on this branch (typing into new tables, fast typing, the
notes box, headings). So first rebuild the front end (npm run build:lex && npx vite build in ksav/app), serve THAT dist (vite preview
or a static+proxy server) with the engine ~/.cache/ksav-crew/uat-bin/ksav serve 127.0.0.1:7906, and point
ksav/app/test/rules/retype.mjs at it. Print the new table next to the old one. Check that each "lost edit" is the app's fault and not the harness's.

Then fix every remaining failure, the whole family each time, one commit each: e.g. Enter in a list item not splitting it, the caret not
entering a new note-on-note, Ctrl+A then Delete leaving words behind, lists inside notes, deep headings, RTL note text reordered.
The goal: every corpus document can be rewritten faithfully, calm and fast. Run the harness on more corpus documents as they pass.
Do NOT run cargo (report engine bugs with a repro). No new controls or redesign: list UI questions. No screenshots. Never push, gh, web,
subagents, bare git stash or pkill; stop only your own processes by pid.
Write the report as you go to ~/.cache/ksav-crew/pi/retype2-report.md
