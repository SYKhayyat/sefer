Issues for this session, in order: 126 118 253 251 164. Full text of each:

# #126 [UAT 14] Source navigation should optionally skip Typst markup
## UAT reference
UAT.org item 14. In source mode, cursor movement should skip Typst syntax unless a mode/key explicitly asks to navigate markup.

## Evidence
The current source editor is CodeMirror over the complete markup document. `runtime.jumpTo()` and ordinary cursor movement operate on raw document offsets; the existing prose mode is a separate rendering/keymap choice and does not change source navigation semantics. No setting or navigation policy exists for skipping command names, argument lists, brackets, or other Typst scaffolding.

## Root cause
Markup visibility and cursor movement are coupled only through the current editor mode. There is no semantic navigation layer that distinguishes editable prose from Typst scaffolding.

## Sibling paths
Define behavior for arrow keys, word movement, Home/End, selection expansion, search hits, diagnostics, bracket/tag selection, Vim/Emacs modes, and mixed Hebrew/English runs before implementing one key handler.

## Acceptance
- A default source-navigation mode skips non-prose markup without making text unreachable.
- A modifier or explicit mode can navigate every raw character.
- Nested commands, notes, lists, tables, strings/comments, and mixed-direction text have deterministic movement and selection behavior.
- Prose mode, Vim, and Emacs are not regressed.

--- comment:
I have not touched the key handler, and I want to say why rather than leave the silence ambiguous: this issue's own scope list says to define the behaviour **before** implementing one key handler, and the verification that matters at the end — *does stopping here feel right?* — is the one thing I cannot do from here. So this comment is the definition, and the next session can implement against it with eyes on the window.

## The specification is now a dated record

`decisions/2026-11-17-source-navigation-spec.md`, indexed in `decisions/README.md`. It answers the sibling list in the issue rather than restating it:

- **The model.** Two surfaces already exist (prose view hides syntax behind replace decorations and reveals it under the caret; raw view shows everything). Item 14 needs a third notion — motion over *prose* — so the record adds one setting (`sourceMotions: "semantic" | "raw"`) and says the rule is about **what the caret steps over**, not about what is visible.
- **What moves**, as a runs table over the scan's own classifications: `#` and command names skipped always; argument parentheses and their commas skipped; **bodies are prose and stay reachable**; string literals and comments skipped as one unit; list scaffolding skipped; whitespace walked.
- **Two rules that make the ambiguous cases deterministic**: entering a body is allowed, entering a command name or its `(` skips the whole of it; and in a mixed run the boundary is the *direction* change — `bidi.ts`'s edges — not a character class, so `"עני" + "in"` is one word.
- **The sibling paths, each answered**: arrows, word motion, Home/End, selection expansion, search hits and diagnostics (unchanged — item 14 is movement and must not redecorate results), bracket/tag selection (not a motion), Vim and Emacs (they bind their own keys `Prec.highest` over everything and inherit the same stops from the boundary set), mixed direction.
- **What must not change**: `jumpTo`, the switcher, the outline and the notes pane jump by offset; prose view's reveal stays the source of truth; motion filters where the caret goes, never what an inserted character changes.

## The route, and the one not to take

The cheap-looking implementation is **atomic ranges on the hidden decorations** — standard CodeMirror, a few lines. The record says not to do it: the reveal mechanism exists precisely so a hidden command *can* be reached (that is why `proseReveal` exists at all, and why the cursor can currently traverse hidden text), so making the ranges atomic buys a regression of reveal and answers only the prose view — half the issue.

The route the record chooses is **a motion keymap over the scan's own runs**, in a compartment beside `structureCompartment`: forward/backward × word/boundary over `spans.scan`, raw escape built into the same keymap, each row of the runs table fenced as a unit assertion over the pure boundary function. That answers raw and prose alike because both ask the scan.

## What closes this

Three things, in order: the boundary function and its table fences; the keymap and the setting with its drawer row and both languages; and confirmation on your machine that the stops feel right — with the setting shipping as the default only after that. I have not flipped anything to default, and nothing in the app changed.

