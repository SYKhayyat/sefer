# Task kinfinite: everything nests without limit, document and screen

The owner: "everything should be infinite - notes on notes, and note boxes on note boxes, and heading, etc. The model should be flexible - in the document and in the UI."
As a writer in the running app, nest things far deeper than anyone tested (8+ levels, and mixed: a note in a list in a table in a boxed note on a note; headings past level 6;
boxes opened from boxes; commentary and side columns). Type, edit, delete, undo, save and reopen, export. Anything that stops at a fixed depth, draws wrong,
shows only its first line, loses text or gets slow is a bug: find the fixed limit or cause and remove it for the whole family. Engine-side (Rust/typst) causes: write them up
with file:line, and fix those only in engine/typst files.
Work only in ~/.cache/ksav-crew/w-kinfinite (branch work/kinfinite). Engine: ~/.cache/ksav-crew/uat-bin/ksav serve 127.0.0.1:7953 ; KSAV_CHROMIUM=/etc/profiles/per-user/shaul/bin/google-chrome-stable.
After app edits rebuild with npx vite build only (no cargo, no build:lex). KSAV_ENGINE_URL=http://127.0.0.1:7953 node test/run.mjs <names> serves your dist in front of that engine (test/pageserve.mjs).
See ~/.cache/ksav-crew/pi/kbrowser-report.md for how an earlier run drove the app.
No new controls or redesign: list UI questions. No screenshots. One commit per fix, each with a test. Never push, gh, web, subagents, bare git stash or pkill; stop only
processes you started, by pid. Report as you go to ~/.cache/ksav-crew/pi/kinfinite-report.md and create ~/.cache/ksav-crew/pi/kinfinite-done when finished.
