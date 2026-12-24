# Task kovertake: a fast writer must never get ahead of the app

Editing questions now go to the engine and answer later. Found today in test/pressed.test.mjs: set a font size, press End at once, and End runs before the size edit
lands (the test now waits; a writer does not). Treat that as a real bug, and as one of a family. Go through every action whose edit or caret move waits on the engine
(toolbar, Bold/size/font/highlight, Enter, Tab, Backspace, lists, tables, headings, notes, paste, undo). For each: act, then at once type or move, with the engine
delayed (route requests through page.route with 0, 100 and 800 ms) and failing (500/404). Wrong: text in the wrong place, a lost key, a jumped caret, an edit applied
to a document that changed, undo taking two steps, a crash panel, a box that stays stale. Fix in one shared place if you can (keys queue behind the pending edit, or
the answer is mapped through later changes), not case by case. Also every engine request with no catch.
Work only in ~/.cache/ksav-crew/w-kovertake (branch work/kovertake). Engine: ~/.cache/ksav-crew/uat-bin/ksav serve 127.0.0.1:7952 ; KSAV_CHROMIUM=/etc/profiles/per-user/shaul/bin/google-chrome-stable.
After app edits rebuild with npx vite build only (no cargo, no build:lex). KSAV_ENGINE_URL=http://127.0.0.1:7952 node test/run.mjs <names> serves your dist in front of that engine (test/pageserve.mjs).
See ~/.cache/ksav-crew/pi/kbrowser-report.md for how an earlier run drove the app.
No new controls or redesign: list UI questions. No screenshots. One commit per fix, each with a test. Never push, gh, web, subagents, bare git stash or pkill; stop only
processes you started, by pid. Report as you go to ~/.cache/ksav-crew/pi/kovertake-report.md and create ~/.cache/ksav-crew/pi/kovertake-done when finished.
