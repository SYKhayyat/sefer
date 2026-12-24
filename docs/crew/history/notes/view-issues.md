## #442 The core answers 3 of 14 document questions: 7 have no service, 2 are decided by compile and thrown away, and the view answers them itself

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




## #444 The editing rules — what Enter, Tab, a paste and a promote mean — are pure functions in the view, and a second GUI would have to write them again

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




