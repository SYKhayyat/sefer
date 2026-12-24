# CI red on work/overnight
Commit 495e27fc (#325) made the engine's notes answer send offsets instead of each note's prose (see its diff).
It missed consumers. `node test/rules/understood.mjs` (in ksav/app) now fails on 11 documents with
"Cannot read properties of undefined (reading 'replace')", and CI's mutant `understood-org-notes-inline`
is "red, but not from understood.test.mjs" for the same reason.
Grep EVERY consumer of the notes answer (app/src, app/test, rules, Emacs, desktop, docs) that still reads the removed field,
and make each slice the text by offset. Then run `node test/rules/understood.mjs` and `node test/run.mjs indexmirror`.
The same CI job's other reds (minigui, owners) are expected/known; check only that they are not caused by #325.
