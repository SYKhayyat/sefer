# Task knest: notes on notes survive export at any depth (write only)

Worktree: ~/.cache/ksav-crew/w-knest (branch work/knest). Read ~/.cache/ksav-crew/pi/kexidx-report.md.
Owner requirement: everything nests without limit (notes on notes on notes, note boxes, headings, tables, lists in notes).
Today Word, ODT and EPUB flatten a note inside a note into plain text. Make every export format keep it as a real note with its own
number/series, marker at the right place and its own anchors, at any depth. EPUB and HTML can nest freely. Where a format forbids a
note inside a note (Word, ODT: check the spec facts you know), use the closest native structure that keeps marker, number, order and
a two-way link (for example a second note series gathered under the parent or as endnotes), and say which you chose and why.
Then audit every writer (docx, odt, epub, latex, context, markdown, org, html, plain) for any other place where nesting is lost or
capped (tables, lists, parallel text or formatting inside notes) and fix it. Add tests with depth 4 or more.
Do NOT run cargo: read types and signatures with care. No gh, web, subagents, bare git stash or pkill; never push. Commit per format.
Report to ~/.cache/ksav-crew/pi/knest-report.md
