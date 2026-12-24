# klag: ribbon boxes lag a frame behind the engine's answer
Worktree: ~/.cache/ksav-crew/w-klag, branch work/klag. See pi/kedit3-report.md "UI needed" item 1: wire edits.ts onEditAnswer to the ribbon's alignment buttons (refreshAlignState), the paragraph-style box and the font boxes so they redraw when the shelf answer lands. Wiring only, nothing visibly new. Also item 3 (a note marker's raw snippet for one frame) if it can be fixed without UI. Tests.

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/klag-report.md; when finished, create ~/.cache/ksav-crew/pi/klag-done.

## Resume (review finding)
The shelf key `insertedit:snippet:<from>:<to>` in app/src/insertion.ts ignores the snippet. Insert a footnote, undo (same document text), choose an endnote at the same position: the shelf returns the footnote marker. Put the snippet (and anything else the answer depends on, such as dirLang()) in the key, for snippetAt and snippetAtNow. Check other shelf keys in the app for the same mistake. Add a test. Commit, append to your report, create the done file again.
