# kedit — #444, the editing rules in Rust

Worktree `work/kedit`, branch `work/kedit`. Five commits, all on the engine side
plus the client contract (`api.ts` / `transports.ts`). Nothing was built, and no
gate was run (see **Checks** at the end).

## What the tree already had, and was not redone

The engine half of #444 had landed before this session:

- `abe9353a` — `brackets` (`enclosing`, `move-out`, `analyze`) and `headingedit`
  (`promote`, `demote`, `level-under`) in `engine/src/docmodel.rs`.
- `61ef02a3` — `listedit`, `tableedit`, `structure`, `commandedit`, `noteflow`,
  `insertedit` in `engine/src/edits.rs`, with the call tree they share in
  `docnodes.rs`.

All eight services are registered in `services.rs`, in `app/src/services.gen.ts`
/ `public/sw-services.gen.js` / `engine/facts.gen.json`, and typed on the client
contract in `app/src/api.ts` + `app/src/transports.ts`.

So #444's fence row *"the core answers it"* is already green for all eight of its
questions. What is red is the second row of each: *"the view does not answer it
too"*.

## What this session did

Only what was missing for the engine to be a **complete** answer, so that the
client's copy can be deleted later without losing behaviour. Each commit is one
service; each carries unit tests that are written but **unrun**.

1. **`56d955f6` — `headingedit` answers every heading rule.** It answered three
   of `headings.ts`'s seventeen; now it also answers `set-level`, `move` (the
   whole section with its subsections, the whitespace between the two exchanged
   blocks staying put), `delete`, `unwrap`, `make` (the line in hand, or the
   heading on it re-levelled), `in-contents`, `toggle-in-contents`,
   `contents-depth`, `set-contents-depth`, and `can` (whether the caret could run
   the named operation).
   Two behaviours settled while there: `promote`/`demote`/`move`/`delete` resolve
   the **section** the caret is in (as the ribbon does through `ctx.section()`),
   not only a caret inside the heading's own call; and the caret in an `edit`
   answer is UTF-16 like every other offset on the wire (it was a byte offset
   into the new text — wrong for any document with Hebrew before the heading).
   Client contract updated: `headingEdit(text, pos|null, op, args?)`,
   `HeadingEditAnswer` carries `inContents`, `depth`, `enabled`, and
   `HeadingEditOp` names the operations.

2. **`fd8a3d51` — `tableedit` takes `can`.** `table.ts`'s fifteen enablement
   predicates (move a row, merge right, split, toggle a header row, the three
   width questions, cell stepping) answered from the geometry alone. Without it
   a client had to run the edit and compare documents to know whether to grey a
   control.

3. **`38fb3fc5` — `listedit`'s `can` also answers `makeList`.** The one list
   predicate the engine lacked (`lists.canMakeList`), computed through the same
   `block_around` + `items_for` that `make` uses.

4. **`9d452d09` — `noteflow` takes `para-in-note`.** `notes.paraInNote` and its
   predicate: a blank line inside a note body, and only there. `note.paraInNote`
   is an operation in the structure registry, so a second GUI could not offer it
   at all before.

5. **`48bc9326` — `tracks_now` names the lifetime its slice borrows from** (a
   one-line compile fix to `fd8a3d51`, found reading the diff back).

`README.md`'s service table rows for `headingedit`, `tableedit` and `noteflow`
were updated with the operations.

## Where #444 stands against the owners fence

Measured from `app/test/rules/ownership.mjs` (a `node` read of the two tables, no
build):

- 27 decisions, **21 unowned** (cap `UNOWNED = 21`), **15 model modules**, all 15
  still the client's (cap `UNOWNED_MODULES = 15`).
- **8** of the 21 are #444's: the five the issue names (list, insert, brackets,
  heading, structure) plus the three the #446 sweep listed under #444 (table,
  editor commands, note flow).
- For all 8 the `engine` name exists and is exposed, so *"the core answers it"*
  is green; every one still has a non-empty `view`, so *"the view does not answer
  it too"* is red.

**No fence number was lowered and no `expected.mjs` line was deleted**, because
no client module was deleted. `owners.mjs`, `ownership.mjs` and `expected.mjs` are
untouched.

## Why the client's copies were not deleted here

This is the first thing that has to be settled, and it is not a matter of
diligence:

- Every consumer of these rules is **synchronous**. They are CodeMirror key
  handlers (`list.splitItem` on Enter, `noteDeleteKeys` on Backspace/Delete,
  `snippetTab` on Tab), and the ribbon/hydra/context bar ask the predicates on
  every caret move. `runStructureAction` returns `boolean`: `false` lets the
  editor run its own Enter, `true` claims the key.
- Every engine call is **asynchronous**: `fetch` under `ksav serve`, Tauri
  `invoke` on the desktop, `postMessage` + JSON into the wasm worker in the tab.
- A key handler cannot await. If the decision is pending, returning `true`
  swallows Enter in ordinary prose and returning `false` lets Enter split a
  string or a nested body. There is no third answer.
- There is no synchronous link today. The wasm build instantiates the ~23 MB
  engine module **off the main thread** (`wasm-worker.ts`); the only synchronous
  in-process link in the app is `lexwasm.ts`, a small C-ABI wasm module over
  `ksav-lex`.

## What would let the copy be deleted (design, for the one design/UI pass)

Two mechanisms exist in this codebase's own idiom:

