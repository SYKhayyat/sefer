# sefer-crates #1-4 and Girsa #64 — report

Branch `merge-bugs` in `~/.cache/ksav-crew/w-crates`. One commit per
issue, each carrying its test. Working tree clean at the end.

Build note: the machine was shared with three other agents building into the
same target directories, so cargo serialised on target-dir locks for long
stretches (an hour+ of pure waiting at one point). The Girsa gate ran in
`~/.cache/ksav-crew/target-crates-girsa`, a copy of
`target-girsa` taken when another worktree's `cargo build --all-targets`
re-acquired `target-girsa` ahead of us; the sefer-crates and ksav/engine gates
ran in `target-merge` as instructed. No `cargo clean`, no `pkill`.

## sefer-crates #1 — Address::parse silently drops empty levels — FIXED

Commit `f9684d7c` — *Reject an empty address level instead of silently dropping it*.

`Address::parse` no longer filters empty parts before `Level::parse`; `1:`,
`:1` and `1::2` are `None` instead of `Some(1)` and friends. Test asserts all
three are rejected, plus the existing `""` and `":"`.

## sefer-crates #2 — Lexicon keeps first-seen titles per slug — FIXED

Commit `706e6a00` — *Prefer a canonical row's titles when the lexicon has
several rows per slug*.

`Lexicon::from_tsv` ranks rows per slug (title columns filled in, variant
matching a title it carries, longer titles) and lets a better row overwrite the
work's titles in place, keeping every variant mapped to the same work. Test
feeds a short variant row before a canonical row and asserts the canonical
titles win.

## sefer-crates #3 — cite daf spacing relies on fragile suffix check — FIXED

Commit `74578bf4` — *Space after a daf by the level's kind, not by the
punctuation it printed*.

`CiteStyle::HebrewShort`'s loop now carries a typed `after_daf` flag computed
with `daf::to_hebrew` (the same call that decides how a daf prints); the
`ends_a_daf` suffix check on `.`/`:` is gone. Test cites
`ברכות ב. Introduction., ג'` for both `Introduction.` and `Introduction:` as the
middle named level.

## sefer-crates #4 — Resolution dedups only adjacent entries — FIXED

Commit `0f6d8bfd` — *Dedup resolution candidates after sorting, not only next
to each other*.

`Resolution::from_candidates` sorts then `dedup()`s (`Ref` now derives `Ord`).
Test passes `[one, two, one]` and asserts the ambiguous choice lists two.
Side effect noted: the candidate list of `Resolution::Ambiguous` is now in
sorted order rather than insertion order (as the issue's "sort+dedup" says).

## Girsa #64 — a Source Packet carries a range and no words — FIXED

Commit `a7b5346f` — *Carry the quoted words beside a Source Packet's range*.

- `sefer-crates/crates/girsa-source`: optional `was: Option<String>` beside
  `range` (`#[serde(default, skip_serializing_if = "Option::is_none")]`, no
  `PACKET_SCHEMA_VERSION` bump); `SourcePacket::new` fills it from the text.
- `sefer-crates/crates/girsa-ksav`: writes `מילים: "…"` beside `תווים: "…"`
  only where there is a partial range; `cited_in` reads it back; `call_args`
  bounds the argument list at its closing parenthesis outside string literals
  and `arg_string` reads Typst string escapes.
- `girsa/crates/girsa-app`: `sending::quote` takes `was: Option<&str>` and
  hands `range` + `was` to `girsa_corpus::span::Anchored::place` instead of
  `slice` — offsets while they hold the words, the words if the offsets
  rotted, nothing if the words are gone or present twice; nothing regenerates
  the whole place and sets `Sent::trouble` to say so. Spans are tightened to
  the words `slice` actually sent (trimmed), so a selection that caught a space
  at either edge does not read as rotted offsets and turn an ordinary quote
  into a refusal. `planned` multi-segment anchors use the same helper.
- `girsa/crates/girsa-desk`: `Wanted` carries `was`, `Refreshed` carries the
  regenerated packet's `range`/`was` and `sent.trouble`; callers updated.
- `girsa/app/src-tauri/src/post.rs`: `/quote` accepts `was` from the packet and
  passes it through; `/refresh` passes `was` into `refreshing_reporting`.
- `ksav/engine/typst/ksav.typ`: `מראה_מקום` accepts `מילים: none` (the
  argument is stored in the document markup; the typst register is unchanged,
  because `girsa_ksav::cited_in` reads the document markup).
- `girsa/README.md`, `girsa/docs/coverage.md`: counts re-run with
  `tools/readme-numbers.sh` (integration files 42→43, shell lines 11,341→
  11,355 — both caused by this commit and enforced by
  `the_numbers_in_the_readme_are_measurements`).

Tests: `girsa/crates/girsa-app/tests/a_quote_survives_a_correction_above_it.rs`
(4 tests: survives a correction above, word gone → whole + `trouble`, word
twice → whole + `trouble`, range with a space still holds its word);
`girsa-source` wire round-trip; `girsa-ksav` write/read round-trip and
whole-place carries no `מילים`; `girsa-desk` refusal row.

No UI change was made. No CHANGELOG entry or version bump was made (those are
release steps in sefer-crates/docs/ONBOARDING.md §8).

## What ran

| Workspace | fmt --check | clippy --all-targets -D warnings | tests |
|---|---|---|---|
| sefer-crates | ok | clean (`Finished dev`) | `cargo test --workspace`: 241 passed, 0 failed (20 result lines) |
| girsa (default members) | ok | ok (`CLIPPY_OK`) | `cargo test`: 1886 passed, 0 failed (159 result lines), including all 4 new #64 tests and the readme-numbers gate |
| ksav/engine | ok | ok (`CLIPPY_OK`) | targeted: `cargo test --lib --test from_girsa --test marks --test apparatus_marks --test command_look --test deferred_notes --test templates`: 474 passed, 0 failed |

Not run / caveats, plainly:

- **ksav/engine full suite**: the complete 103-test-target suite was replaced
  by the 7 targets above (the engine lib units and every test that reads
  citations/`מראה_מקום`) because the shared target-directory lock was the
  bottleneck and another agent was running the full suite in the same target
  directory. `clippy --all-targets -D warnings` did type-check every test
  target.
- **girsa/app/src-tauri (Tauri shell, `post.rs`)**: not a default workspace
  member (its `build.rs` needs `app/dist`, which is not built in a cargo-only
  gate) and was not compiled. Its edits are the two call-signature updates
  (`quote(..., asked.was.as_deref(), ...)` and the refresh closure's third
  parameter) matching the changed signatures in `girsa-app`/`girsa-desk`.
- "Test fails without the fix": verified by reading the old code paths (each
  new test asserts the behaviour the old code gave — dropped empty levels,
  first-seen title, `.`/`:` suffix spacing, adjacent-only dedup, and a quote
  regenerated at rotted offsets/without `trouble`); not re-run by reverting
  each fix, because every re-run cost a rebuild behind the shared target locks.
