# Task kbrowser: make the browser checks pass on the merged branch

Work only in ~/.cache/ksav-crew/w-kbrowser (branch work/kbrowser). A fresh release engine with today's app embedded is at ~/.cache/ksav-crew/uat-bin/ksav:
run it as `~/.cache/ksav-crew/uat-bin/ksav serve 127.0.0.1:7941` and point checks at it with KSAV_DEV_URL=http://127.0.0.1:7941
KSAV_CHROMIUM=/etc/profiles/per-user/shaul/bin/google-chrome-stable. After changing app code, rebuild the front end
(npm run build:lex && npx vite build in ksav/app) and serve your dist in front of the same engine. Do NOT run cargo.

1. node test/rules/noteswriter.mjs gives 118/125. Failures (log: ~/.cache/ksav-crew/br-noteswriter.log):
   - "channels" and "spaced bracket": after opening a file and reloading, the WELCOME document shows instead of the file.
     A writer must never lose the open document on reload, however fast. Find out if that is the app (persisting too late) or the harness.
   - "UAT 9" / "UAT 10": Ctrl+Enter / Enter with the caret in a note in the notes box changes nothing. The owner's own UAT rows.
   - "nested box: the body box holds only markers": body shows one marker; decide whether the app or the expectation is wrong.
2. Run every node test/rules/uat-*.mjs and test/rules/retype.mjs, and fix what is the app's fault.
3. The owner's bug: in the writing view the notes box must show each note whole and drawn (not only its first line) and the body box
   must hold only markers, never note text at its bottom. Also check: the FIRST note typed into an empty document shows in the notes
   box at once, and note marks of one note do not show in another note's box.

Fix the whole family, one commit each, each with a test. No new controls or redesign: list UI questions. No screenshots.
Never push, gh, web, subagents, bare git stash or pkill; stop only processes you started, by pid, and stop your servers when done.
Write the report as you go to ~/.cache/ksav-crew/pi/kbrowser-report.md and create ~/.cache/ksav-crew/pi/kbrowser-done when finished.
