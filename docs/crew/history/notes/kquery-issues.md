# #442 The core answers 3 of 14 document questions: 7 have no service, 2 are decided by compile and thrown away, and the view answers them itself

The target is a client that is a *rendering of answers*: every question about a document is answered once, in the engine, so a second GUI needs the wire and nothing else. Measured by the new `owners` fence (`app/test/rules/owners.mjs`, TEST-STAGES 2 C), **11 of the 14 questions the app asks are answered outside the core** — and for seven of them the core has no answer at all.

**No service exists.** The view answers each of these itself:

| question | answered today by | size |
| --- | --- | --- |
| the words a range holds | `app/src/plaintext.ts:170` `countsOf` (also #373) | 189 lines |
| what can be done at the caret | `app/src/structure.ts:1056` `structureAt` | — |
| which note the caret is inside | `app/src/narrowing.ts:146` `notesSpan` | — |
| which ranges are styled, as what | `app/src/marks.ts:266` `marksIn` | — |
| where the headings are, in order | `app/src/ksav-lang.ts:1267` `outline` | — |
| which way the prose runs | `app/src/interchange.ts:227` `mostlyHebrew` (also #404) | — |
| what the document is in another format, in and out | `interchange.ts`, `org.ts`, `docx.ts`, `markdown.ts` | 882 code lines |

**The core decides it and does not hand it over.** Two more questions are answered inside `compile` and thrown away with the render:

| question | where the answer exists | why it does not reach the client |
| --- | --- | --- |
| how a numbered list counts | `engine/src/lang` builds the list numbers while typesetting | `compile` returns pages, not data; so `app/src/numbering.ts` recomputes `sequence`/`restarts` in TypeScript |
| which page a deferred note prints on | the layout decides it (`deferred.rs`, `notepages`) | same: `app/src/deferred.ts` answers `jump`/`printingAnchor` from a second parse |

**Why it matters beyond tidiness.** Each of these is a second answer to a question that already has one, which is the shape #238, #304, #308 and #320 are downstream of: a rule holds in the engine's tests and breaks in the writer's hands, because the writer's hands are using the other implementation. The word count a writer sees (`countsOf`) and the words the engine typesets are computed by two different functions today.

**What would close it.** A service per row, and the client module deleted in the same commit — the way `scanners.mjs` retired the delimiter disagreement in #384. The two `compile` rows are one family: a compile that can also *report* what it decided (list numbers, deferred placement) instead of only the pages it drew.

**Fenced by** `owners` (`node test/rules/owners.mjs`, gate check `editor-owners`): 58 checks over 14 questions — the core answers it, the view does not answer it too, someone owns it, and the client's implementation names the issue that retires it. 20 are listed in `app/test/rules/expected.mjs` under this issue; the number of unowned questions is the burn-down, 11 today, target 0.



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



# #238 the whole-document scan and note index run in TypeScript on the typing path: ~55-540 ms per keystroke at sefer size; move to the engine

Asked of the agent that wrote the TypeScript UI: is there work on the typing path that should be Rust-side? Yes — one thing, and it is already half-known (#219, closed with the debounce/worker routing, not with the scan moved).

## What is slow

`npm run bench` (2026-11-23, node, `ksav/app`; **taken while a `cargo build --release` and the desktop gate ran on the same machine, so absolute numbers are inflated** — compare the shape, and re-measure on a quiet box before fencing):

```
document            size   nodes     scan    +asks   memo hit   caret
sefer (~235pp)     148 KB   3610    98.6ms   68.6ms   0.25ms    1.6ms
sefer (~993pp)     634 KB  15390   543.7ms  623.7ms   1.5ms    12.8ms

notes index at 634 KB (4860 notes): one notesIn build 244 ms; per keystroke, three users 251 ms
```
On a quiet machine #219 measured 55 ms scan / 31 ms notesIn at 634 KB. Either way it is whole-document work on the main thread per changed text.

## Why it belongs in Rust

- `spans.ts` `scan()` is a second lexer for the markup the engine already parses (`engine/tests/scan_oracle.rs` exists to keep the two agreeing). It is the single largest cost in the editor and scales with document size.
- `notesIn` (notes.ts) rebuilds the whole note index per new text; the memo cannot help while typing.
- The panes call `spans.scan` synchronously (`renderNotesPane`/`renderOutline`), bypassing the wasm worker `scanmemo.ts` already routes to.

## What a fix looks like

1. A fence first: a ceiling on the 634 KB row in the gate.
2. Move `scan` + note index into the engine as one incremental service (edit range in, changed nodes out), called through the existing wasm Backend/worker, so the main thread only applies the result.
3. Retire the TS scanner once the oracle test shows parity.

Not slow, so not worth moving: caret move at <=13 ms, fold, the DOM refresh (`drawList` reconciles by identity), the ribbon/customize code from #233 (pure, per-click).

Relates to #219, #19, #42.


## comment
**Claimed (Claude, branch `frontends`).** I'll take this after FRONTENDS.md steps 1–3, because step 4 (writer mode) depends on it.

## comment
Audit note on part 3's testing, from reading `noteindex.rs` and `tests/note_oracle.rs`.

**The parity oracle dies with the thing it holds.** `note_oracle.rs` has two tests: `the_engine_finds_the_notes_the_editor_finds` (every document in the corpus, engine vs `notes.ts`) and `an_edited_document_is_indexed_as_if_it_were_new` (the middle third cut out and typed back, engine-after-edit vs `notes.ts`-from-scratch). When `spans.ts`'s `scan`/`notesIn` are deleted, both lose their oracle — and with them goes the only *independent* statement of what a note is. What is left is `noteindex.rs`'s own unit tests (nested notes, a deferred body under its marker, a half-typed note, a body naming itself), which agree with the code by construction, because whoever wrote the rule wrote the test.

Worth keeping, in part 3:

1. **The edit-independence property, as a property.** `Doc::new(text)` and `Doc` after a thousand random edits applied from an older version must give the same rows — engine against engine, no second implementation needed. That is the strongest half of the second test and it survives the deletion unchanged.
2. **The corpus as a fixture, not as a comparison.** The 4,451 documents are still worth walking after `notes.ts` is gone: assert that every document indexes without panicking, that every row's offsets slice its own text back out, that `from <= body_from <= body_to <= to`, and that a row's `depth` is one more than its parent's. Those are invariants a wrong rule breaks and a green unit test does not catch.
3. **A named gap, while the oracle still exists**: the corpus is the repository's own documents — ordinary writing. It has no document built to stress escape blocks, code-mode calls, or a note inside a deferred body inside a note. If the two implementations agree there, that is because they agree on the ordinary, not because the shapes were tried. Cheapest version: a small set of hand-written hostile documents in `note-oracle.json` *before* the deletion, so the agreement is proved where the rules are hard.

## comment
Measured the corpus rather than describing it, since "every document in the repository" is doing a lot of work in that sentence. `ksav/engine/tests/fixtures/note-oracle.json`:

| | |
|---|---|
| documents | 1,453 |
| text | 116 KB in total; median **55 bytes**, largest 3,044 |
| notes | 1,621 in total; one per document on average, at most 8 in one |
| documents with a note inside a note | 139 |
| **deepest nesting anywhere** | **1** |
| rows with a deferred body | 28 |
| distinct series | 10 |

So the oracle's strength is **breadth**: nearly every note command in the model, in a document small enough to read. Its blind spot is **depth**: the deepest note in the corpus is one level in, and the largest document is three kilobytes. Nothing exercises a note three deep, a deferred body inside a nested note, or a note that spans a block boundary in a long document — which is exactly where the hoisting slot bookkeeping in both writers (`latex.rs:585-620`, `context.rs:466-479`) and the parent/child pass in `noteindex.rs:214-260` would go wrong.

That is worth a fixture or two before part 3 deletes the implementation this is compared against: three notes nested at depth 2, one of them a deferred body, in a document long enough to cross a block.

