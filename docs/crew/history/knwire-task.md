# Redraw when the engine's note index arrives (Ksav)

Work in ~/.cache/ksav-crew/w-knwire/ksav (branch work/knwire). Read ~/.cache/ksav-crew/pi/knotes-report.md first.

The note index now comes from the engine and arrives a round trip after a document opens.
Nothing reacts when it lands, so: a newly opened document with no saved window opens as the body
alone (no notes box), the notes pane shows the empty state, and the context bar omits Notes.

Fix this with wiring only, using the indexGeneration() / installIndex hook:
1. When the index installs, re-derive the default window layout for a document that has no saved
   window, but only if the user has not changed the windows since opening. Saved windows stay as they are.
2. When the index installs, dispatch an editor update so the notes pane, narrowed notes boxes,
   and the context bar redraw.
No new visible design: no spinner, no "opening" state, no new strings. Add tests in app/test for
both, including the case where the user changed the windows before the answer arrived, and a
stale answer for a previously open document. Keep the fence files in app/test/rules passing
(node ksav/app/test/rules/readers.mjs runs without a build).

## Writing only
Do NOT run cargo, npm test, tsc or any build, not even once: memory is short and a later batch compiles everything. `node --check` or one small node test file is fine. Read the issue file first, check what the tree already has, do not redo it. Commit each step. No new buttons or screens: list UI needed in your report.


## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).

- Report to ~/.cache/ksav-crew/pi/knwire-report.md; when finished, create ~/.cache/ksav-crew/pi/knwire-done.

## Resume
Your commit 73f6ba15 is good. Two follow-ups, one commit each, same rules:
1. Make the window derivation one-shot: after the FIRST index answer for the opened document, drop the `derivedWindow` record (whether or not the shape changed), so typing a first note never grows a box later. Add/adjust a test.
2. Fix the boot path you reported: `layout.ts` `render()` restoring a derived layout without going through `openDoc` must record it too (same rules: never replace a saved window or one the user changed).
Append to your report, then create the done file again.
