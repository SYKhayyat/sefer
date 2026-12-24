# Dream task C — can a writer guess it

Read-only survey of `~/.cache/ksav-crew/w-kmerge/ksav` (code) and
`~/ksav` (spec, decisions). Nothing was run or built; every claim below
is read off the source and names the file and line.

## What already works and should be kept

- **One authority per fact, generated or fenced.** The Typst prelude is the
  authority; `engine/facts.gen.json` and `app/src/engine.gen.ts` are generated
  from it; note rules are generated from the prelude into
  `assets/note-rules.json` (`engine/src/noteindex.rs:39-67`); style knob sets are
  compared with the prelude by tests (`app/src/styles.ts:512-533`). A new
  command's Hebrew/English pair never has to be typed twice.
- **Containers are measured, not listed.** `engine/src/containers.rs` probes
  Typst for each prelude binding, so "is this a container" is a fact about the
  command's definition (containers.rs:1-28, 120-136).
- **Three-layer styling with an escape hatch.** Global default, per-element
  override, and `כפה` to make the default win everything back, all through one
  merge (`engine/typst/ksav.typ:534-577`, plus shared note-style layer at
  611-664). This is the model the rest of the product should copy.
- **Notes are one idea, not eighteen.** Every note is a destination argument on
  a note command, so moving a note is one word; deferred notes are the same note
  with its prose elsewhere (`app/src/notes.ts:830-899`,
  `app/src/note-commands.ts:93-120`). The note index is computed with depth, and
  the pane reads the marker off the printed page (`engine/src/notemarks.rs`,
  `app/src/notes.ts:129-160`).
- **Views in boxes are a registry, not a switch statement.** Parts, modes, link
  modes and layers are registered, and an impossible combination is refused with
  a sentence (`app/src/views.ts:26-118, 220-278`). That is the right shape for
  extensibility.
- **Other engines declare their gaps.** `engine/src/model/capability.rs` is one
  table of native/approximate/refused per engine, and the preview marks gaps
  where they occur (`engine/src/wire.rs:339-344`).

## The rules a writer would expect

- **R1. Nesting is universal.** What I can do to a note I can do to a note on a note; what I can do in a list I can do in a list in a note.
- **R2. Boxes are interchangeable.** Any container that holds prose accepts the same inserts and offers the same operations; legality depends on the container, not on the command's spelling.
- **R3. Scope is explicit.** A setting on one element changes that element; on the kind changes the kind; on the document changes the document; and I can see which one I am editing.
- **R4. What I see is what prints.** Preview, printed page and exports agree, and anything that differs is marked where it differs.
- **R5. One thing in the document, one visible handle.** Every construct has a handle that acts on it, and every control acts on the construct it names.
- **R6. Moving a thing preserves it.** Changing where a note lives, or which container it sits in, keeps the arguments, nesting and tier I already set.

## Where Ksav breaks them, ranked by how often a sefer writer hits it

### 1. Only four structures have operations; every other box has no handle (R2, R5)

`Structure` is a closed union of four names — `"list" | "table" | "heading" |
"note"` (`app/src/structure.ts:69`) — and the engine's `structure` service
returns only list, table, note, with section as a fallback
(`engine/src/edits.rs:1983-2008`). Everything else that holds prose — `#תיבה`,
`#ציטוט`, `#אזהרה`, `#הצלחה`, `#מסגרת`, `#טורים_בלוק`, `#מדור_*`, `#ברך` — has
no context, no move/delete/unwrap/duplicate, and no ribbon. Tag-click selection
lets me grab its brackets (`app/src/tagselect.ts:1-20`) but that is a
selection, not an operation.

This is also the main extensibility cost: adding a box kind today means editing
the `Role` enum (`engine/src/docnodes.rs:44-58`), `structure_request`
(edits.rs:1983-2008), the app's `Structure` union, and a new action group in
`STRUCTURE_ACTIONS` (`structure.ts:327, 588, 892, 1021, 1033`). A new kind needs
new machinery, which is exactly what the owner asked us to stop.

