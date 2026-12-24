## #445 FIXED
commit: 75433d11  test: scanincremental  left: nothing (the preview's open cost stays under the fence's 12-scans-per-page ratchet)
## #238 NEEDS-OWNER
commit: none  test: none  left: the original measured claim is already false — since 9263a9f a keystroke rescans only the changed window (spans.ts::rescan) and the note index is the engine's notes service (noteindex.rs, installed by indexmirror.ts; #320 removed the slow answer that gated its miss path). The remaining half — moving the scan into the engine and retiring spans.ts's scanner — is explicitly gated on the owner's keystroke-budget ruling (docs/PLAN-2026-12-01-perf.md item 3, "Not worth doing" 1) and is the ownership decision of #443.
## #320 FIXED
commit: 5d6d348d  test: noteindex, note_oracle  left: the answer still carries every row in full; the changed-rows wire protocol noted in the issue's comments (both sides) is not done.
## #373 PARTIAL
commit: 81afe874  test: words, scanners  left: step 1 of the programme is done and fenced — the engine's `words` service equals `plaintext.ts` over the corpus and ranges; `plaintext.ts` itself is not deleted, its eight readers still answer in the view, so the DEBT entry (now naming the `words` service) and the `view does not answer it too` owners row remain, and `plaintextcost.test.mjs` still holds the long-way definition until that deletion.
