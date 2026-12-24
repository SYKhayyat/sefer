# Task uatbig: use the app like a writer and find what is broken

Work only in ~/.cache/ksav-crew/w-uatbig (branch work/uatbig). The owner found a footnote bug within a second of using the app (note box shows only the first line and is not WYSIWYG, note text left in the body box). That is one example: our tests passed because they only try cases someone thought of. Your job is to USE the real app and find everything a person would see is wrong.

A built binary is at ~/.cache/ksav-crew/uat-bin/ksav (wait for it if missing). Run it: ~/.cache/ksav-crew/uat-bin/ksav serve 127.0.0.1:7910  (your port; stop only your own process by its pid). Drive it with headless Chrome at /etc/profiles/per-user/shaul/bin/google-chrome using the helpers that ksav/app/test/rules/noteswriter.mjs uses. Use real clicks and real key presses, Hebrew text with niqqud, mixed direction, long documents, several things combined, fast typing before the engine answers. After each action look at the DOM and element geometry as an eye would: visible raw markup, clipped or overlapping boxes, text shown twice or nowhere, caret jumping, lost text, dead buttons, console errors, undo not restoring. No screenshots or images.

Your area: large real documents: build ones of hundreds of pages from the corpus in ksav/app/test/rules/corpus, with thousands of notes. Measure opening, typing, scrolling, switching boxes, searching, preview and export; find freezes, lag, blank areas while scrolling, stale or wrong boxes, memory growth. Fix causes, not symptoms.

For each bug: a repro in ksav/app/test/rules/uat-uatbig.mjs that fails, then fix the whole family in ksav/app and commit per fix. To verify a fix in the browser rebuild only the front end (npm run build:lex && npx vite build) and serve it through vite dev or preview against your engine. Do NOT run cargo (another worker owns the build): report engine bugs with the repro. No new controls or redesign: list UI questions in the report. Write the report as you go, one entry per bug, so nothing is lost if time runs out. Never push, gh, web, subagents, bare git stash or pkill.

Write your report to ~/.cache/ksav-crew/pi/uatbig-report.md

