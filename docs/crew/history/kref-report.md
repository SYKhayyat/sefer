# kref — Ksav issue #66, the Girsa side

Branch `work/kref`, worktree `~/.cache/ksav-crew/w-kref`.
Nothing was compiled or run: no `cargo`, no `npm`, no `tsc` (writer-only batch).
`rustfmt --edition 2021 --check` passes on every file touched (so every file
parses); the tests below are written and **unrun**.

## Owner's decision

The writer (Ksav) chooses the insertion shape each time. So nothing here
decides block layout, source-sheet syntax for `(a, b)`, or anything a document
looks like. Girsa answers *what text does this reference name, and what are the
candidates when it could be more than one*.

## Commits

- `78525e43` **ref: one lexicon accessor both applications can call (#66)**
- `4f0ce578` **post: name the /resolve errand Ksav asks Girsa for (#66)**
- `49943d8b` **search: a bare daf is a choice — which masechet (#66)**
- `b763d074` **girsa: POST /resolve — the text a typed reference names (#66)**

## What was built

### 1. Shared lexicon accessor (`sefer-crates/crates/girsa-ref/src/lexicon.rs`)

- `Lexicon::from_root(root) -> Result<Lexicon, io::Error>` — the shipped
  lexicon of one corpus root (both halves), for any caller in either app.
- `shipped_tsv(root)` and `join_rows(&mut String, &str)` — the two-file join
  (and the never-glue newline rule) in one place.
- `girsa-corpus::lexicon::Titles::read` now reads that accessor for the shipped
  half and keeps only its personal-layer rows on top; its private `append`
  copy is deleted.
- No version pin bump was needed: the shared crates stay at `0.5.6` (the
  version is unchanged, only code added) and both manifests already pin the
  path.

### 2. Route name (`sefer-crates/crates/girsa-post/src/routes.rs`)

- `routes::girsa::RESOLVE = "/resolve"`, documented as the smart-navigation
  errand, and added to the shared-path tests so it cannot collide with a Ksav
  path.

### 3. Bare `2a` is a choice (`girsa/crates/girsa-search/src/citation.rs`)

- `Citations::bare_daf(typed) -> Vec<Ref>` — when the line is an address and
  nothing else (`2a`, `ב.`, `1:2`) **and** that address is a daf, it lists every
  work on the shelf whose schema says its address starts with `דף`
  (`he_sections`), as the daf that was typed. Commentaries are left out (a bare
  daf is a masechet). A bare siman (`1:2`) is not listed (too wide to be useful)
  and a line that names a sefer (`ברכות ב א`) is not a bare daf at all.
  Whether the daf exists in each listed masechet is deliberately not asked —
  `/resolve` refuses a chosen work that lacks it as *the sefer is here and the
  address is not*.
- `Bar::citations()` is now `pub`, so the loopback resolves through the same
  `Citations` the search box uses (one answer to *which place is this*).

### 4. The Girsa service — `POST /resolve` (`girsa/app/src-tauri/src/post.rs`)

Request: `{ "typed": "berachos 2a", "style"?: "hebrew-full" | "hebrew-short" | "english" }`
or `{ "ref": "girsa:bavli/berakhot/2a" }` (a candidate the writer chose).

Answer states (JSON):

- `state: "one"` — one place: `ref`, `slug`, `display` (formatted citation with
  the sefer's schema words), `he_title`, `en_title`, `id` (first segment), `here`,
  `segments` (`[{id, text}]`), `text` (all segments joined by `\n`). This covers
  a single segment, a whole daf/chapter, a whole masechet (a typed sefer name
  alone) and a range (`2a:2-2b:1`), because `Citations::passage` reads the run
  the address names.
- `state: "ambiguous"` — `said` (sentence) and `candidates`
  (`[{ref, slug, display?, he_title?, en_title?, here}]`): from the resolver's
  own places, the candidates it could not rule out (sefer not on this shelf), or
  — when nothing else answered — the masechtos from `bare_daf`.
- `state: "unresolved"` — `said`; nothing in the lexicon matched.

The response-building body is `resolved_text(shared, typed, style)` — a
function of its own so it is testable without a webview.

## Tests (written, unrun)

- `sefer-crates/crates/girsa-ref/src/lexicon.rs` — two tests: the two halves
  joined by a newline (no trailing newline on the first file); a root with no
  lexicon is an error, not an empty map.
- `girsa/crates/girsa-search/tests/a_bare_daf_asks_which_masechet.rs` — three
  tests: bare `2a` lists the daf-addressed masechtos and neither the commentary
  nor the siman-addressed sefer; only an address-and-nothing-else is a bare daf
  (`ב.` yes, `ברכות ב א`/`ברכות`/`1:2` no); the text of a resolved ref is the
  words of every segment it names — one segment (`2a:1`), the whole daf (`2a`),
  a range (`2a:2-2b:1`) and the whole masechet (`שבת`).
- `girsa/app/src-tauri/src/adapter_tests.rs` —
  `a_typed_reference_answers_with_its_words_or_with_the_places_it_could_be`:
  against the fixture shelf, `Berakhot 2a` comes back `one` with text, segments,
  display and titles; `2a` comes back `ambiguous` with `girsa:bavli/berakhot/2a`
  among the candidates and not the siman-addressed Shulchan Arukh.
- `sefer-crates/crates/girsa-post/src/routes.rs` — the existing collision tests
  now include `RESOLVE`.

## UI needed (for the one design pass — nothing in this branch draws anything)

- **Ksav, the smart-navigation box** (the pen's existing single text input for
  smart navigation, no new Girsa screen): on submit, POST `/resolve` with
  `{typed}`.
  - `state: "one"` → insert per the writer's choice of shape (owner's decision):
    `text` as one block, or `segments` as separate blocks, or the `ref`/`display`
    for a citation line. Ksav already owns insertion.
  - `state: "ambiguous"` → a **chooser list** of `candidates`, each showing
    `display` (fallback `he_title` then `ref`); a candidate with `"here": false`
    is named but not insertable. Picking one re-asks Girsa with `{ "ref": … }`
    (or inserts from the candidate if the pen prefers to fetch text then).
    For a bare `2a` this is the "Which masechet?" question.
  - `state: "unresolved"` → show `said`; optionally offer Girsa's `/search`
    (already an errand) — that is existing behaviour.
- No new Girsa window UI, no new pane, no new settings.

## What was not done / not checked

- Build, `cargo check`, `cargo test`, clippy: not run (batch compiles later).
  The tests above therefore have not been executed.
- Ksav-side client/insertion code for `/resolve` is not in this branch (the
  issue's Girsa half only); Ksav still needs the `post::` caller and the
  chooser.

Shortcuts taken that would be costly to reverse: none.

## Files touched

```
girsa/app/src-tauri/src/post.rs
girsa/app/src-tauri/src/adapter_tests.rs
girsa/crates/girsa-corpus/src/lexicon.rs
girsa/crates/girsa-search/src/bar.rs
girsa/crates/girsa-search/src/citation.rs
girsa/crates/girsa-search/tests/a_bare_daf_asks_which_masechet.rs   (new)
girsa/docs/record/the-ksav-loop.md
sefer-crates/crates/girsa-post/src/routes.rs
sefer-crates/crates/girsa-ref/src/lexicon.rs
```
