# #445 A keystroke re-scans the whole document: six characters cost six whole-document scans, and opening a preview costs 212 for 27 pages

Measured by the new `incremental` fence (`app/test/rules/incremental.mjs`, TEST-STAGES 2 C), which asserts *work* rather than milliseconds — the counts are the same on an idle machine and a loaded one, and they are what a writer feels.

**A keystroke costs the whole document.** `gittin-perek-1`, 120 KB, six characters typed at the end of the source box:

```
compiles 1   lexer passes 6   whole-document scans 6   markup walks 1
```

One whole-document scan **per character**. The debounce is doing its job (one layout per burst); the model is not. On `biurim-tos` (576 KB, 44% of the corpus) the same path walks five times as much text per keystroke.

**And opening a preview costs ~8 walks per page.** Opening a preview pane on the same sefer (27 pages):

```
whole-document scans 212   lexer passes 224
```

So the client re-derives the document rather than being told what changed, and the engine's own incremental note index (`engine/src/noteindex.rs`, #238) is not what the typing path uses — the client's `spans.ts` re-scans instead. That is the shape #443 describes from the other end: two owners of one question, and the view's copy is the one on the keystroke path.

**Where.** The counter is `scanMissCount()` (`app/src/spans.ts:1495`), which counts scans taken from scratch rather than incrementally; the fence reads it before and after a burst. The path is `editorstate.ts`'s update listener → `scanmemo` → `spans`, and the preview's own walk is in `paneview`/`compile`.

**Why this is filed rather than fixed here.** Making it incremental is a decision about how the view asks (`spans.ts` keeps state the engine would have to own, or the wire grows a stateful scan — `/notes` is already stateful and takes `{edit}`, so the shape exists). It is the same decision #443's fix has to make, so the two issues should be read together: **the fix for one is the fix for both.**

**Fenced by** `incremental` (gate `browser-incremental`): five ratchet rows that are green today (one layout per burst, ≤10 lexer passes, ≤2 markup walks, ≤12 scans per page) and one target row that is red and listed under this issue — `typing takes no whole-document scan`, which goes green when the typing path stops re-deriving the document.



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

# #320 noteindex: the engine's answer rebuilds every note per keystroke (80 ms at 634 KB, 5x the TS walk it replaces)

`NoteIndex::answer` (ksav/engine/src/noteindex.rs:132) is what the `notes` service returns, and it calls `notes()`, which walks the whole document and builds a JSON row for every note. It takes the `reparsed` range that `edit` returns and puts it in the answer — but does not use it to skip any work.

Measured on an idle machine, 1 December, with the test that exists for exactly this (`cargo test --release --test note_oracle -- --ignored --nocapture`, 634 KB joined from the corpus, 6,480 notes):

```
634 KB, 6480 notes: open 75.58ms, one keystroke with its answer 79.63ms
```

For comparison, the TypeScript walk it would replace (`notesIn` in `ksav/app/src/notes.ts`, 4,860 notes at the same size, from `npm run bench`) is **16.5 ms** for a full build with the memo defeated, and ~0 for the 58% of keystrokes `shiftIndex` carries.

So the engine's answer today is about five times more expensive than the code #238 part 3 wants to delete, and never less than a full rebuild.

This is the gate on part 3. Before `spans.ts`'s `scan()` and `notesIn` can go, `answer` has to do what `edit` already knows how to do: re-walk only from the top-level block that holds the edit to the first later block boundary, shift every later note's offsets by the delta, and keep the rows that did not change. The parity oracle (`engine/tests/note_oracle.rs`) already compares from scratch and after an edit, so an incremental answer can be held to it directly.

Until then the miss path stays as it is in #291: the TypeScript walk, at ~16.6 ms on the 42% of edits that cannot be carried.

🤖 Generated with [Claude Code](https://claude.com/claude-code)


## comment
One more consequence, measured from the same code: the answer is computed **under the service's global lock**.

`ksav/engine/src/noteindex.rs:583-590` (`notes_request`) takes `DOCS.lock()` first and builds the whole answer while still holding it — both the open (`Doc::new` + `answer`) and the edit path (`doc.edit` + `answer`). So at 634 KB one client's keystroke blocks every other client of the `notes` service for ~80 ms (16.5 ms at 235 pages), and in `serve` mode that is every window and every tab sharing one engine process.

That is separate from the per-answer cost this issue is about, and it is not what an incremental `answer` would fix on its own: an incremental answer (a few hundred microseconds) inside the same lock is fine, a full rebuild inside it is a queue. Worth noting in the fix: the walk should happen outside the lock — take the document's text and rules out, compute, then take the lock again to store the new state and compare the generation, so a slower client cannot hold up a faster one.
## comment
Split measured 2026-12-22 on a faster machine (release, 634 KB, 6,480 notes): a keystroke and its answer 27-29 ms, of which the note walk is ~11 ms, building the JSON rows ~5.5 ms, and the rest is the reparse plus dropping the answer. So an incremental walk alone would save about 8 ms; getting under the TS walk (16.5 ms in the issue) also needs the answer to carry only the changed rows, which is a protocol change on both sides. Not done yet.
# #373 retire plaintext.ts to the engine, and the nested-argument answer it gets wrong with it

**Why.** `TEST-PLAN.md` (L7, step 12). The first piece of the model to go back where it belongs, chosen because it is small, pure, and already has an oracle. `app/src/plaintext.ts` turns a range of the document into words for the demo line, the notes pane's gist, the review excerpt and the note chips — a model question the engine can answer over the wire, answered in the view instead.

It is also the module with the sharpest open bug in the class: `plainText('#סימן("א", [דיני #הדגשה[תפילה] בבוקר])')` is `דיני תפילה` and should end `בבוקר` — the walk masks from the end of one content group to the start of the next and visits nested groups, so ` בבוקר` is eaten. That is `PLAN.md`'s open debt entry, and the fix is one line that was tried and reverted because the plan wanted the module moved rather than patched.

**Programme.**
1. The engine answers *the words of a range*: the service exists in the shape of the others (`markup`/`scan` in `engine/src/services.rs`), and the answer must equal the TS one over the corpus before anything is deleted (`scanners.mjs`, step 3, is the oracle and the fence).
2. `plainText` becomes a call, the four readers change, and `plaintext.ts` is deleted.
3. `plaintextcost.test.mjs`'s long-way definition (`wordsTheLongWay`) moves to the engine side in the same commit — it was written to hold a refactor still, not to bless the broken answer.
4. The DEBT ratchet (step 4) loses a member, which is the only way it is allowed to change shape.

**Resolving test.** The sentence above comes back whole, two levels deep too; the engine's words equal the old TS words on every range of the corpus except the ones the old code got wrong; `plaintext.ts` is gone and the ratchet is one shorter.

Step 12 of `TEST-PLAN.md` §5. Rules: L7; the retirement order is L7's.


## comment
Partly done on main (1ab850ef): a call inside an argument's content no longer eats the words after it. plaintext.ts itself is not retired.
