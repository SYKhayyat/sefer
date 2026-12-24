# How we work: Claude directing free-pi writers

**A new chat: start with [`NEXT.md`](NEXT.md).**

Written 2026-12-24. Claude Code directs and verifies; several `free-pi-cli` writers
write the code. The driver is `drive.py`, past tasks and reports are in `history/`.

## Roles
- **Writers** (free-pi, model `deepseek-v4.1-flash`): write code and tests, commit on
  their own branch, write a report. No GitHub, no web, no push, no subagents.
- **Claude**: writes tasks, starts writers, merges, builds, runs checks, pushes, closes
  issues. Claude is the gate.
- **Owner**: decides product questions. UI changes are asked first and collected into
  one UI pass (`history/ui-pass.md`).

## One writer, start to finish
Scratch area: `C=$HOME/.cache/ksav-crew` (`$C/pi` for tasks, logs, reports;
`$C/w-NAME` for worktrees). `drive.py` is kept in `$C/pi`.

1. Worktree on its own branch, sharing `node_modules`:

       git -C $C/w-kmerge worktree add -b work/X $C/w-X work/kint
       ln -s $C/w-kmerge/ksav/app/node_modules $C/w-X/ksav/app/node_modules
       cp -rn $C/w-kint/ksav/app/src/lexpkg $C/w-X/ksav/app/src/

2. Write `$C/pi/X-task.md`. The writer sees only this file, so it must hold: the goal
   and why, the worktree and branch, its own engine port, how to test, what not to do
   (no UI redesign, push, `gh`, web, subagents, bare `git stash`, `pkill`), where to
   write the report, and "create `$C/pi/X-done` when finished".
   `history/kovertake-task.md` is a good example.
3. Start it in the background:

       cd $C/w-X && python3 $C/pi/drive.py $C/pi/X-task.md $C/pi/X-done $C/pi/X-log.bin 180

   The last argument is the limit in minutes.
4. Read `X-report.md`, merge the branch into `work/kint`, check, push.

## Things that bite
- A running writer cannot be sent a message. Stop it or let it finish.
- `drive.py` exits 0 even when the writer stalled: check the done file and report.
- It answers free-pi's own dialogs (keeps the current version; continues unattended).
  It stops after 25 silent minutes.
- Writers never have GitHub: paste issue text into the task.
- Writers that touch the same files cause merge conflicts; split by area.

## Pace and builds
- Many writers, few builds: let writers finish, then one build and check pass.
- The laptop has 11 GB of RAM and has frozen: about 3 writers plus 1 build is safe.
- Serialize cargo with `flock $C/build.lock`, `CARGO_INCREMENTAL=0`, `-j 2`, and one
  shared `CARGO_TARGET_DIR`. Delete finished target directories.
- Full check: `gate-kint.sh` (about 20 minutes). Lint is `npx eslint src`, not `.`.
- Browser tests: `npx vite build` first; set `KSAV_CHROMIUM`; set
  `KSAV_ENGINE_URL=http://127.0.0.1:PORT` (a running `ksav serve`) or tests that need
  the engine skip.
- "Green" means a run that completed and passed, not a cancelled one. Close issues
  only once the fix is on `main` and green.

## State on 2026-12-24
- **This repo's `main` does not have the recent Ksav work.** The newest Ksav code is
  `work/kint` in `SYKhayyat/ksav` (600+ commits not here).
- `work/gmerge` here: Girsa merge work, never built or checked.
- `SYKhayyat/ksav` `work/kint`: CI was still running; merge to `main` only if green.
- `refs/archive/work/kovertake` (ksav): unfinished fix for typing ahead of the engine.
- Open: Ctrl+Enter inside a note did nothing in one check (unconfirmed); custom list
  markers fall back past 9 levels; full test suite not re-run since the last merges.
