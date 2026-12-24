# Task: engine bugs found by the UAT hunters (write only)

Worktree: ~/.cache/ksav-crew/w-kengx (branch work/kengx). Work only there. Commit each fix by path.
You have no gh and no web. Do NOT run cargo (builds are batched later by someone else). Write the code and a test for each fix
with care, so that it compiles: read the types and signatures you use.

Bugs (details in ~/.cache/ksav-crew/pi/uatprint-report.md and uatnav-report.md):
1. HTML export loses parallel text and side notes (the exporter warns "grid was ignored during HTML export"). The app now
   falls back to page images; make the engine emit real HTML for these, so the words stay selectable text.
2. Table of contents is written to HTML (and check Word/ODT/EPUB too) as a code block, not a list of headings.
3. `commandedit` `entity-at`, unwrap and remove answer null when the selection is exactly the whole command node
   (from = node start, to = node end). It should answer with that node.
For each, check the whole family (every export format, every node kind), not just the one repro. "Everything nests without
limit": a parallel inside a note inside a table cell must work too.

Report to ~/.cache/ksav-crew/pi/kengx-report.md: what you changed, what is unverified, anything you could not do.
