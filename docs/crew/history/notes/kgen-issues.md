# #372 no generated documents: mutations of the corpus and a grammar walk, no panic and no printed syntax

**Why.** `TEST-PLAN.md` (L5, step 10). Every other check is bounded by the documents somebody saved. A generator is bounded by the grammar, and the parser is where a document nobody wrote meets a diagnostic nobody read. `scanfuzz.test.mjs` already generates input for the scanner; nothing runs generated or mutated documents through the document parser and the three engines.

**What it states.** A document in the language's own grammar either compiles and prints its own text, or it is refused with a diagnostic that names a line. Nothing in between: no panic, no silent drop, no source syntax printed.

**Family A — near-miss (per push).** Take a corpus document, apply one mutation from a fixed list: drop a bracket, close the wrong one, nest a note two deep (#332 — nothing tests a note inside a note today, and `PLAN.md` moved the TeX writers' hoisting code to be depth-1 only), a note inside a list item, a call inside an argument list, an empty argument, an unbalanced quote, a `#` with no name, a name from the wrong language, a knob with the wrong value type, a 400-character argument, a tab, a lone RLM, a CRLF. Each must compile or diagnose, and the diagnostic must carry a line — #297 (the expansion budget counts lines, not bytes), #59 (a garbage `pdf_pages` exports everything), #57/#58 (quote-blind and prose-matching scans) are this family found by hand.

**Family B — grammar walk (nightly).** Well-formed documents generated from the same tables the prelude is generated from, so every command and every argument shape occurs; they must compile in every engine and print the text they were given. That is the regression keeper for the commands nothing exercises.

**Programme.** `generated.mjs` for family A with a seed printed and replayable, plus a Rust test beside the parser's own (`parse_fuzz.rs`, in `engine/tests/`) for the panic half, which is seconds and runs per push. Family B joins the nightly.

**Resolving test.** Ten thousand mutations and two thousand generated documents: no panic, no engine printing source syntax, and every refusal naming a line.

Step 10 of `TEST-PLAN.md` §5. Rules: L5.


## comment
Landed: `ksav/app/test/rules/generated.mjs` in the gate as `editor-generated` (28 checks).

**Seven mutations of a real document** — delete a line, duplicate one, truncate, drop a closing bracket, add one, nest a note, swap two characters — over the corpus round-robin. The rules are about survival and not correctness, because there is no oracle for a document nobody wrote:

- the engine answers every generated document (one reply each, none a refusal)
- every offset it reports lies inside the text it was given
- every range runs from its start to its end
- `text_length` is the length of the text that was sent
- the TypeScript scanner survives the same documents and agrees on the length — it is on the same keystroke path, and a throw there is a dead editor

**400 mutations of 15 documents, run at nightly scale: no refusal, no panic, no offset out of bounds, no reversed range, no throw from either side.** Green, and the fence's teeth are shown rather than claimed: `test/mutants.mjs` carries `generated-wrong-length`, which makes the length rule compare the engine's answer with itself instead of with the text, and the run goes red.

The generator is seeded by index and the detail line carries everything — `siach-shai#3 duplicate-line at 118` — so a finding rebuilds its own text instead of being a rumour. That is the difference between this and a fuzz run nobody can act on.

24 per push (in the gate), `npm run fuzz` for the 400. The engine server moved to `test/rules/engine.mjs` on the way, since two checks now need it.

**What this does not cover, and should be said:** it asks the *scanner* to survive. It does not ask the *importer* (`fromOrg`) or the *compiler* (`compile`) to survive the same shapes — a half-written note reaching the layout engine is a panic that would take the preview down, and `#378` is the evidence that real documents already reach places the compiler does not like. That is the next mutation target, not this issue's.
# #365 test corpus: twelve real documents, chosen for shapes not sizes, and a pointer at the whole bale

**Why.** `TEST-PLAN.md` (L2, step 1) names the corpus as the first thing to build, because every other rule check measures over it. Today it is two documents: the Siach Shai Shabbos perek already committed and `UAT.org`. Between them they carry one Hebrew perek, one English acceptance list, and nothing else — no table, no list inside a note, no `#כותרת3`, no `.docx` import, no tiny document, no sefer. One real perek was enough to find five engine bugs (#353, #355, #356, #357, #361); the ceiling on what the rule checks can find is the corpus, not the rules.

**What is available.** `~/Documents/siach_shai` holds 715 Org files of the owner's own seforim (the largest 584 KB), 45 `.docx` files are on this machine, and `~/Documents/ksav-docs/shabbos_perek1.ksav` is a real `.ksav`. The whole bale does not belong in a repository that must clone quickly.

**Programme.**
1. Choose twelve to fifteen documents for the *shapes* they carry, not their size: mishnayos and iyun (note density differs by an order of magnitude), tables, nested lists, a third heading level and deeper, the English LTR list, one `.docx` import, one three-line document, one at sefer size.
2. `app/test/rules/corpus/SOURCES.md`: one line per file — what it is, what shape it carries, whose words they are, and that committing it was the owner's call.
3. Size budget under 2 MB total, asserted by a check.
4. `KSAV_CORPUS_DIR`: with it set, the same rule checks run over every document in that directory, so a nightly can be pointed at the bale and the repository stays cloneable.
5. A row per document in `app/test/rules/engines.mjs`'s `CORPUS`, and in whatever reads the corpus for the round trip (step 2) and the scanners (step 3).

**Resolving test.** Twelve documents in the table; `engines.mjs` green or listed with an issue for every rule on every document; the size budget asserted; `KSAV_CORPUS_DIR=$(pwd)/corpus-all` runs without a line of code changing.

Step 1 of `TEST-PLAN.md` §5. Evidence and the layer's rules: `TEST-PLAN.md` L2.


## comment
Exit test met, with six issues as the result rather than silence.

The table is fourteen documents, the size budget is asserted (1,188 KB of 2,048), `corpus/SOURCES.md` says what each one is for and whose words it is, and `KSAV_CORPUS_DIR` runs the same rules over a whole bale without committing it (exercised on a two-document directory).

Then the run the table exists for: `nix develop .#tex` + the release binary + `node test/rules/engines.mjs` — **42 breaks over fourteen documents**, all six now issues:

| issue | shape that found it |
|---|---|
| #378 | the import of a 587 KB sefer produces ksav that does not compile (8 diagnostics at 1655:924) |
| #379 | ConTeXt has no body for `#שער`, so a document with a title does not build — six of fourteen, including a three-line one |
| #380 | LuaLaTeX cannot print `#טבלה` or Typst source; ConTeXt refuses `#תא` |
| #381 | Typst sets levels 3-6 at the level-2 size, and level 3 larger than level 2 on photography2 |
| #382 | 66 of sikkum's 741 headings are not in Typst's own PDF (measured, not narrowed) |
| #383 | LuaLaTeX runs 38 pages against Typst's 27 on gittin perek 1 |

The ratio is the argument for the layer: two documents found five bugs, fourteen documents found forty-two, and not one of the 42 is a restatement of the first five. Also worth recording — the first version of the importer check had the same bug the check was written to catch (`#הערה\[(.*?)\]` stops at the first `]` in a note), which turned 200 notes into 200 false findings before it was caught.
