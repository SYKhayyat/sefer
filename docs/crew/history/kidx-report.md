# kidx report — one held scan and note index per open document (#238)

Branch: `work/kidx` (2 commits, nothing pushed).
Writer-only: **no cargo build/check/clippy/test, no npm test, no tsc was run.**
Only `cargo fmt` ran (it parses the edited Rust files, nothing more). All Rust
and TS tests below are **written and unrun**.

## What the tree already had (checked first)

- `#238`/`#443`: the engine already keeps a **note index** per document key
  (`noteindex.rs`, incremental Typst tree, `notes` service) and a **scan**
  (`scandoc.rs`, UTF-16 wire snapshot, `scan` service). Both are keyed by the
  `doc` name the app's mirrors send.
- What was **not** covered: `edits.rs::structure_request` (the context strip's
  answer, asked on every keystroke and caret move) still called
  `scan_bytes(text, false)` + `nodes(...)` + `noteindex::Doc::new(text,
  Rules::app()).notes()` on **every** ask, and `noteflow_request` did the same
  note build; `edits.rs::unwrap_range` did both too. Neither read anything the
  engine already held.
- `Doc::notes()` is a from-scratch walk; the incremental cache in `Doc`
  (`refresh`) was only reachable through `answer`/`answer_whole`.

## The change

### 1. Engine: `kindex.rs` is the one owner (commit `9af03f07`)

New module `ksav/engine/src/kindex.rs` (registered in `lib.rs`):

- one table of open documents, keyed by the same `doc` key, LRU-bounded at 64
  (moved there from `noteindex.rs`, so there is one bound and one place an edit
  lands);
- each entry (`Held`) holds the **incremental note index** (`noteindex::Doc`)
  and, lazily, the **byte scan** (`Scan { facts: Facts, nodes: Vec<Node> }`).

Doors:

- `noteindex::notes_request` now goes through `kindex::get/hold/find/close`
  instead of its own `DOCS` table. On an edit it calls `Held::edited()`, which
  **drops the byte scan** (the byte scan has no incremental path), so the scan
  is rebuilt from the text on the next reader's ask; the note index is updated
  from the edit by the existing incremental path.
- `kindex::with_whole(doc_key, text, rules, |answer| …)` is the reader's door:
  it serves the held scan and note rows only when the held text equals `text`
  **byte for byte**, and otherwise builds the answer from `text`. The read path
  **never overwrites a live entry** — a reader of another text gets a fresh
  copy and the mirrors' entry is left for them to edit. A key with no entry is
  opened so the next ask for the same text is a hit.
- `noteindex::Doc` gained `text()`, `rules()` and `rows()` (`rows()` refreshes
  the kept index and returns the rows — no from-scratch walk).

Callers changed (`edits.rs`):

- `structure_request` (and the `note_at` closure inside it) reads
  `whole.scan.facts`, `whole.scan.nodes`, `whole.notes` instead of building
  them; it takes an optional `"doc"` field. With no `doc` (stateless callers,
  the existing tests) it builds the same answer from the text as before.
- `noteflow_request` and `unwrap_range` do the same and take the same optional
  `"doc"` field.

### 2. App: one document key per editor document (commit `331c8f92`)

- `indexmirror.ts`: `editorKey()` and a `docKeyField` (`StateField<string>`),
  created once per editor state.
- `main.ts`: the field is added to every state built by `makeState`;
  `noteMirror` and `scanMirror` read the key off the state (falling back to a
  fresh name for a state without one). The note mirror and the scan mirror now
  use **the same** key for one document, instead of `editor:…` and `scan:…`.
- `edits.ts`: `structure()` and `noteFlow()` send the document key
  (`api.ts` `Backend.structure` gained an optional `doc`; `transports.ts`
  passes it in the request body; `noteFlow` carries it in its existing args
  object). No other request shape or service changed.

## The staleness rule and its tests (unrun)

The invariant: an answer is only served for the exact text it was built from.

Tests written:

- `kindex.rs::a_held_document_answers_its_own_text_without_reading_it_again` —
  counts byte-scan builds (thread-local counter, steps not wall time) across two
  readers of one text: exactly **1**.
- `kindex.rs::an_edited_document_never_gets_the_index_of_the_text_before_the_edit`
  — opens a document, applies an edit as the `notes` service does, asks about
  the new text (heading present) and then the old text again (old answer), and
  never the other's.
- `kindex.rs::a_stale_held_document_is_not_answered_for_a_changed_text` — a
  text that differs from the held one is answered from the asked text, and the
  held entry is untouched.
- `kindex.rs::a_reader_of_an_unheld_key_opens_it_for_the_next_one`.
- `kindex.rs::the_document_asked_about_longest_ago_makes_room` (moved from
  `noteindex.rs`, which lost its copy).
- `edits.rs::a_structure_question_about_an_edited_document_is_never_the_previous_answer`
  — end to end: `notes` service opens/edits under a doc key, `structure` asks
  under the same key, the answer after the edit is the edited document's (not
  `heading` from the previous index), and the old text asked again still gets
  its own answer.

## What was NOT done (open, for the next batch)

- **Nothing was compiled or run.** The new tests and the changed services are
  unverified beyond `cargo fmt` parsing. A batch build is owed.
- **No bench.** `bench-keystroke.mjs` / `/structure` latency should be
  re-measured on a quiet box. The expected win: caret moves (no text change)
  and repeated asks now cost no lex and no Typst parse; per keystroke the note
  index is edited incrementally and the byte scan is rebuilt once (there is no
  incremental byte scan in the engine — `scandoc.rs`'s splice works on UTF-16
  wire facts, not the byte `Facts`, so it could not be reused).
- **Other whole-text readers still build their own scan** and could be moved
  onto `kindex::with_whole` the same way if given a doc key: `docmodel.rs`
  (`tags`, `outline`, `validity`, `brackets`, `styles`, `narrowing`), `words.rs`,
  `spell` and `linked.rs`. They are not on the per-keystroke structure path and
  were left alone.
- **`scandoc.rs` still has its own document table.** It is keyed by the same doc
  name now (the scan mirror shares the key) but holds a UTF-16 `Snapshot`, not
  the byte `Facts`/`Node`s, so merging it into `kindex` is a separate piece of
  work.
- **`structure`'s doc key comes from the focused view's state** (`edits.ts`). In
  a split, a structure question about a non-focused view's text is a mismatch:
  the engine then rebuilds from the text (correct, slower) instead of reusing
  the held entry. Threading the key per pane would need the pane's state at the
  call sites in `structure.ts`.
- Stale answers cannot be served, but a key mismatch costs a rebuild; if the
  panes case turns out to matter, the fix is per-view keys at the call sites.

## UI needed

None. No button, pane, label or visible behaviour changed; the only app-visible
effect is that the engine answers the same questions from a kept document
instead of rebuilding it.

## Notes for the next batch

- Rust tests added are unrun (see the list above).
- TypeScript was not type-checked (`tsc` is barred here); only the changed
  call shapes were kept consistent between `api.ts`, `transports.ts`,
  `edits.ts`, the two mirrors and `main.ts`.
- No `.comtai/` or other tool files were committed.
