# Task friction: rewriting a document by hand must be smooth

Work only in ~/.cache/ksav-crew/w-friction (branch work/friction). Release engine: ~/.cache/ksav-crew/uat-bin/ksav serve 127.0.0.1:7951 ; KSAV_CHROMIUM=/etc/profiles/per-user/$USER/bin/google-chrome-stable.
After app edits rebuild with npx vite build only (no cargo, so no build:lex) and serve your dist in front of that engine. See ~/.cache/ksav-crew/pi/kbrowser-report.md for how the last run did this.

ksav/app/test/rules/retype.mjs rewrites corpus documents by hand. ~/.cache/ksav-crew/pi/kbrowser-report.md says its remaining NOT FAITHFUL rows are
"friction" (structure / layout / note-not-whole), e.g. synth-multiline-note.org still reports note-not-whole. Do NOT accept that label.
The owner judges by what a writer sees: a note not shown whole, something that looks weird, a step that needed a workaround, text that
moved, lag. Go through every row, for notes AND everything else (headings, lists, tables, boxes, RTL, commentary), find the cause, and
fix the whole family. If a row is truly the harness's fault, prove it and fix the harness. One commit each, each with a test.
No new controls or redesign: list UI questions. No screenshots. Never push, gh, web, subagents, bare git stash or pkill; stop only
processes you started, by pid. Report as you go to ~/.cache/ksav-crew/pi/friction-report.md and create ~/.cache/ksav-crew/pi/friction-done when finished.
