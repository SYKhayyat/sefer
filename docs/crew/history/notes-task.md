# Task: footnotes are broken in the writing view. Fix it.

You work in ~/.cache/ksav-crew/w-notes, a git worktree of Ksav on branch work/ds10-notes.

The owner, verbatim: "right now we have the same error that we have, as we mentioned in uat, where
there is a note box, which shows the first line, and is not wysiwyg, and a base box, which is wysiwyg,
but still has part of the fn text on bottom. it is very broken". Also "still no wysiwyg for footnotes".

Wanted:
1. The notes box shows each note WHOLE (not its first line), drawn the same WYSIWYG way the body is
   (bold, lists, headings and so on rendered, markup hidden), and editable in place.
2. The body box shows only the note's marker. No part of any note's text appears in it, anywhere,
   including at the bottom (check deferred bodies #גוף_הערה, multi-line notes, unclosed brackets,
   notes inside notes and inside lists, notes off screen when the decoration pass starts).
3. In UAT.org, lines 9-10: a new paragraph inside a note must work, and Enter in a footnote inside a
   list must not write a literal list-item command.

REPRODUCE FIRST, in a real browser: you MAY run npm, the dev server and headless Chromium
(KSAV_CHROMIUM=/nix/store/b3zmxxdfbv1q13fy1vkgxaszmnkwkf0z-chromium-151.0.7922.137/bin/chromium),
and take screenshots in that headless browser only. Start from the layout a new user gets, and from
UAT.ksav. Write a browser rule check that fails today and passes after. Run only the checks you touch,
not the whole suite. Wait while another cargo or ld process is running or less than 3G is free; any
cargo build uses CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=~/.cache/ksav-crew/target nice.
Stop only processes you started, by their pid.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- Report to ~/.cache/ksav-crew/pi/notes-report.md (what was broken and why, what changed, commits, screenshot paths).
