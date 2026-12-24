# Task ktoc: a real table of contents in Word, ODT and EPUB (write only)

Worktree: ~/.cache/ksav-crew/w-ktoc (branch work/ktoc). Read entry 2 of ~/.cache/ksav-crew/pi/kengx-report.md.
Today #תוכן / #toc is dropped from Word, ODT and EPUB (and Markdown/Org). Add a contents block to the model (model/lower.rs and each
writer) so every export writes a real list of the headings, all levels without limit, with links where the format has them (Word: a
real TOC field with entries; EPUB and HTML: anchors). Also the lists of figures/sources/indexes if they are dropped the same way:
report which. Add tests.
Do NOT run cargo (someone else owns the build): read types and signatures with care. No gh, web, subagents, bare git stash or pkill;
never push. Commit per format or per logical step. Report to ~/.cache/ksav-crew/pi/ktoc-report.md
