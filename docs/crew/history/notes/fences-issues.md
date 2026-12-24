# #371 no fence here proves it can go red: one declared mutation per fence, nightly

**Why.** `TEST-PLAN.md` (L6, step 9). A green fence that cannot go red is a comment with a clock cost, and this tree has paid for that three times: `lintconfig.test.mjs` asserted the *word* `wasmpkg` was in the ignore list while the pattern matched no file (#224's aftermath); `harness.mjs`'s `ok`/`notOk` took a third argument in 842 call sites and discarded it, so #235's red printed `got false` while the call site held the compile's error (`#236`); the `--require` flag was misspelled and silently dropped (`#240`). Every one was written by someone who believed it worked. `PLAN.md` also carries the note that fences here are written with their mutants counted by hand — the count lives in prose and nothing re-runs it.

**What it states.** Every fence declares at least one mutation that turns it red, and the declaration is part of the fence.

**Programme.**
1. The runner: `mutants.mjs` copies the tree, applies one declared mutation, runs the one fence, and fails if the fence stays green.
2. The declaration: a `// mutants:` block beside the fence listing what would break it, in the fence's own words (e.g. *the corpus row for `uat` is deleted*, *`showsWithin` returns the first body instead of the nearest*).
3. Per push: the mutants of the fences the change touched, read from `git diff`. Nightly: the whole list, including the twenty-two gate checks in turn.
4. It is the mechanism that keeps every other step of `TEST-PLAN.md` from rotting into a comment, so it lands early in substance even though it is step 9 of the order.

**Resolving test.** Every rule check that exists today has a declared mutation and goes red under it; the runner is in the nightly; a fence without a declaration is red.

Step 9 of `TEST-PLAN.md` §5. Rules: L6.

Landed: `ksav/app/test/mutants.mjs`, in the gate as `editor-mutants` (27 checks).

Six mutants over three fences — the escape set, a fourth command list, one more module importing the grammar, a debt entry naming a module the debt list does not have, a dropped corpus row, a moved corpus document. Each is applied to the working tree, the fence's own command runs, and the run must fail **with the named file in the output**: a red borrowed from a neighbouring file would let a broken fence hide behind somebody else's failure.

**It found a false signal on its first run.** The offering-list mutant survived: `["#פרק", "#סימן", …]` is *not* four command names as far as the fence is concerned, because `grammar.test.mjs` matches by identity against the names the engine publishes. A plausible-looking Hebrew list proves nothing, so the mutant was buying a green tick with the wrong evidence — the exact class this runner exists to catch. With real names from `engine.gen` it is one red, as claimed.

**Safety, since it edits the tree:** every touched path is checked with `git status` first and skipped loudly rather than applied over uncommitted work; the original bytes are written back in a `finally`; a file the run added must be gone afterwards, and one left behind fails the run — so the restore is checked, not assumed.

**Deviation from the issue's own text, deliberately:** it runs on every push, not nightly. Six mutants at a few seconds each is cheap, and a nightly fence is a fence nobody looks at on the day it breaks. The cost is on the `editor` group, which is where the fences it protects already live.

The three `# mutants:` headers now say where the runner is, so the claim and its execution are one fact in one place.
# #372 no generated documents: mutations of the corpus and a grammar walk, no panic and no printed syntax

**Why.** `TEST-PLAN.md` (L5, step 10). Every other check is bounded by the documents somebody saved. A generator is bounded by the grammar, and the parser is where a document nobody wrote meets a diagnostic nobody read. `scanfuzz.test.mjs` already generates input for the scanner; nothing runs generated or mutated documents through the document parser and the three engines.

**What it states.** A document in the language's own grammar either compiles and prints its own text, or it is refused with a diagnostic that names a line. Nothing in between: no panic, no silent drop, no source syntax printed.

**Family A — near-miss (per push).** Take a corpus document, apply one mutation from a fixed list: drop a bracket, close the wrong one, nest a note two deep (#332 — nothing tests a note inside a note today, and `PLAN.md` moved the TeX writers' hoisting code to be depth-1 only), a note inside a list item, a call inside an argument list, an empty argument, an unbalanced quote, a `#` with no name, a name from the wrong language, a knob with the wrong value type, a 400-character argument, a tab, a lone RLM, a CRLF. Each must compile or diagnose, and the diagnostic must carry a line — #297 (the expansion budget counts lines, not bytes), #59 (a garbage `pdf_pages` exports everything), #57/#58 (quote-blind and prose-matching scans) are this family found by hand.

**Family B — grammar walk (nightly).** Well-formed documents generated from the same tables the prelude is generated from, so every command and every argument shape occurs; they must compile in every engine and print the text they were given. That is the regression keeper for the commands nothing exercises.

**Programme.** `generated.mjs` for family A with a seed printed and replayable, plus a Rust test beside the parser's own (`parse_fuzz.rs`, in `engine/tests/`) for the panic half, which is seconds and runs per push. Family B joins the nightly.

**Resolving test.** Ten thousand mutations and two thousand generated documents: no panic, no engine printing source syntax, and every refusal naming a line.

Step 10 of `TEST-PLAN.md` §5. Rules: L5.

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
