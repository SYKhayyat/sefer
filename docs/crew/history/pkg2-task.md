# Task: #306 broke relative asset paths

Worktree (your cwd): ~/.cache/ksav-crew/w-pkg (branch of your earlier #306 work, commit cad9929f).
Since the prelude became the package @ksav/he, a document's own relative path resolves inside the package:
  cargo test --test assets -> an_image_sent_with_the_request_renders, an_image_with_a_caption_and_alignment_renders FAIL
  "file not found (searched at .../engine/packages/ksav/he/1.0.0/logo.png)" for  #תמונה("logo.png")
Fix it so paths a writer types resolve against the writer's document, for every prelude command that takes a path (images and any other: read, bibliography, include...), in the Typst engine and in the generated/exported .typ and package. Look for every such command, not only the image one. Add a test per command family.
First merge current work into your branch: git merge origin/work/overnight (resolve conflicts; keep both).

Rules: only this worktree. Write all code before building. CARGO_TARGET_DIR=/tmp/claude-1000/s/843171278020/scratchpad/target-ds CARGO_BUILD_JOBS=2 nice; never cargo clean or pkill; PATH=/tmp/texlive-result/bin:$PATH. Before reporting: cargo fmt, cargo clippy --all-targets -- -D warnings, cargo test --test assets, --test facts, --lib. One commit per fix. Never push, never use gh, the web or subagents.
Report to ~/.cache/ksav-crew/pi/pkg2-report.md (FIXED|PARTIAL|GAVE-UP, commit, tests, left), then create ~/.cache/ksav-crew/pi/pkg2-done.
