# Dream task C: can a writer guess it

Angle: intuition. Write down the rules a writer would expect to hold everywhere (e.g. anything I can do to a note I can do to a note on a note; anything in one box works in another; what I set on a thing applies to its kind only if I say so; what I see is what prints), then check each against the code and list where Ksav breaks it, with evidence. Include the document<->UI correspondence: does each thing in the document have one visible handle in the UI, and the reverse? Rank the breaks by how often a writer of a sefer would hit them.

The owner asked us to "dream" about Ksav: how it could be EXTENSIBLE and FLEXIBLE (most important) and INTUITIVE. This is more than a feature list: we want the few ideas everything else should be made from, so a new kind of thing needs no new machinery and a writer can guess how it behaves. Everything nests without limit (notes on notes, boxes on boxes, headings).

Read the code at ~/.cache/ksav-crew/w-kmerge/ksav (DESIGN.md, engine/src, engine/typst/ksav.typ, app/src) and ~/ksav (spec.md, docs/, decisions/ — read only). It is a Hebrew sefer-writing app; engines are Typst, LaTeX, ConTeXt.

This is READ ONLY. Change no file in any repository, run no build or test, no git writes, no gh, web or subagents. Your only output is your report, under 200 lines, plain English, with file:line evidence. Say what already works well and should be kept. Do not propose a rewrite; give a path of small steps, each useful alone.

Report: ~/.cache/ksav-crew/pi/dreamC-report.md
