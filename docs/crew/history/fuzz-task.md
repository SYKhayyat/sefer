# Task fuzz: mutations of the corpus and a grammar walk, and English container names

## #372 no generated documents: mutations of the corpus and a grammar walk, no panic and no printed syntax
**Why.** `TEST-PLAN.md` (L5, step 10). Every other check is bounded by the documents somebody saved. A generator is bounded by the grammar, and the parser is where a document nobody wrote meets a diagnostic nobody read. `scanfuzz.test.mjs` already generates input for the scanner; nothing runs generated or mutated documents through the document parser and the three engines.

**What it states.** A document in the language's own grammar either compiles and prints its own text, or it is refused with a diagnostic that names a line. Nothing in between: no panic, no silent drop, no source syntax printed.

**Family A — near-miss (per push).** Take a corpus document, apply one mutation from a fixed list: drop a bracket, close the wrong one, nest a note two deep (#332 — nothing tests a note inside a note today, and `PLAN.md` moved the TeX writers' hoisting code to be depth-1 only), a note inside a list item, a call inside an argument list, an empty argument, an unbalanced quote, a `#` with no name, a name from the wrong language, a knob with the wrong value type, a 400-character argument, a tab, a lone RLM, a CRLF. Each must compile or diagnose, and the diagnostic must carry a line — #297 (the expansion budget counts lines, not bytes), #59 (a garbage `pdf_pages` exports everything), #57/#58 (quote-blind and prose-matching scans) are this family found by hand.

**Family B — grammar walk (nightly).** Well-formed documents generated from the same tables the prelude is generated from, so every command and every argument shape occurs; they must compile in every engine and print the text they were given. That is the regression keeper for the commands nothing exercises.

**Programme.** `generated.mjs` for family A with a seed printed and replayable, plus a Rust test beside the parser's own (`parse_fuzz.rs`, in `engine/tests/`) for the panic half, which is seconds and runs per push. Family B joins the nightly.

**Resolving test.** Ten thousand mutations and two thousand generated documents: no panic, no engine printing source syntax, and every refusal naming a line.

Step 10 of `TEST-PLAN.md` §5. Rules: L5.


## #486 Page-break legality ignores English container names
`legal_at` (ksav/engine/src/edits.rs) compares the raw node name with `facts.containers`, whose 66 names are all Hebrew. In an English document a page break inside an English-named container is offered instead of greyed. Found by reading the code; not yet reproduced in the app.

Work only in ~/.cache/ksav-crew/w-fuzz (branch work/fuzz). Do NOT run cargo and do not build (write Rust carefully; report what needs compiling). You may
run single node tests in ksav/app. Fix the whole family, not one example, one commit each, each with a small test.
No new controls or redesign: list UI questions. No screenshots. Never push, gh, web, subagents, bare git stash or pkill; stop only your
own processes by pid. Write the report as you go to ~/.cache/ksav-crew/pi/fuzz-report.md and create ~/.cache/ksav-crew/pi/fuzz-done when finished.
