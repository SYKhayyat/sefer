# kgen — #372 (generated documents) and #365 (the corpus), branch `work/kgen`

Writer-only pass: no cargo/npm/tsc run, no build. Every commit below is written and
checked only as far as `node --check`, `node test/rules/corpus.mjs` (a file-reading
check with no engine), a run of the pure generator/mutation functions in node, and
`rustfmt --check`. **Nothing here has been compiled or run against the engine or
TeX.**

## What the tree already had (not redone)

- **#365 — complete as landed**: 15 `.org` documents in `ksav/app/test/rules/corpus/`
  plus `UAT.org` at the root, `SOURCES.md` with a row per file, the 2 MB budget
  asserted in `corpus.mjs`, `KSAV_CORPUS_DIR` read by `corpus.mjs`, `engines.mjs`,
  `roundtrip.mjs`, `scanners.mjs`, `generated.mjs`.
- **#372 — Family A (node) landed**: `ksav/app/test/rules/generated.mjs` with 7
  mutations, seeded and replayable, in the gate as `editor-generated`.

## What was missing and what this branch adds

### 1. `5112cac4` — `ksav/engine/tests/parse_fuzz.rs` (#372, the panic half)

The Rust test named in TEST-PLAN L5 and in the issue's Programme, beside the
parser's own:

- loads the #365 corpus Org documents (and `UAT.org`; honours `KSAV_CORPUS_DIR`)
  and imports them to ksav through the engine's own Org reader
  (`docformat::format_request`, the same conversion `/format` answers);
- applies one edit from the near-miss list L5 names (14 kinds: drop a bracket,
  close the wrong one, nest a note two deep, a note in a list item, a call inside
  an argument list, an empty argument, an unbalanced quote, `#` with no name, a
  name from the wrong language, a knob with the wrong value type, a 400-character
  argument, a tab, a lone RLM, a CRLF), seeded by index, detail line carrying
  `doc#seed kind offset`;
- **test 1 (parser, all mutations, default 224 = 16 × 14; `KSAV_FUZZ=10000` is
  the exit test)**: `parse::partition` inside `catch_unwind`, every leaf / content
  block / raw / call-args offset inside the text and forwards;
- **test 2 (compile, small documents ≤ 8 KB, `KSAV_FUZZ_COMPILE` default 32)**:
  `probe::layout` inside `catch_unwind` within a 20 s budget; `Ok` or non-empty
  diagnostics; **every error diagnostic has `line` inside `1..=lines+1`** with
  `column` on that line; **a compiled mutation's printed text (`probe::text_runs`)
  has no `#` followed by a letter** (no source syntax); anti-vacuity asserts both
  at least one compiled and at least one refused mutation exist.
- Header states the intended `# mutants:` demonstrations (unverified).

### 2. `c8417747` — `ksav/app/test/rules/grammarwalk.mjs` (#372 Family B)

The grammar walk, the second half of L5:

- generated **from `engine/facts.gen.json`** — the `commands` table (each row's
  `insert` snippet is the argument shape the palette writes) and `command_support`
  (what each engine prints / prints approximately / refuses), so the registry's
  own table is the grammar;
