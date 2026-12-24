# kexport2 report

Branch: `work/kexport2` in `~/.cache/ksav-crew/w-kexport2`.
Two commits, one per failure family.

## 1. PDF · an orphan sidenote printed two markers

**Cause.** In the prelude (`ksav/engine/typst/ksav.typ`, `_sn_note`), a
sidenote outside a side column falls back to a real Typst footnote. The
sidenote's own running-text marker (`_mk_render(... _sn_mark_of ...)`) was
emitted *before* the `_sn_has_column` check, so the fallback line carried both
the sidenote series' marker (`א`) and the footnote series' marker (`1`).

**Verdict.** The engine was wrong; the UAT check is right. A note has one
marker, whichever apparatus prints it.

**Fix.** The running-text marker is now emitted only when a side column exists.
The fallback path emits only the footnote, as the comment beside it already
claimed. The cross-reference (`שם`) bookkeeping is unchanged.

**Test added.** `ksav/engine/tests/apparatus.rs`,
`an_orphan_sidenote_prints_one_marker`: lays out
`טקסט#הערת_גיליון[הערת גיליון] ועוד.` and asserts the `ועוד` line does not
carry both `א` and `1`.

**Commit.** `b5caf994 fix(notes): an orphan sidenote prints one marker, not two`

## 2. Markdown · an included part was dropped

**Cause.** The engine's `/format` text writers (`docformat.rs`) rendered the
request's `text` directly and never read `parts` or ran `include::expand`.
The app's `inDialect` also called `backend.format(text, from, to)` without the
document's included parts. So `#כלול("chapter")` reached the walk as the literal
command and the chapter never arrived.

**Verdict.** App and engine were wrong; the UAT check is right. The other
export paths (PDF/HTML/compile, docx, odt, epub) already go through
`read_document` and expand includes; only the text writers and their app caller
were missing it.

**Fix.**
- `ksav/engine/src/include.rs`: `from_request` now reads both the app's
  `[{name, body}]` array and a plain `{name: body}` object map.
- `ksav/engine/src/docformat.rs`: `format_request` expands includes before
  rendering markdown, org and plain/plaintext, and carries expansion problems
  back in `warnings`.
- `ksav/app/src/exports.ts`: `inDialect` now sends `includedParts(text)` as
  `parts` on the format request.
- `ksav/app/src/transports.ts` and `ksav/app/src/api.ts`: the format option
  type carries `parts`.

**Tests added/updated.**
- `ksav/engine/src/docformat.rs`,
  `an_included_part_is_expanded_in_every_text_export`: checks markdown, org
  and plaintext with the object map shape, plus markdown with the app's array
  shape.
- `ksav/app/test/exports.test.mjs`: the text-export test now asserts the
  format call carries `parts` (an array).

**Commit.** `f17253c6 fix(export): the text writers expand included parts`

## Verification

- `./node_modules/.bin/tsc --noEmit` in `ksav/app`: passed (exit 0).
- Rust was **not** compiled or tested: the task explicitly forbids running
  `cargo`. The two Rust tests above are written but need `cargo test` on the
  engine to compile/run them.
- The UAT script was not re-run here because it points at the prebuilt release
  engine (`~/.cache/ksav-crew/uat-bin/ksav`), not this source tree.

## UI questions / controls

No new controls were added. No UI questions arose from these fixes.
No screenshots were taken; no push or network tools were used.
