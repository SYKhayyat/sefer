# Ksav #315 — process mass (work/ds8-mass)

Branch `work/ds8-mass`, cwd `~/.cache/ksav-crew/w-mass`.
Two commits:

- `9049cd59` `fix(docs): prose counts are generated from the facts that measure them (#315)`
- `c1ded23e` `docs: FRONTENDS.md points at the decision record instead of copying it (#315)`

## 1. Prose-count fences replaced with generated counts

**Finding.** The documentation fence existed but still required a hand edit every
time a fact moved. `830fb534` is the example in the log: two commands added to
the engine and the same count replaced in five places across three prose pages.
Two prose counts had already drifted with no test catching them:
`docs/your-first-change.md` said **"Nine checks"** (the gate has 73) and
`ksav/README.md` said **"CI does it in nine jobs"** (ci.yml has 11).

**What changed.**

- `ksav/app/test/docfacts.mjs`
  - Added fact `headingLevels`, measured from `#let _hd_levels = N` in
    `ksav/engine/typst/ksav.typ` (9).
  - Added `rewriteMarkedCounts(text, F)`: writes the value of every
    `N<!--=fact-->` marker from what measures it, preserving the page's spelling
    (comma grouping, or an English number word), and uses `claimNumber` so a
    floor fact (`appAssertions`, `engineTests`, …) is written at its declared
    floor. Unknown facts are returned in `missing` and left untouched.
  - `markedClaimsIn` now reads word-number markers too (`nine<!--=…-->`), and
    `says()` compares a sentence across its generated marker.
  - `CLAIMS` gains the two README heading-level claims (derived from `headingLevels`).
- `ksav/app/tools/doc-counts.mjs` (new): `node tools/doc-counts.mjs --write`
  rewrites every marked count in every living page from the measured facts;
  without `--write` it lists out-of-date pages and exits 1. Imported facts are
  the same `docfacts.mjs` the test uses (the suite's `.tmp-test/` must exist, as
  the tool's header says).
- `ksav/app/test/documentation.test.mjs`: the marked-number fence is now a
  **generated** check — the page on disk must equal what the fixer returns, with
  the fix command in the message — plus fixer self-tests (rewrite, comma style,
  word style, floor, unknown fact, marker-aware `says`).
- Markers added to every counted prose claim in `README.md`, `ksav/README.md`,
  `docs/start-here.md`, `docs/from-word.md`, `CONTRIBUTING.md`,
  `docs/your-first-change.md`: commands, offered, templates, bindings, Hebrew
  and English entries, gate checks, heading levels, destinations, CI jobs, and
  the four README floors. 30 markers total; all currently equal the measured
  facts (checked with a read-only consistency pass over the working tree).
- `docs/your-first-change.md`: "Nine checks"/"one of the nine" → the measured
  `73<!--=gateChecks-->`/"; the stale `FAIL … says "954 tests"` example becomes
  the placeholder `more than N tests` and points at the floor + fixer.
- `ksav/README.md`: "CI does it in nine jobs" → "that is how CI runs it".
- `ksav/app/test/readme.test.mjs`: the literal `/nine levels/` assertion is
  replaced by `word(facts().headingLevels)` (and checks both README spellings).
- `ksav/app/test/mutants.mjs`: the floor mutant no longer hardcodes
  `more than 100 binaries` — it reads the claim off the README at load time and
  doubles it; added a `documentation-marked-count-disagrees` mutant that
  doubles the root README's marked binding count (derived from the page).
- `docs/troubleshooting.md`: the failure-table row for a stale marked count,
  naming the fixer.

## 2. Duplicated or dead documentation cut

Files **removed**:

- `HANDOFF-frontends.md` — 71 lines, a handoff dated 2026-11-30, referenced by
  no file in the tree (checked with `git grep` before removal), superseded by
  `HANDOFF.md`'s later sittings and by
  `decisions/2026-11-23-frontends-are-views-in-boxes.md`. It also carried stale
  figures ("10 of 13 green", "14982 checks") that no fence covers. No owner
  ruling was in it.

Files **cut but not removed**:

- `FRONTENDS.md` — reduced from 271 lines to a 16-line pointer to
  `decisions/2026-11-23-frontends-are-views-in-boxes.md`. It was a verbatim
  draft of that record (147 identical long lines by the duplication sweep),
  kept as a filename because source comments, tests and one decision record link
  to it (`FRONTENDS §3`, `FRONTENDS step 9`). Its one unique ruling — the answer
  to #314 that the split tree is kept, with the owner's stated window-model
  reason — is preserved verbatim in the pointer. The older "decided by Claude;
  veto if wrong" note-delete paragraph is superseded by the record's
  owner-decided `noteDelete` setting.

Nothing under `decisions/` was deleted or edited, and no statement of the
owner's rulings (`[SHAUL]` / Q1…Q12 / recorded decisions) was removed.
`HANDOFF.md`, `SESSION_LOG.md`, `NOTES-PLAN.md` (the `[SHAUL]` rulings), the
dated audits and all `decisions/` files are untouched.

## 3. Not run / what was checked

- Per task rules I did **not** run `cargo build/check/clippy/test`, `npm test`
  or `tsc`.
- Level reached: **written and syntax-checked**. `node --check` passes on all
  five changed/new `.mjs` files (`docfacts.mjs`, `documentation.test.mjs`,
  `readme.test.mjs`, `mutants.mjs`, `doc-counts.mjs`). A read-only Python
  consistency pass confirmed all 30 `<!--=fact-->` markers equal the measured
  facts in this tree and that `rewriteMarkedCounts` would change no page.
- The new/changed assertions are unrun and will be exercised by the batched
  build/test step.

## 4. UI needed

None. This change is documentation and test tooling only: no control, label,
panel, binding or visible surface is added or changed. No design-pass item.