- each caret is filled with a unique Hebrew witness word (except the three
  non-prose shapes: math `x^2 + 1`, picture empty path — the prelude's placeholder
  — and `#כלול` gets a part name so the line does not fall through to the
  prelude's `#כלול`-in-raw complaint; `#לטך`/`#קונטקסט` get `x^2`);
- per engine (Typst, LuaLaTeX, ConTeXt) it asserts: (1) every generated document
  builds, (2) every witness word it was given is on the page (Typst via the
  engine server `/compile` + `want_text` and `pages_text`; TeX via `ksav --engine`
  + PDF read with `pdf.mjs`), (3) no `#` followed by a letter on the page, (4)
  every command the capability table says that engine prints occurred in a built
  document, (5) every command the table says it `refused` is refused by
  `ksav report --engine E` with a line number (`reported.length >= refused.length`,
  all in range, exit 1);
- seeded (`KSAV_GRAMMAR_SEED`, default 372, printed/replayable; `random` on the
  schedule) and scaled by `KSAV_GRAMMAR` (default 24 per push, 2000 nightly);
- **cost split**: Typst compiles every document; LuaLaTeX and ConTeXt build the
  **covering prefix** (documents in order until every supported command has
  occurred in one) — ~12 documents per TeX engine at any scale, so the 2000-doc
  sweep is the reference engine's;
- registered in `tools/gate.mjs` as `editor-grammarwalk` (group `latex`, tree
  `editor`, needs the release engine); `package.json` gains `npm run grammar`;
  the schedule in `ci.yml`'s latex job now sets `KSAV_GRAMMAR=2000`,
  `KSAV_GRAMMAR_SEED=random`, and `KSAV_FUZZ=400` (the near-miss 400-mutation
  scale was promised as nightly but was wired nowhere);
- the gate is now 77 checks: `gateChecks` moved 76→77 in `ksav/README.md`,
  `CONTRIBUTING.md`, `HANDOFF.md`, `docs/your-first-change.md`;
- pure generator functions are exported and the run is behind
  `import.meta.url === file://${process.argv[1]}`, so the generator can be
  exercised without a build/engine (as done here).

### 3. `6421605a` — `generated.mjs` near-miss list + two new rules

- the 14 near-miss mutations L5 names join the original 7 on the same seeded
  generator;
- **rule 8**: a failed `/compile` (PDF and HTML) must name a line of the text it
  was given (integer `line` in `1..=lines+1`), never a diagnostic past the text
  or without one;
- **rule 9**: a PDF that built prints no `#` followed by a letter, asked with
  `want_text: true` and read from `pages_text` rather than guessed from source;
- `complete` moves from 7 to 9 results. TEST-PLAN §5 records both halves of #372
  and replaces the old sentence that said step 11 was only `npm run fuzz`.

### 4. `a19da189` — `corpus.mjs` twelve-to-fifteen bound (#365)

The programme says twelve to fifteen documents chosen for shapes; nothing asserted
it. `corpus.mjs` now records `the folder holds twelve to fifteen documents (#365)`
for the committed folder (bypassed when `KSAV_CORPUS_DIR` is set, so the bale is
unaffected), and the header's mutants list gains the matching row.

## What was actually run

| check | result |
|---|---|
| `rustfmt --edition 2021 --check tests/parse_fuzz.rs` | clean |
| `node --check` on `grammarwalk.mjs`, `generated.mjs`, `corpus.mjs`, `gate.mjs` | clean |
| `node test/rules/corpus.mjs` (no engine needed) | `corpus · 15 documents, 1214 KB — 9 passed, 0 failed`, exit 0 |
| `KSAV_CORPUS_DIR=<two org files> node test/rules/corpus.mjs` | `9 passed, 0 failed`, exit 0 |
| pure generator run in node (`generate` per engine, 24 docs, seed 372) | typst pool 169 / covered by doc 12; latex pool 60 / covered by doc 12; context pool 60 / covered by doc 12; unique witnesses per doc; no `\|` left in any body |
| all 21 mutation functions over a sample document (extracted slice in node) | every one changed the text and returned a `where` |

**Not run, on purpose (task rules):** `cargo build/check/clippy/test`, `npm test`,
`tsc`, `node test/rules/generated.mjs`, `node test/rules/grammarwalk.mjs`, and any
TeX build.

## Things the batch compile is likely to tell us (risks, stated)

1. `parse_fuzz.rs` has never been compiled. The two spots most likely to need a
   touch-up are the `serde_json::Value == true` comparison and any rustfmt/clippy
   nit in the test bodies; the API calls used (`format_request().json()`,
   `parse::partition`, `probe::layout`, `probe::text_runs`, `Diagnostic` fields)
   were read from the source, not guessed.
2. **New rule, not known-green**: `parse_fuzz.rs`'s strict "every error diagnostic
   has a line" and `generated.mjs` rule 8 can go red on diagnostics that currently
   carry `line: None` (pointing into the prelude). That is the rule the issue
   states, so a red is a finding to file/list in `expected.mjs`, not a broken test.
3. `generated.mjs` rule 9 ("no source syntax printed") has no known occurrence; a
   red there is a real bug the new mutation shapes found.
4. `grammarwalk.mjs` builds documents from the palette's own insert templates, so
   a red in rule 1/2 means a command the table calls native does not build or does
   not print its text in that engine — exactly what the walk is for. Places to look
   first if the TeX cover is red: an `approximate` command printing nothing, and
   `ksav report` grouping several refused gaps on fewer lines than
   `refused.length` (rule 5's `>=` count).
5. **Gate cost**: `editor-grammarwalk` adds 24 Typst compiles plus up to ~12 small
   TeX builds per TeX engine per push in the already-long `latex` job. If that
   job nears its 45-minute cap, lower `COVER` (currently `min(COUNT, 12)`), or move
   the cover to nightly only. On the schedule, `KSAV_GRAMMAR=2000` adds 2000 Typst
   compiles through the server in the same job; if that is too much for the job,
   `npm run grammar` can be a separate scheduled step instead.
6. The `# mutants:` header of `grammarwalk.mjs` describes intended
   demonstrations only; none is in `test/mutants.mjs` yet (adding an unverified
   mutant to the runner could fail on a fence unrelated to it).

## UI needed

None. No buttons, screens, or view changes — database/rules/gate/docs only.

## Not touched

`.comtai/` (not present in this worktree, not committed), no push, no gh, no web,
no subagents.