### 2. Page-break legality is blind to English container names (R2, R4)

`legal_at` decides whether a page-level command is inside a container by testing
the raw node name against `facts.containers` (`engine/src/edits.rs:3149-3157`).
That list is Hebrew-only because the generator scans only Hebrew `#let` names
(`engine/src/containers.rs:43-52`; `engine/facts.gen.json` `containers`).
`docnodes::canonical_name` does not map note names at all
(`engine/src/docnodes.rs:95-127`). So in an English document a page break inside
`#fnote[…]` or `#blockquote[…]` is offered rather than greyed, and the compile
fails or blanks the preview — the failure `containers.rs:20-28` was written to
prevent, surviving through a language hole.

### 3. Moving an inline note silently drops what I set on it (R6)

`retargetNote` for a deferred note rewrites only the destination argument and
keeps the marker's layout command and every other argument
(`app/src/notes.ts:889-895`, via `retargetRef`). For an inline note it takes the
body and writes a fresh `pickLine`, which emits only `#הערה` and the destination
argument (`app/src/notes.ts:897`, `app/src/channels.ts:933-937`). The note's tier
command (`#הערה_ב`, `#מדור_א`), `גודל`, `ציטוט`, `שם`, `מזהה` and every other
named argument are gone when the note moves. Two spellings of the same note
behave differently under the same gesture.

### 4. The Styles panel sees only the first settings call and misses the deep tiers (R3, R5)

The prelude deliberately allows several `#הגדרות_*` calls at different points,
each reaching the notes below it and not above (`ksav.typ:644-664`).
`findStyleCall` returns the first matching call in the document and nothing
else (`app/src/styles.ts:322-336`), and a new call is prepended at the top
(`styles.ts:374-378`). A later chapter's settings are invisible to the panel,
and a panel edit changes the early call — the writer sees the wrong scope.

Separately, the per-element instance table lists only `מדור_א`…`מדור_ה` under
`tiers` though the prelude defines all seven and they take the same `..opts`
(`app/src/styles.ts:444`; `ksav.typ:5396-5402`). In `#מדור_ו`/`#מדור_ז` the
"This element" option is greyed with "no element here" even though one is under
the caret (`app/src/stylespanel.ts:161-176`), and any already-scoped write falls
back to the kind's global default (`stylespanel.ts:136-141`).

### 5. The live preview is always Typst; the printed page may be LaTeX or ConTeXt (R4)

`compile_request` always goes through the Typst layout (`engine/src/wire.rs:272-344`)
while the document's `engine` is honoured only by `/build`
(`app/src/compile.ts:647-660`). Gap marks do warn at the line (`wire.rs:339-344`),
so this is mitigated, but the writer is still looking at a rendering their
chosen engine will not produce; the `printed` box is a second view they must open.

### 6. Included chapters appear on the page but not in the outline or notes pane (R5)

`includedParts` resolves `#כלול` documents for compile and export
(`app/src/compile.ts:537-566`), but `renderOutline` asks the engine's `outline`
for the current document text only (`app/src/rowlists.ts:327-338`), and the
notes pane reads `notesIn(docText)` for the current document. A sefer split into
chapters loses the single list of its headings and notes.

### 7. Deep levels exist in the document but not in the editor (R1)

The engine accepts any heading level (`engine/src/docnodes.rs:215-233, 297-306`), and
`DESIGN.md` advertises `#כותרת(רמה: 1000)`, but the editor caps at 9
(`app/src/spans.ts:494`, `engine/src/docmodel.rs:333`). Note tier insertion caps
at the seven named tiers (`app/src/notes.ts:192-195`), so an eighth-level note is
written as tier ז like its parent. Both are rare in practice and cheap to fix by
either widening the model or refusing the extra level honestly.

