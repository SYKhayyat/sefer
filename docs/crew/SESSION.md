# Session state, 2026-12-24 evening

Read with NEXT.md and README.md. Everything local is under `~/.cache/ksav-crew`; crew scripts are in `pi/`.

## Owner rulings (today)
- #386 / #387: carry the patched typst-layout, with a watch that reports upstream changes (task `vendor-layout`).
- #44: keep the Export row; review it in the UI pass (ui-pass.md).
- Closing a tab with unsaved changes must not lose them: must fix (task `fix-closetab`).
- #315 (branch work/k316, process-log deletion): merge eventually, after the branch is green.
- The owner invited questions. Open ones: pi/owner-questions.md.
- Merge to main when CI is green, then close the issues in pi/close-when-on-main.txt. The Otzar email and upstream Typst
  reports wait for the owner; do not touch design/.

## Where it stands
- sefer main = beb3b5c4, CI green. ksav/ there is older than ksav work/kint.
- ksav work/kint = 6aeb8e03, pushed. Red on the last finished CI run: editor, assembled app, latex (typfile only),
  browser (2 paste checks); browser-slow has not finished a run.
- Writers running: ci-assembled, integ-editor, ci-paste, vendor-layout, fix-closetab. Each commits on work/<name> in
  w-<name> and writes pi/<name>-report.md and pi/<name>-done.
- When bringing kint into sefer, keep sefer's escaping in engine/src/escape.rs and app/src/typst-escape.ts (a slash is
  escaped when it opens or closes a comment), which kint does not have.

## How to run it
- Start writers: a roundN.py that makes tasks (copy round16.py), then `python batch.py <parallel> <list-file>` in the
  background. The batch holds the laptop awake, stops runaway build outputs over 8 GB, and exits when done.
- Per cycle: merge a finished branch into w-kint, `bash pi/gate.sh <w-gate at that commit>`, push that commit, watch CI.
- Rule for now: no new bug hunts until ksav CI is green; one writer per red job.
