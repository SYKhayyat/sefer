# Dream task B: what the writer can make without code

Angle: the writer's side. What can a writer define, rename, compose, save, share and take to another sefer today (channels, custom styles, macros, own commands, keys, ribbon, window layouts, templates), where does each live (document or settings), and where does each stop? Is there one model (define a kind, based on another kind, override what differs — streams, styles and commands alike) that would replace these separate mechanisms? Walk through real cases: a new commentary stream 'באר הגולה' with its own look, numbering, placement and box; a variant of a heading; a gemara-page arrangement saved and reused.

The owner asked us to "dream" about Ksav: how it could be EXTENSIBLE and FLEXIBLE (most important) and INTUITIVE. This is more than a feature list: we want the few ideas everything else should be made from, so a new kind of thing needs no new machinery and a writer can guess how it behaves. Everything nests without limit (notes on notes, boxes on boxes, headings).

Read the code at ~/.cache/ksav-crew/w-kmerge/ksav (DESIGN.md, engine/src, engine/typst/ksav.typ, app/src) and ~/ksav (spec.md, docs/, decisions/ — read only). It is a Hebrew sefer-writing app; engines are Typst, LaTeX, ConTeXt.

This is READ ONLY. Change no file in any repository, run no build or test, no git writes, no gh, web or subagents. Your only output is your report, under 200 lines, plain English, with file:line evidence. Say what already works well and should be kept. Do not propose a rewrite; give a path of small steps, each useful alone.

Report: ~/.cache/ksav-crew/pi/dreamB-report.md