**A. A small synchronous wasm module (the `lexwasm` pattern) for the keystroke
rules.** A crate with C-ABI exports, built with `cargo build --target
wasm32-unknown-unknown`, its bytes emitted to a generated TS file and compiled on
first use — `tools/lexwasmbuild.mjs` is the whole recipe. The blocker: the rules
must compile **without typst**, and today `edits.rs`'s `noteflow`, `structure`,
`insertedit` and `commandedit`'s `unwrap-range` call `noteindex::Doc`, which
reads Typst's syntax tree (`noteindex.rs`). `docnodes.rs` and `scan` are already
typst-free (`ksav-lex`). So either a typst-free note reader is extracted first,
or `noteflow`/`insertedit` stay on the async service and only the true keystroke
rules (list, brackets, heading, table, insert plan) go synchronous.

**B. A pushed snapshot over the existing stateful document (#238).** The engine
already keeps a document open and applies edits one at a time (`scandoc.rs`,
`notes` service, `scanmirror.ts`/`indexmirror.ts`). If its answer carried the
structure, the enabled action ids and each rule's answer at the caret, the client
would read the last snapshot synchronously. Cheaper than a second wasm build, but
it needs a decision about the race: a key pressed before the answer for the
previous edit arrives.

Recommendation: **A** for the keystroke rules (a keystroke may not depend on a
round trip, which is the same argument `lexwasm.ts` makes), **B** for ribbon,
menu and hydra enablement, which may arrive a frame late.

## UI needed (nothing built here)

No new button or screen is part of #444. For the pass that deletes the client
copies, these are decisions, not code:

1. **Enablement arriving late.** Today `isEnabled` is synchronous, so ribbon and
   hydra controls grey out with the caret. From the engine the answer is either a
   pushed snapshot (B — no visible change) or an awaited call (A — a control may
   colour in a few milliseconds after the caret moves). Pick one before the
   ribbon is rewired.
2. **A refused action's words stay in the client.** The engine returns a reason
   code/id; `why.*` and the labels are i18n keys already in `i18n-he.ts` /
   `i18n-en.ts` and stay presentation. No wording moves into the core.
3. **The action registry is presentation, its ids are not.** `glyph`, `label`,
   `why`, `primary`, `group` are the view's; the `id` (`list.indent`,
   `table.mergeRight`, …) is what a key binding, a macro step and a config entry
   hold, so those ids belong wherever the engine's list of available operations
   lives.
4. **Error surface for a refused keystroke.** The existing status line
   (`setStatus(..., "warn")`) is what `insert.plan`'s refusals already use; a
   refused async operation should use it and not fail silently.

## Remaining engine gap (small, named for the next session)

- **`structure` has no `available`.** It answers `at`/`near`/`where` — which
  structure the caret is in and where it stands — but not the list of *operations*
  the caret can run, which is what the row's own question asks and what
  `structure.ts`'s `availableAt` / `isEnabled` / `whyNot` answer. The predicates
  all now exist on the engine side (`listedit can`, `tableedit can`,
  `headingedit can`, `noteflow para-in-note`); what is missing is one operation
  returning `{structure, actions: [{id, enabled}]}` for the action ids in
  `structure.ts`'s `STRUCTURE_ACTIONS`. Two refactors come with it: the `can`
  arms in `listedit_request`/`tableedit_request` factored into plain functions.
- `insert.ts`'s `snippetTab` (the writer's own snippet map) and `insertCommand`
  (registry lookup) are client plumbing, not document rules; `dirLang` is the page
  setup; `docLang`'s text half is `insertedit`'s `doc-lang`.
- `brackets.pairedDelimiters` is the two settings switches, not a document rule.

## Checks

- **Run:** `rustfmt --edition 2021` over `engine/src/docmodel.rs` and
  `engine/src/edits.rs` (parses both files; both are formatted). A `node` read of
  `ownership.mjs` for the counts above.
- **Not run, by the task's rule:** `cargo test`, `cargo build`, `cargo clippy`,
  `npm test`, `tsc`. So the Rust unit tests below are **written and unverified**,
  and the TypeScript edits were reviewed by reading, not type-checked.
- **Tests written (unrun):** `docmodel.rs` — `heading_edit_answers_in_utf16_offsets`,
  `heading_edit_moves_a_section_with_its_subsections_and_keeps_the_gap`,
  `heading_edit_deletes_a_section_and_unwraps_a_heading`,
  `heading_edit_makes_a_heading_of_the_line_in_hand`,
  `heading_edit_reads_the_contents_and_marks_a_heading_out_of_it`,
  `heading_edit_says_which_operations_the_caret_can_run`; `edits.rs` —
  `tableedit_says_which_operations_the_cell_can_run`,
  `listedit_says_whether_a_list_can_be_made_of_the_block`,
  `noteflow_breaks_a_paragraph_inside_a_note_body`.

## Files touched

- `ksav/engine/src/docmodel.rs` — the heading rules and their six tests.
- `ksav/engine/src/edits.rs` — `table_can` + `can` arm, `listedit can makeList`,
  `noteflow para-in-note`, three tests.
- `ksav/app/src/api.ts` — `HeadingEditOp`, `HeadingEditAnswer`, `headingEdit`
  signature.
- `ksav/app/src/transports.ts` — `headingEdit` sends op + args, `pos` optional.
- `ksav/README.md` — the three service rows.

Shortcuts taken that would be costly to reverse: none.
