# #444 The editing rules — what Enter, Tab, a paste and a promote mean — are pure functions in the view, and a second GUI would have to write them again

What Enter, Tab, Backspace, a paste or a promote *means* is the document model, and today all of it is written in TypeScript in `app/src`:

| what an edit means | where it is decided |
| --- | --- |
| Enter/Tab/Backspace in a list: add, split, indent, outdent, move, set kind, delete | `lists.ts:234 addItem`, `:286 splitItem`, `:163 canSplitItem`, … (7 operations) |
| what a command or a snippet becomes at the caret | `insert.ts:93 plan`, `:226 tieredNoteHere`, `:59 commandOf` |
| which bracket closes which, and when a closer is refused | `brackets.ts:124 enclosingGroups`, `:186 moveOutTarget`, `bracket-lint.ts` |
| what promoting or demoting a heading does to its subtree | `headings.ts:208 promote`, `:213 demote`, `:622 levelUnder` |
| which operation is available at this caret | `structure.ts:1056 structureAt` |

**Why this is the sharpest case of the model living in the view.** Almost every one of these is already a *pure function of the document and a position* — `(text, pos) → Edit` — which is a service signature written in the wrong language. A second GUI does not merely need them: it needs them **first**, before it can be usable at all. And when it writes them, the two front ends will disagree about what Enter does inside a note, and nothing in this repository can say which is right, because both are "the client".

**The shape they should take.** The same signature, in Rust, as a pure function: `edit(text, at, op, arg?) → {text, caret, refused?}`. Whether the client calls that over the wire or links it in-process is an engineering choice (a keystroke cannot wait for a round trip — the wasm build already runs Typst in the tab, so the same build can run this); the *implementation* has exactly one home, and it is the engine's.

**Also, and separately:** the *refusals* are model too. `pagefields`, `settings.ts` and `styles.ts` decide today what a value may be, beside a compile that has its own opinion (#442's "what is valid" row).

**Fenced by** the new `owners` fence (`app/test/rules/owners.mjs`, TEST-STAGES 2 C): five rows, each with the client code that answers it, listed in `app/test/rules/expected.mjs` under this issue. The rows go green when the operation is the engine's and the client's copy is deleted. The fence's burn-down is 18 of 22 decisions outside the core today; this issue is 5 of them.



