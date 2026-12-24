# knote2: the owner's footnote bugs — find the cases the fix misses
Worktree: ~/.cache/ksav-crew/w-knote2 (branch work/knote2).

The owner reports, again: "there is a note box, which shows the first line, and is not wysiwyg, and a base box, which is wysiwyg, but still has part of the fn text on bottom."
Two symptoms: (A) the notes box shows only a note's first line and shows it raw, not drawn; (B) the body box still shows part of a note's text.
pi/notes-report.md (in ~/.cache/ksav-crew/pi) describes the first fix; later commits made the note index engine-only (notes.ts notesIn, indexGeneration). Do NOT assume the fix works.

Read ksav/app/src/notes.ts, ksav-lang.ts, noteschooser.ts, styles.css, narrowing.ts and the engine's note index. For every note command the engine knows (footnote, endnote, margin, side notes, all named channels, Hebrew and English spellings), and for: multi-line bodies, blank lines inside a note, a note whose bracket starts on the next line, deferred markers and definitions, nested notes, notes in lists/tables/headings, very long one-line notes that wrap, the moment while the engine answer is still pending, and a failed engine answer — trace what each box draws. Fix every case that shows A or B, with a test for each. test/rules/noteswriter.mjs is the browser check; extend it.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/knote2-report.md; when finished, create ~/.cache/ksav-crew/pi/knote2-done.
