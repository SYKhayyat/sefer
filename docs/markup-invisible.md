# Markup stays invisible

**Rule.** That Ksav documents are markup underneath is invisible unless the
writer asks to see it. Asking means the code view, or a command or export that
names a source format (Copy as Org, Copy as Markdown, the Org, Markdown, LaTeX
and ConTeXt exports). Everywhere else (the writing view, its panes and panels,
titles, messages, and anything handed to another application) shows words and
formatting.

Surveyed on 2026-12-29 at commit 1a4d3911, which includes the new copy commands
(8bc76954 and c0798359, not yet on `main` at the time). "Seen" means reproduced
in the built app or by calling the function; "code" means found by reading.
This covers Ksav. Girsa was not surveyed beyond its existing issue.

**Status.** The tables below are the survey as first taken, not a list of what
is still broken. The check described under *Keeping it fixed* is now
`ksav/app/test/rules/invisible.mjs`, run by CI. Still open: the clipboard holds
source until the engine answers (#236), composition with a real input method is
untried (#217), and the outline does not list shorthand headings (#240).
Mathematics beyond plain powers and indices is copied as typed.

## Leaving the application

| Fix | Issue | Basis |
|---|---|---|
| Dragging text out hands over raw source. | #228 | seen |
| The Cut and Copy buttons put source on the clipboard when the browser refuses `execCommand`; Cut can also unbalance the document. | #227 | seen |
| Ordinary copy (`cliptext.ts`) still leaks source or drops text: multi-line `#set`/`#show`/`#{}`, `@ref`, `$math$`, term lists, formulas, `--`, line breaks, images, bare links, nested lists. | #232 | seen |
| Linkify and ask-for-source send the selection to Girsa with its markup. | #235 | code |

## The writing view

| Fix | Issue | Basis |
|---|---|---|
| Shorthand is drawn as punctuation: `==`, `*bold*`, `_italic_`, `-` and `+` lists, `$…$`, `@ref`, `<label>`, `~`, code fences, `#link`. | #230 | seen |
| Multi-line set/show/code blocks and unrecognised commands are drawn as source. | #231 | seen |
| Setup calls and one-line `#let`/`#set` statements are visible. A fix was written, not tested. | #173 | issue |
| Selecting across table cells shows the source. | #212 | issue |
| Clicking into a table replaces it with its source. | #209 | issue |
| Composing (IME, mobile) over a selection that crosses formatting corrupts the markup, which then shows. | #217 | issue |
| Find and replace work on the hidden source. | #233 | code |

## Around the text

| Fix | Issue | Basis |
|---|---|---|
| Title bar, version history and outline show a heading's markup. | #229 | seen |
| Compatibility messages, settings hints and style notes speak in commands and line numbers. | #234 | seen |
| Girsa's compare desk shows stored markup. A fix was written, not tested. | #174 | issue |

## Suggested order

1. #228, #227, #229: small, and a writer meets them in ordinary use.
2. #232: decide whether `rendered()` should stay a second reading of the source.
   Its leaks come from re-implementing the engine in TypeScript, so each new
   construct is another chance to leak. Keeping the engine's plain text and HTML
   ready for the selection would remove the class.
3. #230 and #231: one rule for the writing view. Draw what it understands, and
   show a neutral block, never the source, for what it does not.
4. #233, #234, then the rest.

## Keeping it fixed

Add one check with a document holding every construct, run it through the
writing view, drag, copy, title and outline, and fail on any source punctuation
the writer did not type.