### 8. Cross-engine coverage is narrow and only partly reported (R2, R4)

`ksav.sty` declares 28 commands with `\ksavdefine`
(`engine/src/model/ksav.sty`, e.g. 688-720); any other registry command is refused by
the capability table for LaTeX/ConTeXt
(`engine/src/model/capability.rs:218-230`). The report is honest and per line,
but a writer who switches engine near the end of a project will meet a wall.

## Document ↔ UI correspondence

**Has a handle:** headings (outline pane plus heading ribbon), lists and tables (context ribbon), every note family including deferred notes (notes pane, jump, right-click, destination menu), mark classes (marks pane plus Styles panel), assets, custom styles, page setup.

**Has no handle except its brackets in the source:** all non-list/table/heading/note containers (item 1 above); additional `#הגדרות_*` calls after the first (item 4); included chapters (item 6); `#אזור`/`#ערוץ`/`#הצג_אזור` declarations beyond what the destination rows read; page/section break calls after insertion.

**Reverse:** no control was found that writes a command the document cannot interpret; the notable asymmetry is the opposite one — the palette deliberately stops at note tier ג while the prelude and toolbar go to ז (`app/src/note-commands.ts:35-40`).

## The one idea to build from

Every fact that is currently a hand-written list — the structural roles, the
per-instance style names, the note-body commands, the collector rules, the
capability features — should be **one kind record per command**, generated from
the prelude alongside `facts.gen.json`. A new kind then fills one record (body
shape, container?, structural operations, style knobs, note/collector role) and
every surface — ribbon, structure service, notes index, styles panel, apparatus
lint, capability report — reads it. The infrastructure for this already exists
(`facts.rs` serialises four tables; the generator already copies pairs and note
rules); the remaining lists are the ones that broke in items 1, 2, 4 and 7.

## Path of small steps, each useful alone

1. **Fix the container check for both spellings.** In `legal_at`, resolve the
   enclosing node's name through the command pairing before comparing with
   `facts.containers`, and map note/blockquote aliases in one table. Add one
   English fixture beside the Hebrew ones. (Item 2; one function, one test.)
2. **Make note retargeting preserve arguments everywhere.** Have the inline path
   reuse the deferred path's argument rewriting: keep the original command family
   and named arguments, replace only the destination arguments. A test that
   retargets a tier note and an argument-bearing note and asserts the arguments
   survive. (Item 3.)
3. **Make the Styles panel multi-call aware.** List every settings call of a
   kind, let the writer pick one (default nearest above the caret), and edit that
   one rather than the first in the file. (Item 4a.)
4. **Generate the instance-command table from the prelude** (all seven tier names,
   all heading forms) and make the existing fence two-sided instead of subset.
   (Item 4b; removes a whole class of "greyed with a false reason".)
5. **Give every container one generic structural context.** Add a fallback
   "container" structure computed from the measured container list, with four
   generic actions — unwrap, delete, duplicate, select — reusing
   `commandedit`'s existing unwrap-range work. Do not wait for per-kind
   operations. (Item 1; makes every box reachable the day it exists.)
6. **Propose the kind record, starting with the three facts that already diverge:**
   structural role set, instance-command set, and note/collector rule. Move each
   out of TypeScript into the generated facts, one at a time, keeping the current
   tests as the oracle. (Items 1, 4, 7.)
7. **Merge included chapters into the outline/notes answers.** Have the outline
   and note-index services accept the same resolved parts the compiler already
   builds, tagged with their file, as search already does. (Item 6.)
8. **Label the preview with the engine that produced it** when the document's
   engine is not Typst, so "draft" and "printed" cannot be mistaken for one
   another even before item 5 of the breaks is addressed. (Item 5.)
9. **Unify the deep-level bounds in one fact** (a maximum heading level and note
   tier that the prelude, model and editor all read), instead of 9 in three
   places and 7 in two. (Item 7.)

Shortcuts taken that would be costly to reverse: none.
