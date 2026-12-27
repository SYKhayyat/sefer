# What CI runs, and the fast local loop

The workflow is `.github/workflows/ci.yml`. This page says when it runs, what
each job is, and how to check a change on a desk without waiting for a runner.

## When it runs

| Event | What runs |
|---|---|
| push to `main` or `work/gmerge` | the areas that changed (see below) |
| push of a tag | every job; a tag also starts the installers |
| pull request (any branch) | the areas that changed |
| `workflow_dispatch` | every job, plus the nightly slow checks |
| schedule, 02:17 UTC nightly | every area; the nightly job runs; the rule walks use a fresh random seed |

A push to any other branch does not run CI: a work branch is checked by opening
the pull request that will land it.

Concurrency is one group per ref (`ci-<ref>`), and a newer run cancels the older
one in that group. A tag run is never cancelled (`cancel-in-progress` is false
for `refs/tags/`). The nightly run has a group of its own, so a push never
cancels it.

## Which areas changed

The first job, `changes`, runs `.github/scripts/areas.mjs` and answers four
questions: did `ksav/`, `girsa/`, `sefer-crates/`, or a shared file change?
Anything outside those three trees is shared — the workflow files themselves,
`.github/scripts/`, `both/`, `tools/`, `flake.nix`, the root configuration.
A shared change turns every area on.

A tag, the nightly schedule, `workflow_dispatch`, an empty diff, a new branch
with no commit to diff against, or a diff that cannot be read also turn every
area on: guessing "nothing changed" when the answer is unknown would skip a job
that was needed.

Each job that can be skipped names `changes` in `needs:` and asks about its own
area:

| Area | Jobs |
|---|---|
| `ksav/` | editor, engine, latex, formatting, engine on macOS, engine on Windows, the browser build and its shards, the assembled app, both Emacs jobs, desktop shell |
| `girsa/` | girsa rust, licences, girsa shell, girsa on macOS |
| `girsa/` or `sefer-crates/` | girsa rust, girsa on NixOS, girsa on macOS (Girsa builds against `../sefer-crates`) |
| `sefer-crates/` | sefer-crates |
| any of the three | sefer-crates dependents, the three builds |

The installer job has its own rule — tags and `workflow_dispatch` only.

## The browser suites are built once and sharded

`wasm-build` builds the wasm engine, the offline bundle, runs the wasm smoke
test, builds the release engine, and uploads the bundle (`app/dist` and the
release `ksav` binary) as one artifact.

`browser` and `browser-slow` are each a matrix of four shards that download that
artifact and run one slice of the group. `KSAV_GATE_SHARD=N/M` is the switch: it
takes every M-th check in the group's order, starting at the N-th, and every
shard together is the whole group exactly once. The `run:` line still names the
real group (`node tools/gate.mjs browser --require`); the shard lives in the
job's environment.

This replaces two jobs that each rebuilt the bundle and ran their whole half.
The browser half used to take 33 minutes and the slow half 62 minutes (run
52026302395); the slow half was dominated by a single rule.

## What moved to the nightly job

The `nightly` job runs on the schedule and on `workflow_dispatch` only, and it
runs two groups that could not fit a normal push:

- `browser-nightly` — `browser-doors`, one rule that took about 1800 seconds on
  its own in run 52026302395 (every command's menu row, palette row and button
  against its key). No shard of it makes the 20-minute push budget.
- `mutants` — `editor-mutants`, the declared mutations that prove a fence can go
  red. It was about 570 seconds of the editor job because it rebuilds the engine
  for the mutants that break Rust or the prelude.

Both still run: they are nightly coverage, not deleted coverage. Run them on a
desk with the commands below when you change the thing they guard.

## The fast local loop

Everything a check is lives in one runner; never spell a check command out by
hand. `cd ksav` first, then pick the group for what you changed.

For editor code (TypeScript, tests, rules):

```
cd ksav
node tools/gate.mjs editor
```

For the engine crate:

```
cd ksav
node tools/gate.mjs engine
```

For formatting only, which answers in seconds:

```
cd ksav
node tools/gate.mjs fmt
```

For the browser rules after a `dist/` exists (the offline bundle; build it the
way CI does before these):

```
cd ksav
node tools/gate.mjs browser
```

The slow browser rules on their own, and one shard of them the way CI splits
them:

```
cd ksav
node tools/gate.mjs browser-slow
KSAV_GATE_SHARD=1/4 node tools/gate.mjs browser-slow
```

The nightly groups, when you changed what they guard:

```
cd ksav
node tools/gate.mjs browser-nightly
node tools/gate.mjs mutants
```

The help lists every group, tree and check, and `node tools/gate.mjs --help`
runs nothing:

```
cd ksav
node tools/gate.mjs --help
```

A name is a group (a kind of check) or a tree (a body of code). Naming a tree
runs every check about that tree, formatting included. A partial run ends by
naming every check it did not run, so a green subset never claims to be the
whole gate.

The rest of the repository has its own gates, in `girsa/` and `sefer-crates/`;
the CI jobs named above are the commands they run.

## Marked numbers in the documentation

The counts in `girsa/README.md`, `girsa/docs/tools.md`, `girsa/spec.md` and
`girsa/docs/coverage.md` are marked with HTML comments such as
`**15,454**<!--=shell-lines-->`. The test
`the_numbers_in_the_readme_are_measurements` in `girsa-app` recounts every one
of them, and fails when a page states a number the tree does not have.

`girsa/tools/quick.mjs` runs that test whenever anything under `girsa/` changed,
so merged work that moves a count is caught in the fast loop rather than on a CI
runner. The single fix for a stale number is named in the failure message (and
repeated by `quick.mjs`): from `girsa/`, run

```
bash tools/readme-numbers.sh
```

and commit the pages it rewrote. Do not hand-edit a marker.

Counts of things that matter — commands, crates, bins, examples, rules, search
modes and test files — are asserted exactly. The two line counts
(`shell-lines`, `styles-lines`) are allowed to drift by up to 2% before the test
complains, because unrelated merged work moves them; the script still writes
the exact count.
