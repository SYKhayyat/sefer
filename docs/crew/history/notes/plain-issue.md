**Why.** `TEST-PLAN.md` (L7, step 12). The first piece of the model to go back where it belongs, chosen because it is small, pure, and already has an oracle. `app/src/plaintext.ts` turns a range of the document into words for the demo line, the notes pane's gist, the review excerpt and the note chips — a model question the engine can answer over the wire, answered in the view instead.

It is also the module with the sharpest open bug in the class: `plainText('#סימן("א", [דיני #הדגשה[תפילה] בבוקר])')` is `דיני תפילה` and should end `בבוקר` — the walk masks from the end of one content group to the start of the next and visits nested groups, so ` בבוקר` is eaten. That is `PLAN.md`'s open debt entry, and the fix is one line that was tried and reverted because the plan wanted the module moved rather than patched.

**Programme.**
1. The engine answers *the words of a range*: the service exists in the shape of the others (`markup`/`scan` in `engine/src/services.rs`), and the answer must equal the TS one over the corpus before anything is deleted (`scanners.mjs`, step 3, is the oracle and the fence).
2. `plainText` becomes a call, the four readers change, and `plaintext.ts` is deleted.
3. `plaintextcost.test.mjs`'s long-way definition (`wordsTheLongWay`) moves to the engine side in the same commit — it was written to hold a refactor still, not to bless the broken answer.
4. The DEBT ratchet (step 4) loses a member, which is the only way it is allowed to change shape.

**Resolving test.** The sentence above comes back whole, two levels deep too; the engine's words equal the old TS words on every range of the corpus except the ones the old code got wrong; `plaintext.ts` is gone and the ratchet is one shorter.

Step 12 of `TEST-PLAN.md` §5. Rules: L7; the retirement order is L7's.

