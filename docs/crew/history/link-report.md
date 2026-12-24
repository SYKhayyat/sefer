# Linked commentary (#64, #68) — report

## Outcome

- **#64 — linked commentary ordering: data/engine side FIXED.**
  commit `f3a53bff` — `ksav/app/src/linked.ts` (`baseOrder`, `explicitOrder`, `sortCommentary`, `notePlan`), tests in `ksav/app/test/linked.test.mjs`.
- **#68 — headings transferred into sorted commentary: data/engine side FIXED.**
  commit `a55d1e32` — `transferHeadings` in `ksav/app/src/linked.ts`, tests in `ksav/app/test/linked.test.mjs`.
- The boundary ratchet in `ksav/app/test/boundary.test.mjs` was raised 84 → 85 for the new editing module (the same path `headings.ts` takes: it reads the grammar to write a document back, not to answer a model question).

Nothing outside this worktree was touched. No UI changes were made, per the task. No engine/prelude/vocabulary command was added; the data side reuses the existing invisible `#עוגן` / `#chunk_anchor` anchor as the explicit linker marker.

## What was checked

- Level reached: **written + syntax-checked only** (`node --check test/linked.test.mjs`). Per the writer-only rule I did **not** run `npm test`, `tsc`, `eslint`, `cargo test/check/clippy/build`, and did not run the new tests. The test file is 516 lines of assertions in the suite's `check/ok/notOk` harness and must be run in the batched build.
- I read the real scanner/model APIs first (`spans.ts` Scan/Node/closes, `plaintext.ts`, `channels.ts` `seriesOf`/`channelLine`/`DEFAULT_CHANNEL`, `note-commands.ts`, `headings.ts`, `deferred.ts` sortBodies) and the static fences (`boundary`, `modulesurface`, `grammar`, `enginefacts`) my new module is subject to. No casts, no copied command tables, no regex markup stripping, no new exports unread by a test.

## Design, against the plan and the two clarifications

### #64: linked commentary ordering

`ksav/app/src/linked.ts` is a pure, dependency-light module in the `deferred.ts` mould (text in, text/report out; no DOM/settings/compile).

- **Reference order of the base text.** `baseOrder(base)` reads `#עוגן("title")` anchors and headings in source position into an ordered, unique rank table (`#כותרת` titles are matched on their plain words, via `plaintext.ts`). `explicitOrder(titles)` supplies the same table outright — the explicit half of auto/explicit.
- **The ordering key is a title that is *set*, not a header that happens to be there.** Per-unit precedence is: a title from the `linkers` array (what the future UI sets on a unit), then an invisible `#עוגן` anchor, then the unit's own heading. So a unit keyed to “where Rashi and the Tosafot differ” — no matching header anywhere — is orderable, and a set title overrides a misleading heading. A transferred heading is never a key source (see #68).
- **Units.** A unit opens at a top-level `#עוגן` or at a heading no deeper than the unit level (default: shallowest heading in the commentary, or `options.level`). Whitespace between units is not part of either unit and stays in its slot, so a no-op sort returns the text byte for byte and `sortBodies`' whitespace/idempotence properties carry over. A commentary with no anchor/own heading at all falls back to blank-line paragraphs as units — that is the shape a commentary keyed only by externally set titles takes.
- **Scoped, stable, honest about the unknown.** `scope: {from,to}` sorts only whole units inside the range; ties keep written order; a unit whose key matches no base reference is reported in `unlinked` and left exactly in place as a barrier, with each resolved run sorted independently. `moved` counts changed slots.
- **Footnote-interweave toggle (the clarification).** `notePlan(base, sorted, { interweave: "reserve" | "append", channel })` returns the note flow as data, because the two answers are two documents:
  - `reserve` — the commentary's notes get their own reserved channel at the page foot, declared as `#ערוץ("<channel>", מקור: "הערה", מיקום: "רגל")`, hanging off the base's foot sequence;
  - `append` — the same channel declared at the end (`מיקום: "סוף"`).
  In **both**, the base text's own notes keep the numbers they had in the base text alone. I deliberately did *not* implement the alternative of reserving numbers inside the base's own series, because that is exactly the alternative the clarification says renumbers notes the writer has already seen numbered. A commentary note whose unit sits on a base reference inside a base note is recorded with `under: <base note index>`.

