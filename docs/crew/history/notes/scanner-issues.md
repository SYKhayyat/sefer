
# #443 Two questions have two owners: spans.ts re-lexes what /scan answers and notes.ts rebuilds the note index the engine already sends
Two questions about a document have **two owners at once**:

| question | the core | the view |
| --- | --- | --- |
| what the document's markup is | `POST /scan` → `scan.rs` (frames, delimiters, heads, strings, comments) | `app/src/spans.ts`, 2,533 lines, a lexer and a whole-document scan |
| which notes it has, and where | `POST /notes` → the engine's note index | `app/src/notes.ts`, 24 exported functions, rebuilt on every keystroke |

Measured by the new `owners` fence (`app/test/rules/owners.mjs`, TEST-STAGES 2 C), which asks of 14 document questions whether the core answers it *and* whether the view answers it too. These two are the cases where the view's row is red while the core's row is green.

**Why this is the worst shape of the debt.** A duplicate is not slower or uglier — it is *disagreement in waiting*. #384 is the proof: the engine's delimiter list and the TypeScript scanner's disagreed on `#((])"(` (`scan.rs` took openers and closers from different passes), and the product printed 49 brackets' worth of nothing on `biurim-tos.org` while every engine test was green. `scanners.mjs` now compares the two over the corpus, which catches the disagreement *after* it happens — it does not stop a third answer being written tomorrow.

**Why the view's halves exist** — the honest reason, so the fix respects it: both are asked **synchronously on the typing path**. `countableText`, the notes pane's gist, the chooser preview, `review.ts` and the footnote widgets all need an answer in the same frame the keystroke is handled, and the wire is asynchronous. That is #238 (the lexer and the scan), and it is a real constraint, not an oversight.

**So this issue is not "delete `spans.ts`"**. It is "one of the two has to go, and the survivor has to be the engine's". Two shapes are possible and only one of them is honest:
1. an in-process engine that answers synchronously (the wasm build already runs Typst in the tab; the same build could run `scan`), so the client calls the core the way it calls a parser today;
2. or a client that keeps a *cache* of the core's answer and never computes one — the scan is already incremental in `spans.ts`, which means it owns state the core would have to own.

Whichever is chosen, the target is one implementation per question, and `owners` goes red until the view's row is deleted.

**Also on the road, and related:** #442 is the same distance on the questions that have no service at all. Together the two numbers are the burn-down: 11 questions outside the core today, target 0.



# #304 lamdan: Lexing: two live lexers plus ~6 regex walkers re-decide what .ksav text is; #19 was closed unfinished
From the lamdan design audit of 2026-12-01 (read-only; snapshot origin/main 7c0318c). **Lens 2 (architecture) · Verdict: rewrite.**

## Claim
"One scanner" isn't true. The two lexers run on the same text in production, and about six more hand-rolled readers sit beside them. This is a repeat of #19, which was closed as COMPLETED even though its own last comment said "no Rust/WASM scan service was registered or consumed."

Readers of .ksav text that are live on main:
- `app/src/spans.ts` lexCore (TS). The CodeMirror state reads it synchronously.
- `engine/src/scan.rs` (736 lines). Its header says "deliberately mirror[s]" spans.ts. It is used in production through `scanForBackend` (scanmemo.ts) at `compile.ts:371`, `exports.ts:80`, `main.ts:1110` and in lintkit.ts.
- `parse.rs` and `model/lower.rs` (typst-syntax).
- Regex walkers in `notes.ts`, `headings.ts`, `lists.ts` (TYPED_NUMBER…), the `mode.ts` walker with its own NAME_CH, and the `deferred.ts` scan.
- `editors/emacs/ksav.el:107-118` font-lock. It is a separate lexical rule that no test compares with spans.ts. See the Emacs issue.
- On the #238 stack (`noteindex.rs` + TS `notesOf` fallback), one more note index is added on top.

Two fuzzers (`scanfuzz.test.mjs`, `engine/tests/fuzz.rs`) generate random documents for the same rule. The only thing tying them together is `scan-oracle.json`, which is emitted *from the TS side*. So TS is the real authority, and Rust is the copy.

## Steelman
CodeMirror needs a synchronous answer, and a worker round trip can't give one. That holds for the decoration path, and I couldn't beat it (see below). Also, the oracle (`scan_oracle.rs`, about 4,400 cases) does keep the two lexers equal today.

## Why it still loses
The sync requirement explains *one* TS lexer. It doesn't explain the regex walkers in headings, lists, notes and mode, which each re-decide what a command or a comment is. A comment rule changed in spans.ts won't reach `lists.ts`'s regex, and no oracle covers those walkers.

## Change
1. Declare spans.ts lexCore the single lexical authority on the TS side. The first commit makes `headings.ts`, `lists.ts`, `notes.ts`, `mode.ts` and `deferred.ts` read spans (tokens and ranges) instead of their own regex. Delete each regex once its tests pass on spans.
2. Rust `scan.rs` stays as the oracle-checked mirror for engine-side and batch consumers. Write the rule down: no third lexer, and a new consumer reads one of the two.
3. Give #238's note index a defined authority. The engine index answers, and `notesOf` is only a pre-answer fallback that reads spans, not its own scan.

## Cost
About five TS modules, each separable with its own tests. No wire change.


