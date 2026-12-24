# Task: four CI failures on work/overnight

Worktree (your cwd): ~/.cache/ksav-crew/w-ci6 (branch work/ds3-ci6). Logs of the failed run (commit d6ffaf1d): ~/.cache/ksav-crew/pi/ci6-latex.log and ci6-browser.log.

1. engine (all OSes): cargo test --test apparatus -> a_note_heading_leaves_the_document_outline_alone FAILS (reproduces here). A heading inside a note steps the document's heading counter. Probably from #69 (commit "per-level templates and independent counters"). Fix the prelude, keep #69's behaviour.
2. typfile.mjs: "the prelude has not grown past 534000 bytes" - it is now 541414+. Read why the limit exists. Prefer shrinking what recent commits added (duplication, over-long comments if they are shipped bytes); raise the limit only if the growth is justified, and say why in the report.
3. browser: node test/rules/firstminute.mjs -> "the box that follows names the one box it points at (#349, #460)" red.
4. latex: node test/rules/engines.mjs -> siach-shai-shabbos-perek-1, context: "every note's marker reaches the page at its entry" 44 of 45 marked. A new break, find the cause; do not just list it in expected.mjs.
The `~ expected` lines and the ✗ lines inside mutant output are not failures.

Rules: only this worktree. Write all code before building. CARGO_TARGET_DIR=/tmp/claude-1000/s/843171278020/scratchpad/target-ds CARGO_BUILD_JOBS=2 nice; never cargo clean or pkill; PATH=/tmp/texlive-result/bin:$PATH. Before reporting: cargo fmt, cargo clippy --all-targets -- -D warnings, cargo test --test apparatus --test assets --test facts, --lib, and the three node checks above. One commit per fix. Never push, never use gh, the web or subagents.
Report to ~/.cache/ksav-crew/pi/ci6-report.md (FIXED|PARTIAL|GAVE-UP per item, commit, tests, left), then create ~/.cache/ksav-crew/pi/ci6-done.