### #68: transferring source headings

`transferHeadings(sortedCommentary, base, options)`:

- At each sorted unit boundary, the base heading path active at that unit's reference is copied in — filtered by `levels` (e.g. only level 1), narrowed by `scope` (base source offsets), and shifted by `shift` (clamped 1..9). Only the part of the path that changed since the previous unit is emitted; an identical writer's own heading at the boundary is not duplicated.
- The copy is **V1, easy regenerate, not live sync**: every copy is preceded by the machine comment line `// ksav:from-source`; a second call strips the previous copies (marker line, heading call and its newline, exact) before computing the current draft. Regenerate is idempotent and leaves the previous text byte-identical when nothing changed.
- **The transferred heading is never promoted to a title.** The marker makes `sortCommentary`/`parseUnits` treat the copied heading as generated: it supplies no automatic key, and a commentary whose only boundaries are transferred headings uses its paragraph units instead. So a second sort cannot read an injected heading as the anchor and re-order against it (tested both with hidden anchors and with externally set titles).
- Headings are written in the commentary's language (detected from its own commands, or `options.lang`), at levels 1–6 as `#כותרתN`/`#hN` and 7–9 in the generic form; an unshifted copy is the base heading call verbatim (preserving `#סימן`'s fixed level and any opts); a shifted copy is rebuilt from the base title markup through `spans.ts`'s `SPELLING` table.

## UI needed (for the one design pass; not built here)

All of this is one new editor action/panel over the pure functions above; no engine or prelude change is needed.

1. **Linked commentary panel / command**, opened on the commentary document:
   - choose the **base text** (another open document or a library/shelf document);
   - show the **units** read from the commentary (heading or anchor opening each, first words), with each unit's **ordering title** as an editable field — the `linkers` array — including units whose title is set but not displayed; a title can fall back to the unit's anchor/heading;
   - link to a **preview**: the sorted result and a diff/report of moved units, plus the **unlinked** units list (with their keys and why they did not resolve); no silent reorder;
   - **scope** control (whole document / current section / selection → `scope.from/to`);
   - **level** selector for unit boundaries when the document has nested headings;
   - **footnote-interweave toggle** (`reserve` at page foot vs `append` at end) and a channel-name field; show the declaration line the choice writes and state plainly that base note numbers do not change;
   - apply as an undoable edit, with the report count.
2. **Transfer headings** controls (companion action, on the sorted commentary):
   - base text (shared with the panel above), **levels** checkboxes/multi-select, **scope** (base range), **level shift** (number, clamped), preview of headings that will be inserted;
   - **Regenerate** re-runs from the current text (strips the previous `// ksav:from-source` draft); show that it is a one-time copy, not live sync;
   - the generated headings are ordinary `#כותרת` nodes in the document, so they need no new chrome — but the UI should explain the `// ksav:from-source` marker and that a later sort will not read those headings as titles.
3. **Localization/tests for the UI later**: all labels/status messages in `i18n-he.ts`/`i18n-en.ts`; a browser/UAT journey for sort → preview → apply, unlinked barrier, reserve/append, and transfer/regenerate; the pure module tests are already in `app/test/linked.test.mjs`.

## Left / notes

- The editor command/panel, preview and document plumbing are not built here by the task's "no user interface changes" rule.
- `notePlan` is a data plan (series, numbers, placement, `under`, channel declaration lines); rewriting individual note commands in a merged source document to route them into that channel is left to the renderer/merge layer the UI pass designs. It does not touch the base text's notes by construction.
- Base references inside deferred `#גוף_הערה` bodies are found by the scan, but their rank uses their source position in the definition block (the usual end-of-file layout), not the marker's position. Inline footnotes (the case in the clarification and tests) are exact; mapping deferred definitions back to their marker offsets is a small follow-up if deferred footnotes are to be ordered against.
- No metered tools, no subagents, no web, no push/gh were used.