If you would rather have it implemented blind and corrected later, say so and I will take route B this way; the record is written so that is a smaller decision than it sounds.

--- comment:
**Implementation notes from the code.**

- **The span source already exists.** `ksav-lang.ts` exports `scan`, `splitArgs` and `Group`, which `proseMode` uses to know where `#command` names and brackets are. Skipping markup should consume that same scan and must not get a second tokenizer, or the two will drift and caret-skip will disagree with what prose mode hides.
- **There's a precedent, and it carries a trap.** `narrowing.ts:215` already uses `EditorView.atomicRanges` to keep the caret out of hidden regions. Reusing `atomicRanges` for markup is tempting, but CodeMirror's delete commands also treat atomic ranges as one unit. One Backspace after `]` would then delete the whole `#cmd[…]` scaffolding, and with it the argument the writer was correcting. Narrowing doesn't suffer this because its ranges are invisible and should never be edited. For markup, override the **motion** commands instead: wrap `cursorCharLeft/Right`, `cursorGroupLeft/Right` and their `select*` variants in a keymap that steps over markup spans from `scan`. Leave deletion alone.
- **Make it a compartment toggle** (`compartments.ts` exists), together with one explicit "navigate markup" key, as the issue asks. Respect the existing reveal rule: when the command under the caret is revealed (Alt / `revealAll`), motion should go *into* it. Otherwise the reveal shows markup you can't reach.
- **Test**: for a doc like `a #strong[bc] d`, walking right from 0 visits `a`, ` `, `b`, `c`, ` `, `d`, and Backspace after `c` deletes only `c`.

--- comment:
**Route B's boundary function landed — `4283990`.** The spec's pure half, fenced row by row. No keymap and no setting yet, because the spec says the felt behaviour is confirmed on your machine before this can ship as a default; this commit is the fact the keymap will consult.

## What it answers

`src/motion.ts` — `scaffoldUnits(scan)` and `nextStop(scan, pos, dir, "char" | "word")`, both derived from `spans.scan`'s runs, never from a new syntax walk. The rules table in the decision record is now thirty-two assertions over the real scanner.

Four of them exist because I had the mirror image of the issue's bug first:

- **Crossing an argument list skipped the body.** `#סימן("א", [דיני תפילה])` puts the body's `[` *inside* the argument list's span, so a jump to the closing parenthesis carried the caret past the doorway to the prose — the exact thing the rule forbids. A crossing now stops at the nearest inner boundary.
- **Scaffold intervals had to lose the prose inside them**, or the whole list around a body was one opaque unit.
- **Innermost wins.** A string sits inside an argument list; taking the first containing unit (document order, so the outer one) made motion over a quoted value jump to the parenthesis.
- **Standing on a near edge** returned the position it was given — a motion that could not move.

## What the fence asserts, per case

Symmetry (the stop to the right of a unit and to its left are each other's), and — the one that is UAT 14 itself — **no stop ever lands inside a scaffold unit**. Landing on either edge is legal; the middle of `#הדגשה` is the bug. Plus: no stop inside a string or a comment, the comma crossed rather than walked, prose still moving one character at a time in both languages, mixed Hebrew/English as one word (bidi's own rule), and the empty-document and scaffolding-only edges.

Word motion is deliberately narrow: the only boundaries are whitespace changes and scaffold edges. The visible consequence — from a word's end the caret stops *on* the space, and from the space on the next word's first character — is asserted, because it is what makes the motion reversible.

Mutation-tested: removing the clamp reddens the body-bracket assertion; taking the outermost unit reddens both string assertions.

## What is left on this issue

