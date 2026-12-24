# Task shemos2: finish shemos replacement and nikud/taamim stripping on export

## #44 Print/export: nikud/taamim stripping + shemos kedoshim replacement options
Otzaria (open here, v0.9.96) offers this on its printing screen: the commentary print builder cleans HTML only, and nikud/taamim removal plus shemos-kodash replacement happen at PDF creation per the user's choices in the print dialog (see lib/printing/commentary_print_builder.dart header + printing/view/printing_screen.dart).

Ksav has nothing equivalent. Verified: no nikud/taamim/shemos handling anywhere in ksav/app/src/*.ts or ksav/engine/src/*.rs outside bidi classing and a refresh nikud flag.

Why it must be added: a sefer is a printed object and this is halacha of printing sefarim, not a theme. Writers retyping a daf with nikud to print clean, or hand-replacing shemos before every export, will do it wrong by hand. Ksav already owns per-document page setup (exports.ts wordEnvelope reads docConfig); these three toggles belong beside it on every route that makes pages (PDF/print, and arguably the Word handoff).

Suggested shape: three per-export (not persisted) options — strip nikud, strip taamim, replace shemos — applied at export time so the source never loses information. At minimum on PDF/print; state explicitly what the Word/HTML routes do.
Verification 2026-09-09: VALID (FP suspicion 10%). Feature request nikud/taamim strip + shemos replacement; valid proposal. Never closing; suspicion only.

<!-- triage-ddrr -->
**Triage — Difficulty 2/5, Risk 4/5**
- Why: Three per-export toggles; wrong shemos handling violates print halacha silently
- Risk: Silent halachic violation
- Full table: `triage.csv` in repo root (D=difficulty, R=risk, 1-5 each).

Owner's decision: the writer keeps a replacement table (a turns into b); because a writer may not want to type the holy name, also ship a ready-made rule set as an optional add-on they can switch on. Some of this may already be on the branch (git log --grep '#44'): check, then finish what is missing in engine and export paths.

Work only in ~/.cache/ksav-crew/w-shemos2 (branch work/shemos2). Do NOT run cargo and do not build (write Rust carefully; report what needs compiling). You may
run single node tests in ksav/app. Fix the whole family, not one example, one commit each, each with a small test.
No new controls or redesign: list UI questions. No screenshots. Never push, gh, web, subagents, bare git stash or pkill; stop only your
own processes by pid. Write the report as you go to ~/.cache/ksav-crew/pi/shemos2-report.md and create ~/.cache/ksav-crew/pi/shemos2-done when finished.
