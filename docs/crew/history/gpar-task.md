# Task: automatic parallel detection, and measure how good it is (Girsa #47)
Cwd: ~/.cache/ksav-crew/w-gpar, branch merge-parallels. Owner's decision: Girsa finds parallels by itself, labels them machine-found, and the reader can fix them (reject, retype, adjust the span). Engine and data layer only; describe UI in the report.
1. Detector: text overlap (shingles/alignment over words, nikud and taamim stripped, spelling-tolerant where cheap). No downloaded models, no network. A machine-found link is never confused with a shipped or drawn one; a reader's rejection or fix survives re-running.
2. Measure on real text: corpus at ~/ink-land/girsa/corpus (READ ONLY; write output only under your worktree or /tmp/claude-1000/s/168637437387/scratchpad). Ground truth: known Tanakh parallels (II Sam 22/Ps 18, Ps 14/53, I Chr 17/II Sam 7, Isa 36-39/II Kings 18-20, Jer 52/II Kings 25, Ezra 2/Neh 7, Ex 20/Deut 5), plus any parallel-typed links the corpus already carries. Also sample Mishnah/Tosefta/Bavli pairs. Report recall and precision (hand-check a sample of at least 30 found pairs and list them with their words), run time and memory, and the thresholds tried. Say plainly where it fails (paraphrase, short quotes, stock phrases).

## Rules
- You MAY build and run, but only the crate you need. Wait while another cargo or ld is running or available memory is under 3G. Use CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=~/.cache/ksav-crew/target-girsa nice. Stop if free disk is under 20G.
- Work only in this worktree. One commit per step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or corpus text beyond short fixtures. No UI changes.
- Report to ~/.cache/ksav-crew/pi/gpar-report.md, then create ~/.cache/ksav-crew/pi/gpar-done.

## Restart note
The computer restarted while this task was running. Uncommitted changes and recent commits in your tree are your own earlier work: read git status and git log, keep what is good and continue. /tmp was cleared, so put temporary files and build output under ~/.cache/ksav-crew (Girsa builds: ~/.cache/ksav-crew/target-girsa).
