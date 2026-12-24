# Girsa #22 items 1–2 — converter that fills the existing Aramaic dictionary

Branch `work/gdict`. Writer-only: no cargo, npm test, tsc or build was run.
`node --check` and the new node test file were run; the Rust test was written
but not compiled or run.

## Commits

- `1cae23c7` `Convert BDB's Aramaic entries into the shelf's aramaic.json format (#22 items 1-2)`
- `9bef9695` `Test the BDB-converted Aramaic file through the existing dictionary lookup (#22 items 1-2)`

Working tree clean after the commits.

## What exists now

The lookup was already in the tree (`girsa_corpus::dictionary::aramaic` and MCP
`aramaic`); I added only the missing converter.

- `girsa/tools/build-aramaic-dictionary.mjs` — node CLI, exposed alongside the
  other importers (`tools/lay-out-otzarlib.mjs`, `tools/normalize-library.mjs`):
  `node tools/build-aramaic-dictionary.mjs <BrownDriverBriggs.xml> <aramaic.json> [--version <label>] [--dry-run]`.
  It reads the XML as data only (small XML tokenizer; no DTD/external entities),
  takes only `<part xml:lang="arc">` entries (Hebrew parts excluded), writes the
  existing `aramaic.json` schema with `version`, file `source`, and per-entry
  `headword`, `meaning`, `source`. Every entry's `source` is
  `Brown-Driver-Briggs (public domain); XML CC BY 4.0; Open Scriptures Hebrew Bible Project`.
  Headword forms at the head of a BDB entry each get their own row; the gloss is
  the rest of the entry as plain text (part of speech, defs, stems, senses,
  refs) without the headword or `<status>`. Bare root stubs with no gloss after
  the headword are skipped and reported by id rather than written with an empty
  meaning (which the loader would refuse whole). `--dry-run` reports without
  writing; invalid/non-Aramaic XML and empty versions are refused.
- `girsa/tools/fixtures/bdb-aramaic.xml` — small fixture excerpt (six Aramaic
  entries plus one Hebrew entry spelling the same headword differently), not
  the whole file.
- `girsa/app/test/aramaicfrombdb.test.mjs` — node test over the fixture
  (20 checks): Aramaic-only reading, provenance on every row, skipped root stub,
  alternate headwords, status/headword not leaking into meanings, and refusal of
  XML with no Aramaic part.
- `girsa/crates/girsa-corpus/tests/a_dictionary_says_where_its_words_came_from.rs`
  — added `the_aramaic_dictionary_built_from_bdb_is_answered_by_the_lookup`: runs
  the converter over the fixture into a temporary corpus root, then asks the
  existing `aramaic::answer` (Told with version/source/meaning for `אב`, `אבד`,
  `אבא`; the Hebrew "freshness" entry absent; Silent counts 6 entries / 4
  normalized headwords). **Not run** (no cargo allowed).
- `girsa/docs/tools.md` — documents the converter beside `lay-out-otzarlib.mjs`.
- `girsa/docs/coverage.md` — window test file count updated 41 → 42 for the new
  `app/test` file.

## Checks run

- `node --check tools/build-aramaic-dictionary.mjs` — passed.
- `node --check app/test/aramaicfrombdb.test.mjs` — passed.
- `app/test/aramaicfrombdb.test.mjs` run directly with node — 20 passed, 0 failed.
- Converter run on the supplied full
  `~/.cache/ksav-crew/data-bdb/BrownDriverBriggs.xml` to a temp path
  (not committed): read 852 Aramaic entries in 23 parts, wrote 823 rows under
  741 headwords, skipped 63 bare root stubs, no empty headwords/meanings.
- Rust test above: **written only, unrun**.

## UI needed

None for this task: the converter is an offline data tool and the lookup is
already exposed through the existing MCP `aramaic` tool. No buttons, screens or
settings were added; if a reader-facing dictionary panel is wanted later, that
is a separate UI decision.
