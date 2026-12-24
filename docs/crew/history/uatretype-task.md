# Task uatretype: rewrite our corpus documents by hand in the app and measure how smooth it is

Work only in ~/.cache/ksav-crew/w-uatretype (branch work/uatretype). The owner asked for this: compiling the corpus only proves the engine accepts a finished file. Rewriting it goes through everything a writer touches.

Corpus: ksav/app/test/rules/corpus/*.org (see SOURCES.md).

Build a harness ksav/app/test/rules/retype.mjs that takes a corpus document (or a chosen section) and WRITES IT AGAIN in the real app, as a writer would in the writer view: type the prose with real key presses, make headings, lists, tables, footnotes, notes in notes and formatting with the app's own keys, menus and buttons, never by typing raw markup. Then also do editing passes: rewrite a paragraph in the middle, rewrite a note, insert a heading above existing text, move a passage with cut and paste, undo all the way back and redo. Run at a calm typing speed and at a very fast one (before the engine answers).

After every step check and record:
- the text is exactly what was typed, and the structure matches the original document;
- the caret is where a writer expects; no jumps;
- no raw markup visible; nothing shown twice or nowhere; notes and note boxes whole;
- the text does not jump on screen while typing (element geometry), and nothing clips;
- time from key press to the character on screen, and until boxes/preview settle;
- actions that needed more steps than they should, and anything that could NOT be made from the UI at all (a major finding);
- console errors.
Print a table per document: faithful yes/no, friction events by kind, worst latency. The harness stays in the repo so this can be rerun; it must report honestly (a step it could not perform is a failure, never a skip).

A built binary is at ~/.cache/ksav-crew/uat-bin/ksav. Run: that path `serve 127.0.0.1:7906` (stop only your own process by pid). Headless Chrome: /etc/profiles/per-user/$USER/bin/google-chrome, using the helpers ksav/app/test/rules/noteswriter.mjs uses. No screenshots or images. Other workers are fixing bugs in tables, lists, folding and the notes box; here the harness comes first. Then fix, in ksav/app, the worst friction you find, one commit each. Do NOT run cargo: report engine bugs with the repro. No new controls or redesign: list UI questions in the report. Commit early and after each working piece. Never push, gh, web, subagents, bare git stash or pkill.

Write your report as you go to ~/.cache/ksav-crew/pi/uatretype-report.md
