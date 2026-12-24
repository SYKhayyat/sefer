# Girsa #47 — parallels relation and compare desk (writing-only session)

Branch `work/gpara`, worktree `~/.cache/ksav-crew/w-gpara`. This
session was writer-only: **no cargo / npm / tsc / build was run**, so nothing
written here was compiled or executed. `rustfmt --edition 2021 --check` passes
on the four changed `.rs` files (it parses them); a Python port of the detector
over the real corpus was used to check the detector facts the new test and docs
rely on (**2,697 findings on 23,206 passages of the 39 Tanakh books, exactly the
figure the earlier measurement recorded**).

## What the tree already had (checked, not redone)

- **The relation**: `EdgeType::ParallelTo`, provenance in `Method`
  (`SefariaSeed`, `OtzariaSeed`, `ByHand`, **`MachineFound`** with confidence
  0.4 and `is_curated()` false until a person confirms), repairs over it keyed
  by `name_of(edge)`, redirect resolution, the shipped `גרסה` lens.
- **The detector**: `girsa_link::parallels` (`find`, `write_findings`,
  `Options`) and the CLI `girsa-link-parallels --write`, with its tests and the
  earlier measurement. `write_findings` passes shipped/drawn rows through and
  keeps any machine row named in the reader's personal layer across a re-run.
- **The comparison**: `girsa_app::parallels::{at, compare, Compared::seat}`
  plus MCP `parallels` / `compare`, held by
  `shared_words_are_not_a_parallel.rs` (17 tests before this session).
