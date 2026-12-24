# #269 LaTeX: channel placements other than the foot are set at the foot

Found while writing the LaTeX emitter (BACKENDS.md §9 step 3).

`ksav.sty`'s `\ksavchannel` maps every channel to a reledmac footnote series. Only `foot` is honoured; any other placement prints a package warning and lands at the foot. The capability table only calls `Top` approximate, so end and document placements are reported as Native while being printed at the foot.

Fix, per placement:
- **end** / **document**: reledmac endnotes (`\Xendnotes`, `\doendnotes{X}`), printed at the end or where the document asks.
- **side**: reledmac sidenotes, or `\marginpar`.
- **top**: approximated as a separate foot series (already in the table).

Then make the table and `ksav.sty` agree. A test should cover each placement.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

## comment
State on the overnight branch: end, section and file placements are kept and printed there (tests a_channel_at_the_end_is_kept_and_printed_there, kept_notes_build_with_lualatex), and the capability report now says 'approximate' for side/outside/inside/right/left/body instead of native. Still open: real side notes in LaTeX.
# #264 ConTeXt column sets run left to right under r2l

`\definecolumnset[daf][n=3]` under `\setupalign[r2l]` with `bidi=global` numbers its columns from the left. Commentary then flows left to right around the central span. A gemara page or a #43/#65 layout built on column sets needs the column order set explicitly. Find the column set option, or reverse the spans in the emitter, before step 8 builds on it. `spike/backends/verify/grid.tex` reproduces it.

Found in the backends spike (#260, `decisions/2026-11-30-backends-spike.md`).

## comment
Checked: nothing in the ConTeXt emitter or ksav-env.tex uses column sets yet, so this is a constraint on future #43/#65 work, not a live bug.
# #276 A list or map argument has no TeX form

A list or a dictionary as a call's argument — `#הגדרות_סימונים((…))`, a table's columns, any `..opts` that takes a map — has no TeX form. The capability table says so (`Feature::Argument(ArgShape::List | Map)`, refused on LaTeX and ConTeXt), and the LaTeX writer refuses such a call out loud.

`ksav.sty` bodies take `key={value}` lists and positional groups. A list could go as a `{a}{b}{c}` group sequence or an l3 seq, and a map as a nested `key={…}` list, which `l3keys` reads. Which shape each command's body wants is per command, so the body spec (`\ksavdefine{name}{spec}`) needs a way to say it — e.g. a spec letter for a key-value map argument.

Found while doing BACKENDS.md step 5.



# #271 Emitted source has no map back to the document's lines

The `emitted` view (BACKENDS.md step 4b) shows what the document's engine is handed: `document.tex` for LaTeX. Nothing ties a line of that text to the line of the document it came from.

So:
- the capability report is a list above the text rather than a gutter beside the line it is about;
- clicking a line of the emitted source cannot take the writer to the document, and the caret in the document cannot scroll the emitted pane;
- a LuaLaTeX error at `./document.tex:53` is reported against the emitted file, not against the writer's text.

**Proposal.** `latex::emit` records, as it writes, the document offset each emitted line starts from (it already walks the typed model, whose nodes carry spans). `/build` with `format: "source"` returns that table beside the files, and:
- the emitted pane links scroll with the source pane through it, and puts the report in a gutter;
- `tex::build` rewrites `document.tex:N` in errors to the document's line.

The same table serves ConTeXt (step 8) and any later writer.


# #280 ConTeXt: command bodies (prelude and a document's own)

The ConTeXt writer (BACKENDS.md §9 step 8) prints every node the model holds, but it has no bodies for commands yet. Prelude commands, and a document's own `#let` commands, are refused under ConTeXt: `\ksavrefused{…}` stops the run, or leaves the call out when the document says `unprintable: omit`.

LaTeX has both (step 5 gives prelude commands LaTeX bodies, and 6d gives a document's own commands escape-block bodies). ConTeXt needs the same:

- a ConTeXt body for each prelude command, beside its LaTeX body, with the capability table reading `Native` for each one that has a body;
- a ConTeXt escape block (` ```context `) for a document's own command, read into `OwnBodies` the way the LaTeX block is;
- `context.rs`'s `Writer::call` writing the body with the arguments, as `latex.rs` does.

Until then, `ksav report --engine context` lists every call as refused, so nothing is printed wrongly.



