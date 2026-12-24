# Dream task A: what a new thing costs

Angle: trace what it takes today to add (1) a new kind of note or apparatus, (2) a new command, (3) a new box part/mode/link, (4) a new output engine. List every hand-kept list, hard cap and per-name special case on the way (one command name is spelled in ~19 files). Then design the ONE declaration a kind of thing should have, from which palette, lexer, note index, boxes, styles panel, and each engine's output follow. Test it on real commands: which fit, which do not, and why.

The owner asked us to "dream" about Ksav: how it could be EXTENSIBLE and FLEXIBLE (most important) and INTUITIVE. This is more than a feature list: we want the few ideas everything else should be made from, so a new kind of thing needs no new machinery and a writer can guess how it behaves. Everything nests without limit (notes on notes, boxes on boxes, headings).

Read the code at ~/.cache/ksav-crew/w-kmerge/ksav (DESIGN.md, engine/src, engine/typst/ksav.typ, app/src) and ~/ksav (spec.md, docs/, decisions/ — read only). It is a Hebrew sefer-writing app; engines are Typst, LaTeX, ConTeXt.

This is READ ONLY. Change no file in any repository, run no build or test, no git writes, no gh, web or subagents. Your only output is your report, under 200 lines, plain English, with file:line evidence. Say what already works well and should be kept. Do not propose a rewrite; give a path of small steps, each useful alone.

Report: ~/.cache/ksav-crew/pi/dreamA-report.md