- **Left as the prior ledger said**: window button/badge (#38), Source Packet
  pair (#64, cross-repo contract, STOP AND ASK), a real-shelf run.

## What this session added (one commit per step)

1. `c61fe1c3` — **`girsa_link::parallels::recall` + `girsa-link-parallels
   --truth <file>`**: score a run against a hand-judged pair list (one
   `from<TAB>to` of girsa segment ids per line), counting a pair found in either
   direction, printing recall and every missed pair. This makes the "measure
   how good automatic is" number re-takeable instead of living only in a
   report. Unit test `recall_counts_a_pair_either_way_round_and_names_the_missing_ones`.
   Also fixed the CLI usage's first line: it had three `<...>` placeholders
   (`<corpus>`, `<slug>`, `<path>`) while the documented invocation in
   `docs/tools.md` gives one non-option word, so
   `every_documented_invocation_carries_the_words_its_tool_requires` would have
   been red; the first line now carries only `<corpus>` and the option forms
   sit below it.
2. `e2c0c168` — **end-to-end acceptance test** in
   `crates/girsa-app/tests/shared_words_are_not_a_parallel.rs`
   (`a_parallel_the_detector_found_is_offered_and_a_rejection_survives_a_re_run`):
   on a fresh fixture shelf whose two seforim carry the words of Shemot 20:2 /
   Devarim 5:6, the test runs the real detector at its defaults, writes the
   `machine-found` row, asserts the lane offers it on the source place with
   method `machine-found` and `is_curated() == false`, opens the comparison
   from both ways round, seats its two non-following columns, rejects it,
   re-runs `write_findings` and asserts `written=0 kept=1` and the comparison
   still refuses `Rejected`, undoes the rejection, then re-imports both seforim
   (fold one place, push the other down a se'if) and asserts the same pair of
   refs follows both moves. The test file's header no longer says nothing in
   this tree detects echoes; `girsa-app/src/parallels.rs`'s header now names
   `machine-found` as a fourth source of the claim.
3. `e15c21ec` — **prose brought back to the tree**: `PLAN.md`'s #47 entry no
   longer says no parallel is generated or that `Method` has no algorithmic
   value; it records the detector, the measured operating point, the
   correction lifecycle, and what is left. `docs/PLAN-2026-12-17.md` item 5 is
   marked ruled and item 13 says the same remainder. `docs/tools.md` names
   `--truth`.

## Measurement (numbers carried from the previous session's run; total re-checked)

- Tanakh, 39 books, 23,206 passages, defaults: **2,697 findings, 1.79 s, 48 MB**,
  **226/262 ground-truth pairs (86.3%)**. My Python port reproduced the 2,697
  findings count exactly on the same corpus.
- Precision: 100 hand-checked findings, **82 true / 18 false (82.0%)**
  (samples 34/40, 24/30, 24/30).
- `mishnah in talmud` quotations: 79/79 in a six-tractate sample.
- **The acceptance pair does not pass through word detection**:
  Shemot 20:1 (`וידבר אלהים את כל הדברים האלה לאמר`) shares no wording with
  Devarim 5:4, and the detector has **no finding at all for `exodus/20:1#520`**
  at the defaults. In that block (Shemot 20:2–14 ↔ Devarim 5:6–18 by the
  earlier truth mapping) 11 of 13 are found; misses are 20:8/5:12 and
  20:11/5:15. The nearest detected parallel to the acceptance pair is Shemot
  20:2 ↔ Devarim 5:6, which is what the new end-to-end test uses; Shemot
  20:1/Devarim 5:4 needs an editorial claim or a ruling.
- Where it fails, plainly: paraphrase and reworded parallels, short quotes
  below the floor, stock formulas (regnal synchronisms, name lists, oracle and
  legal formulas), and the global document-frequency cap is corpus-dependent.

## UI needed (none added — no buttons or screens touched)

Engine and wire are in place; the window needs:

1. **Parallels lane** on the reading desk: a selectable lane listing the
   current line's `parallel-to` links (engine: `girsa_app::parallels::at`).
   Each row shows a visible provenance badge — shipped / by-hand /
   **machine-found** (e.g. "נמצא אוטומטית") and never renders a machine-found
   row as curated fact until `confirmed`. Rows keep the engine's confidence
   order (machine-found 0.4 sits below seeds and by-hand).
2. **Jump to parallel from the unit**: a row/action that moves the pane to the
   parallel's place (or opens the comparison desk on the pair). The issue's
   "jump to parallel" is not a separate engine function yet beyond `seat`.
3. **Compare desk**: a two-column tab from `Compared::seat` (vertical split,
   neither column follows the other), each side at its own ref with its words;
   show the refusal text (`Refused`) when the two places are unjoined, joined
   by a non-parallel link, rejected, gone, or now one place; show `moved` when
   a ref was re-resolved under re-segmentation. Make the comparison position a
   sendable pair of refs (Tauri command wrapping `parallels::compare`; MCP
   already has `parallels`/`compare`), so reopening from a pair works.
4. **Reader corrections on a machine-found row**: confirm, reject, retype,
   reanchor span, pin span — all already go through `Repairs` keyed by the edge
   name; the UI needs the buttons/feedback, hides a rejected row from the lane
   (keeps it in the line's links list to undo), and shows "rejected in your own
   layer" from the comparison. A hint that confirming makes it curated fact.
5. **Source Packet**: a comparison or parallel as a pair/tuple of refs in the
   packet — blocked on the cross-repository contract (#64), do not build until
   ruled.

## Verified / not verified

- **Checked statically**: edits parse (rustfmt), API names/signatures read
  against `girsa-link`/`girsa-app`/`girsa-corpus`; detector fixture behaviour
  reproduced with the Python port; ledger/ordered-plan constraints read against
  `the_plan_says_each_thing_once.rs`.
- **Not run**: `cargo build`, `cargo test`, clippy, `node tools/verify.mjs`,
  anything on a real shelf, the Tauri window. The new unit test, the rewritten
  end-to-end test and `--truth` are therefore *written, not run* — the batched
  build is the first compile.
- **Not touched**: the Source Packet contract (`sefer-crates/girsa-source`,
  #64 stop-and-ask), `app/src` TypeScript, `app/src-tauri`, corpus data, and
  the earlier measurement's ground-truth file (it was not kept in the tree;
  `--truth` accepts one).