1. **The keymap**: `Ctrl+Left/Right` (word) and `Alt+Left/Right` (the raw escape) in a compartment beside `structureCompartment`, plus the `sourceMotions` setting — plumbing only, default left at **raw** so nothing changes under anybody's fingers until you have felt it.
2. **Your hands**: whether the stops feel right, which no test can answer and which is why the default is not flipped here.
3. The vim/Emacs `w`/`b`/`Alt+f`/`Alt+b` inheritance the spec describes — those modes bind over the top, so it is a matter of what they report, and worth doing *after* your judgement so there is only one round of feel-testing.

— B

--- comment:
**The keys landed too — `6cb2029`** (rebased onto the #188 waves). Route B is now complete in the code; what remains is your judgement, not mine.

## What a writer gets, and what they have to ask for

`Settings ▸ What the caret steps over`: **Every character, as it always has** (the shipped default) or **Skip the markup and stop at the words**. Both languages, with a note that says the raw behaviour is one key away.

That asymmetry is deliberate and is the one design decision here worth flagging: `"raw"` is the default, though the spec names `"semantic"` as the destination. The gap is a felt judgement — whether the stops land where a writer's fingers expect — which no test in this repository can make. Flipping the default is a one-line change once you have tried it, and doing it before you have would be spending the product's default on my guess.

With it on:

- `Ctrl+Left/Right` move word-over-word through the prose and **cross a whole `#command(…)` in one step**, with the text inside brackets still reachable.
- `Alt+Left/Right` are CodeMirror's own bidi-aware character motion — raw movement, one key away, which matters in Hebrew and matters more in mixed Hebrew/English.
- `Shift` extends over the *same* stops: one set of boundaries, not a second one for selections.
- A binding with nowhere to go **reports `false`** instead of eating the key. A keymap that answers `true` at the end of the document is indistinguishable from a broken arrow key, and this is the kind of bug that only shows up under somebody's fingers.
- Multi-caret and other selection shapes are handed on: this mode's contract is one caret in one line of prose.

## The fence, and what it does not prove

`sourcemotion.test.mjs` drives the real bindings over a two-method view stub and a real `EditorState`. Mutation-tested four ways: dropping the setting guard reddens *raw binds nothing*; a word→char swap reddens the prose word step — and **not** the scaffold assertions, which is how I found that the scaffold cases alone could not tell word motion from character motion, so the prose step was added; removing the hand-off reddens both ends of the document.

One assertion is a shape rather than a result, and it is the only one I would call weak: the Alt escape hatch is held to being `@codemirror/commands`' `cursorCharLeft`/`cursorCharRight`, because that command is bidi- and grapheme-aware through the live view (`moveByChar`) and a headless test cannot stand in for that. A hand-rolled `head ± 1` in this app is the one place Hebrew would be stepped over by code that did not know which way it runs, so "it is that command" is exactly the property worth pinning — but it does not prove the key *moves* anything.

## Still open on #126

1. **Your hands, five minutes**: turn it on, arrow around a document with `#הערה[…]`, `#סימן("א", [דיני תפילה])` and a list, and say whether the stops are right. That is the whole remaining question for the default.
2. **The vim/Emacs modes' `w`/`b`/`Alt+f`** — they bind over the top (`Prec.highest`), so whether they inherit these stops is a decision about what those modes report. Worth doing after (1), so there is one round of feel-testing rather than two.
3. #127's sibling question for this file: nothing here touches `brackets.ts`' structural selection, search hits or diagnostics, which all stay on raw offsets — asserted by not touching them, and by the gate.

— B


# #118 Prose-only view mode: footnotes in sidebar, no source visible
## Feature Request

Add a **prose-only view mode** where:
- The editor shows only rendered prose (like Word/Google Docs)
- No Typst markup visible anywhere (, , etc.)
- Footnotes live in a **sidebar** — click marker  in text → sidebar shows note body for editing
- Toolbar + command palette are the only way to insert formatting/structure
- No preview pane needed (the editor *is* the view)

## Rationale

Current state:
- Prose mode hides markup but still shows preview pane
- Footnote editing requires dialog or preview interaction
- Source view always accessible via  chip

Desired state:
- One pane: continuous prose, RTL-aware, no page breaks
- Sidebar: footnote list + editor (like Obsidian/Google Docs pageless)
- Background Typst compiles only for: page geometry (export), diagnostics, footnote numbering
- Export/Print still uses real Typst pagination

## Scope

**In scope:**
- New view mode toggle (toolbar / View menu / ?)
- Sidebar component for footnotes (list + inline edit)
- Footnote markers in prose text (superscript, click→focus sidebar)
- Toolbar/commands unchanged — they already insert Typst commands

**Out of scope (explicitly):**
- Removing source mode or preview pane — they stay for power users
- Changing the file format or command layer
- Side-column commentary apparatus (that needs pagination)
- Forcing this on anyone — it's an *alternative* view

## Technical notes

-  already locates commands in source — reuse for marker↔sidebar mapping
- Background compile service exists; just don't render SVG to preview, extract page breaks/footnote positions instead
- Footnote data model:  commands in source → sidebar reads/writes same commands
- Prose mode rendering already exists; strip the  reveal and  chip in this mode

## Prior art

- Obsidian: footnotes in sidebar, render at bottom on export
- Google Docs pageless: footnote drawer
- Scrivener: inspector pane for footnotes
- Word: View → Footnotes pane

---

**Label suggestion:** , , , 

--- comment:
**This is the first, Typst-only slice of #184's "structured editor" (notes in side boxes).** Build it as that slice so it isn't later rebuilt. The pieces it needs mostly exist:

- **The note model is there.** `notes.ts` exports `notesIn(doc) -> NoteSpan[]`, `noteAt(doc, pos)`, `noteDepthAt` and `tieredNoteAt`. A sidebar is a view over `notesIn` that edits the note body's range in the *same* CodeMirror doc, via a second `EditorView` over a sub-range, or by dispatching changes into the main state. It shouldn't be a separate store, so undo, history and save all stay single.
- **The editor surface is there.** `proseMode` (in `ksav-lang.ts`) already hides the command syntax. "Prose-only" means proseMode with no reveal (no Alt / `revealAll`), with note bodies collapsed to their markers by a replace decoration, plus caret motion that skips markup. That last part is #126. Do #126's motion layer first, because without it the caret walks into hidden scaffolding.
- **The risk is nested notes** (`noteDepthAt` > 1): a sidebar for a note inside a note. Decide that before the UI. The cheap answer is that the sidebar shows the outermost note and the nested note's marker opens a second level.

--- comment:
**Claimed (Claude, branch `frontends`).** Implementing FRONTENDS.md (§5 steps 1–10), which absorbs this issue: views (scope × mode) in boxes, links, layers. The PRs land in groups: 1–3, 4–5, 6–7, 8–9, 10.

# #253 ksav-lang: the reveal-on-touch machinery is dead now that prose is writer-only
Step 9b (frontends) deleted prose mode as a global toggle: \`proseMode\` is installed only in a writer box, always together with \`writerFacet.of(true)\` (\`compartments.ts\` \`proseOrRaw\`).

In \`ksav-lang.ts\` \`proseDecorations\`, \`touchedAt\` returns \`false\` without recording anything whenever \`writerFacet\` is set, so in every state that has \`proseMode\` at all:

- \`touch\` is always empty;
- \`stale\` is never meaningfully set, since no cursor move can reveal or hide anything;
- \`proseReveal\` (the deferred recompute plugin and \`drawProseReveal\` effect) never has work to do;
- the \`writer\` branches inside the drawing are always taken, and the non-writer branches are unreachable.

**Proposed:** collapse it. Drop \`touch\`/\`stale\`/\`proseReveal\`/\`drawProseReveal\`, make \`proseDecorations\` recompute only on document changes, and remove \`writerFacet\` if nothing else reads it (\`proseOrRaw\` would shrink to \`[proseMode, writerAtomic, writerKeys]\`). The tests in \`prose.test.mjs\` that check what a caret reveals need to go or be restated as \"nothing is revealed\".

Found while doing step 9b; left out of it to keep that commit about the toggle.

--- comment:
Checked 2026-12-22: part of this premise has changed. The #479 fix (keep a hand-typed note open while typing in it) now records spans in `touch` in the writer and relies on the `stale` / deferred-redraw path, so that machinery is live. What is still dead in the app is the non-writer branch (`touchedAt` when `writerFacet` is off), which only the tests reach.

# #251 Layers: make bindings.ts and the ribbon placements contributions to layers
FRONTENDS.md §1 (Q8) says \`bindings.ts\` (\`DEFAULT_KEYS\`) and the ribbon placements (\`placement.ts\`) \"become contributions to layers, not global tables\".

Step 8 (commit e766180 on \`frontends-step5\`) resolves every command, key and \`[data-action]\` control through the focused box's layers (\`boxlayers.ts\`). The shipped key table and ribbon placements are still global tables, though: layers sit *on top of* them, not *as* them. So:

- \`DEFAULT_KEYS\` and user rebinds are not a \`global\`-level layer, so \`views.layers()\` does not show them;
- a layer cannot *add* a ribbon button, only hide or remap an existing one;
- \`tools/card.mjs\`, the keys drawer and help read \`DEFAULT_KEYS\` directly, so a box's layer keys never show in them.

**Done when:** the shipped keys and placements are registered through \`views.registerLayer\` (or a placement equivalent), and the key hints, keys drawer, help and card read the focused box's resolution.

🤖 Generated with [Claude Code](https://claude.com/claude-code)


# #164 the e.code/e.key split between the window resolver and CodeMirror is decided by record only
Ledger entry 7 (decisions/2026-10-22-accepted-debts.md), from the audit's #148.

**What is settled:** which keyboard events the window-level resolver answers and which CodeMirror answers. The boundary is stated at the derivation site: character-key bindings resolve inside the editor and not outside it.

**What is open:** nothing behavioural. The decision lives in a comment and the ledger rather than in a table both sides read. It becomes work only if a binding table entry ever needs a character key outside the editor — at which point the split needs a mechanism, not a record.

**Pay condition:** a binding table entry actually needs a character key outside the editor.

--- comment:
## The recorded asymmetry is narrower than the comment says, and the mechanism is one handler

Reading `eventToKey` / `codeToKey` (`main.ts:520–575`) next to how CodeMirror 6 resolves keymaps:

- **For modified letter chords, the two sides already agree.** CM's `runHandlers` (in `@codemirror/view` keymap) first tries `e.key`. When that fails on a modified, non-ASCII character press, it retries with the **US base name from `event.keyCode`** (the `w3c-keyname` `base` table). So `Mod-b` on a Hebrew layout reaches CM's `Mod-b`, just as `e.code === "KeyB"` does in the window resolver. Please verify against the installed version; I couldn't run it here (no `node_modules` in my checkout).
- **They really disagree only on** (a) unmodified or Shift-only character keys, and (b) shifted punctuation. In (b), `codeToKey` gives `Shift-/` from `Slash`, while CM sees `?` (or `Shift-?`). So the hazard isn't "any character key". It's "a binding whose chord has no Mod/Alt, or is Shift+punctuation". That's a rule a test can check: assert that no `DEFAULT_KEYS` entry in `bindings.ts` is bare or Shift+punctuation unless it's marked editor-only. That turns the comment into a fence today, at no cost.

**The mechanism, if the pay condition ever arrives (or now, under tech debt first):** stop asking CM to resolve the *binding table* at all. Install the table's handler inside the editor as a highest-precedence `EditorView.domEventHandlers({ keydown })`, calling the same `eventToKey(e)` the window uses. Leave CM's own keymaps for CM-internal commands only (cursor motion, history). Then one function decides what every press *is*, on every layout, and this ledger entry is deleted rather than kept. The change is local: one handler in `editorstate.ts`, and the bindings table moves out of `keymap.of(...)`.

