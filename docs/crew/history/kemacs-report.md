# kemacs report

Worktree: `~/.cache/ksav-crew/w-kemacs`, branch `work/kemacs`.
Commit: `04f5fbfb fix(emacs): insert through insertedit, count columns and offsets as the engine does`

## What the engine's service table showed

Every one of the 47 services in `engine/src/services.rs` is present in the
generated elisp registry and has at least one `ksav-call`/`ksav-ask` door; no
service was missing. The defects were in how existing doors used the engine:

1. **Insertion was still an elisp copy of the engine's rule.**
   `ksav-write.el`'s `ksav-insert-template` handled the `|` marker itself, and
   `ksav-insert-command` went through it without asking `insertedit`.
   `ksav-insert-snippet` did call `insertedit`, but treated its `result.kind =
   "edit"` answer (a snippet to splice) as a whole-document `text`/`caret`
   edit, so it replaced the buffer with the snippet; it also dropped
   `result.kind = "rewrite"` and did not send the region (`to`, `selText`) or
   `whenSilent`.

   Both commands now go through one helper, `ksav-doc--insert-plan`, which
   asks the engine's `insertedit plan` and applies the engine's four answers:
   `edit` as a splice at the caret/region with the returned cursor, `rewrite`
   as the whole new document, `refuse` as the engine's own sentence, and
   `note` as its marker (see UI needed below). `ksav-insert-template` stays as
   the public name checked by `app/test/emacs.test.mjs`, but no longer reads
   the `|` convention itself.

2. **Character column vs display column.**
   `ksav-reveal` and `ksav-places` sent `(1+ (current-column))` as the line's
   column. The engine's `jump`/`reveal`/`places` columns are 1-based
   **character** columns (`jump.rs` counts `chars().count()`), while
   `current-column` is display width: a Hebrew point (nikud) counts as zero
   columns and a tab counts as several. Both now send
   `ksav-preview--character-column`, computed from buffer positions.

3. **`:false` encoded as a keyword in `validity`.**
   `ksav-validity` passed the wrapped document's `config` alist straight to
   `json-encode`, bypassing `ksav--for-json-encode`. A `two_sided: false`
   field therefore reached the engine as the keyword string rather than JSON
   false. Config fields now go through the same conversion as `ksav-request`.

## UTF-16 audit

`ksav-doc--offset` and `ksav--utf16-positions` were checked against Hebrew,
combining nikud and astral characters. They are correct for both directions
(astral characters count as two UTF-16 units, a mid-surrogate offset maps to
the preceding character boundary). All the new `ksav-doc.el` commands already
go through them; `ksav-notes` also convert its offsets. The only offset misuse
found was the display-column one fixed above.

## Tests

Added to `ksav/editors/emacs/ksav-tests.el`:

- `ksav-insert-template-leaves-point-in-the-hole` (updated to assert the
  `insertedit` request is what decides the caret)
- `ksav-insert-template-with-no-marker-lands-at-the-end`
- `ksav-insert-sends-utf16-offsets-with-hebrew-nikud-and-astral`
- `ksav-insert-snippet-applies-a-rewrite-answer-whole`
- `ksav-insert-snippet-does-not-apply-a-refusal`
- `ksav-doc-offsets-cross-between-buffer-and-utf16`
- `ksav-preview-sends-a-character-column-not-a-display-column`
- `ksav-validity-sends-a-json-false-as-false`

Ran in batch Emacs, selecting exactly those eight offline ERT tests:
all 8 passed. The full ERT suite and the live-engine half were **not** run
(writing-only task; no engine build), and no cargo/npm/tsc command was run.
The node-side `app/test/emacs.test.mjs` check that `ksav-insert-template`
remains is still satisfied; the package still passes its own load in batch.

## UI needed (no new buttons/screens were added)

- **Note chooser.** The engine's `insertedit plan` answer `kind: "note"`
  carries a `pick` that the browser's notes chooser turns into note layout
  scaffolding. Emacs has no such chooser, so `ksav-doc--insert-plan` reports
  that in the echo area and inserts the engine's `marker` text. A small
  destination/series chooser is needed to make note insertion complete in
  Emacs.
- **`ksav-scan` is documented in the README as `M-x ksav-scan` but the elisp
  function is not `interactive`.** Either make it an interactive command (it
  currently takes TEXT) or document it as a library call only.
