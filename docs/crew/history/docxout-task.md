# Task: a real .docx export, in the engine (Ksav #482)
Cwd: ~/.cache/ksav-crew/w-docxout, branch work/ds14-docxout. Today app/src/exports.ts `exportWord` writes HTML under a .doc name. The writer asked for a genuine .docx. In Rust (ksav/engine), answer a 'format'-style service that turns a ksav document into a real OOXML package: paragraphs, headings, bold/italic/underline, lists, tables, footnotes as real Word footnotes, images, RTL/Hebrew properties (bidi, rtl runs, complex-script fonts). What has no Word equivalent keeps its text and is reported as a warning. Build from the document model the other backends use, not from HTML. Add tests that open the zip and check the parts. Do NOT switch the menu item or change any label; describe that change in the report. Note work/ds7-docx moves Word IMPORT into the engine: read it and share its zip/XML dependency.

## Rules (writer-only task)
- Work only in this worktree. You write code; builds are batched later. Do NOT run cargo build/check/clippy/test, npm test or tsc. 'cargo fmt' is fine. Read real types and signatures first.
- Write tests alongside (unrun is fine; say so). One commit per issue or step. Never push, gh, web or subagents. Never bare git stash, pkill or cargo clean. Do not commit .comtai/ or other tool files.
- No user interface changes: describe the UI needed in the report (collected for one design pass).
- Report to ~/.cache/ksav-crew/pi/docxout-report.md, then create ~/.cache/ksav-crew/pi/docxout-done.
