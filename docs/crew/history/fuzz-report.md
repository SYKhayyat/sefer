# Task fuzz report — #372 generated documents and #486 English container names

Work tree: `~/.cache/ksav-crew/w-fuzz`, branch `work/fuzz`. One commit
(`b2c993b3`). Nothing pushed, no cargo run, no build, no screenshots.

## State of the two issues in this branch

Both issues were already implemented in the branch this worktree was cut from
(`work/kint`, at `48dffbd6`):

- **#486** — `ksav/engine/src/edits.rs::legal_at_in` resolves the enclosing
  node's name through `docmodel::hebrew_name` before checking
  `facts.containers` (commit `ec790290`), and `docnodes::canonical_name` now
  reads the prelude's `command_en` pairing instead of a hand-written second
  table (commit `e7b0fc77`). All 66 measured containers have an English alias in
  `command_en` (checked against `engine/facts.gen.json`), so the whole family is
  covered, not one example. There is a Rust unit test
  `page_level_commands_see_english_containers` in `edits.rs` (blockquote in,
  bold out).
- **#372** — Family A lives in `ksav/engine/tests/parse_fuzz.rs` (all 14
  near-miss mutations from `TEST-PLAN.md` L5, offset/panic assertions and the
  compile half requiring a line on every refusal and forbidding `#name` on the
  printed page) and `ksav/app/test/rules/generated.mjs` (the same family over
  the corpus through the engine server and the TS scanner, with the export and
  PDF/HTML rules). Family B lives in `ksav/app/test/rules/grammarwalk.mjs`.
  Both are registered in `ksav/tools/gate.mjs` (`editor-generated`,
  `editor-grammarwalk`, `parse_fuzz` under `engine-tests`) and the nightly
  values are set in `.github/workflows/ci.yml`.

## The one defect found and fixed (`b2c993b3`)

`ksav/engine/tests/parse_fuzz.rs`: commit `24c6c672` added to satisfy the skips
fence (`test/skips.test.mjs`, rule "a variable that changes what the test does
must refuse to honour it") two **unconditional** assertions:

```rust
assert!(std::env::var_os("CI").is_none(), "KSAV_FUZZ is honoured only … not in CI");
assert!(std::env::var_os("CI").is_none(), "KSAV_FUZZ_COMPILE is honoured only … not in CI");
```

The other files that commit touched put the same assertion inside the guard
that honours the variable (`if std::env::var_os("KSAV_BLESS").is_some() { assert
CI is none; … }`, or the skip branch in `parallel.rs`). Here it sat at the top
of the test body, so it would panic on every CI run because GitHub Actions sets
`CI=true` — both parse_fuzz tests would fail before parsing any mutation.

Fix: in CI the two knobs are ignored and the per-push defaults are used
(224 mutations for the parser test, 32 for the compile test). The nightly's
large grid for this family is the node rules' (`ci.yml` sets `KSAV_FUZZ=400` in
the latex job), not `parse_fuzz`'s. Both test bodies still name `CI`, so
`test/skips.test.mjs` stays green.

## Checks run here (node only)

- `node test/run.mjs skips` → 5 passed (after the edit; the skips fence itself).
- `node test/run.mjs grammar` → 5 passed.
- `node test/run.mjs commanden` → 9 passed.
- `node test/run.mjs mode` → 128 passed across keymodes/modeline.
- `node test/rules/generated.mjs` → exits 0 with "no ksav release binary".
- `node test/rules/grammarwalk.mjs` → exits 0 with "not measured here — no
  lualatex or context on the PATH".

## What was not run, and needs a build

Per the task's rules no cargo/build was run, so the Rust edit was written by
reading and is unverified by the compiler:

```text
cargo test --test parse_fuzz -- --nocapture
cargo test --test parse_fuzz -- --nocapture   # with CI=1 to confirm the fallback
KSAV_FUZZ=10000 cargo test --release --test parse_fuzz -- --nocapture
```

Also unrun (need the release engine and TeX): `grammarwalk.mjs`/`generated.mjs`
at nightly scale (400 mutations, 2000 documents) and the `editor-grammarwalk`
TeX cover. Nothing in the #486 family has a remaining known gap.

## UI questions

None raised by this task (no new controls or redesign; no screenshots).
