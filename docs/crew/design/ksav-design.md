# Ksav as an Emacs: design, alternatives, attacks, questions

Rolling document. Started 2026-12-23. Version 2.

Readers: the owner, then Opus (§11 is written for Opus).
Sources: dreamA/B/C-report.md in this folder, `decisions/2026-11-23-frontends-are-views-in-boxes.md`,
and the code on work/kmerge. Nothing proposed here was built or run.

Contents: 1 the bar · 2 today · 3 the diagnosis · 4 shared vocabulary · 5 alternatives, each
attacked · 6 comparison · 7 recommendation, then attacked · 8 cross-cutting problems ·
9 path · 10 questions for the owner · 11 for Opus · appendix: draft 1.

---

## 1. The bar: what "Emacs, not Notepad" means

Not "many features". Six properties, each testable.

| # | Property | Test |
|---|----------|------|
| E1 | **Few primitives that compose.** | A feature is describable as a combination of existing nouns and verbs. If it needs a new noun, that is a design event. |
| E2 | **No private door.** Built-ins use the same interface as a writer's additions. | Delete a built-in (say margin notes) and re-add it from outside the core. |
| E3 | **Everything describes itself.** | Point at anything on the page or screen: what is it, why does it look like that, what can I do, which key. |
| E4 | **Every action is a named command.** | Anything clickable can be bound, put on the ribbon, recorded in a macro. |
| E5 | **The user's changes are data they own**, layered, removable, portable. | Turning a layer off restores exactly the behaviour without it. |
| E6 | **No arbitrary limits.** | Depth, count, nesting of views: none of ours. A typesetter's limit is named where it bites. |

Emacs's own failures, to **not** copy: undiscoverable until you already know; global mutable
state where load order decides; advice stacked on advice; a user's init file that breaks on
upgrade; a shared file that runs code.

E2 is the hard one and the one that separates an editor from a program with a settings dialog.

---

## 2. What exists today (read from the code)

**Better than one would expect. Keep these.**
- **Views.** `scope × mode × link` boxes. `views.ts` has `registerPart/Mode/LinkMode/Layer`, each
  returning an unregister, refusing duplicate ids. Layers: global < mode < scope < box. The
  decision file says "The model is Emacs" and "Later: a scripting layer for user code on the
  same API".
- **A document model** (`engine/src/model`): flows, blocks, inlines, notes with their own flows,
  calls carrying *what was asked*; three engines decide what it means. `Command::Own` already
  lets a document bring its own command.
- **A command registry** (171 commands, he/en, category, bilingual description, snippet).
- **Capability facts**: what each engine cannot do, as data (212 command_support entries).
- **One ribbon placement list**, macros that register as actions, unknown markup kept verbatim.

**Where it is not an Emacs.**
- Settings: **50 `#let הגדרות_*` doors** (nine of them are heading levels 1–9) over
  **39 `state()` cells**, each with its own merge rules.
- A writer's definitions live in **three homes**: calls in the document; app settings (macros,
  keys, layouts, snippets); a `#let` text blob prepended at compile, taken from the file or
  else from your settings (`commands.ts:62`, `docs.ts:1075`).
- Structure operations know four things: list, table, heading, note. Everything else that holds
  text can be inserted but not reliably unwrapped, moved or duplicated.
- App hooks are one-off `onX` functions per module. No general "when X happens".
- A new thing touches ~19 files (dream A).
- Two limits that fail badly: heading ramp stops at 9 (tier names at 7 then `הערה_8`), and the
  note-channel chain walk stops at 16 (`_ch_walk_max`) **silently**.

---

## 3. Diagnosis: one idea, implemented many times

The cohesion problem is not missing features. Four ideas each exist in several private forms.

**"Which things?"** — answered separately by: a view's `Scope`; a settings door (by command
name); a note channel (name, region, source chain); table of contents and index collection;
search; the structure operations (by hand-kept names); export options; the page-break legality
check (66 container names, none in English).

**"What is it like?"** — 50 doors, `כפה`, a shared note-style layer, positional reach, per-part
dictionaries, custom `עיצוב` styles, app theme, layers.

**"What can I do to it?"** — registry snippets, actions, structure ops, box commands, macros.

**"Who said so?"** — nothing answers this. No provenance anywhere.

An Emacs has one answer to each: buffers/text properties, variables with scopes, commands, and
`describe-*`. **The design job is to give Ksav one answer to each of the four.** Every
alternative below is a different way to do that. Judge them on that, not on feature lists.

---

## 4. Vocabulary shared by all alternatives

- **Node** — a piece of the document: a kind, arguments, zero or more bodies. Bodies hold nodes.
  Recursion is the model; depth is a measurement, never a type.
- **Kind** — what sort of node: names, shape (bodies, which hold prose), which arguments it
  takes, which family (note, heading, list, mark, block, collector, include).
- **Selector** — a question about nodes: "series footnotes, depth ≥ 2, within chapter 3".
  The view `Scope` `{doc, part, series, depth, under: all|caret|id, within}` is already 80% of one.
- **Rule** — selector → property values.
- **View** — selector × mode × link, in a box. Exists.
- **Command** — a named function on (selection or selector) → edits.
- **Provenance** — for any effective value: which rule, from where.

If only one idea from this document survives, I think it should be **the selector**: views,
styling, operations, search, collection ("print all sources at the end") and export all become
"do V to the things matching S".

---

## 5. Alternatives

### Alt 0 — No new architecture: fix, and add house rules

Fix the data bugs, generate the hand lists, add fences ("every kind has every op").

*Good:* cheap, safe, no file-format risk, a writer feels it next week.

**Attack.** It gets to "consistent program", never to E2. A writer's variant still gets no panel,
no box, no operations. Every family keeps its own notion of "which things". The cost of thing
number 30 stays ~19 files. **But** it is the honest control: any alternative must beat it by
enough to pay for itself.

### Alt A — Typst is the extension language ("the prelude is our elisp")

Kinds, rules and writer additions are Typst functions. The app learns what exists by reflecting:
each declaration emits `metadata(...)`, the app queries it and builds palette, panel, ribbon.

```typ
#kind("ביאור", family: note, like: "הערה_ב", place: צד, numbering: "א")
```

*Good:* one language, already embedded, already sandboxed. The file is self-describing and
compiles with stock Typst plus the prelude. Writers can do anything Typst can.

**Attack.**
1. LaTeX and ConTeXt cannot run it. A code-defined kind exists in one engine of three. This
   contradicts "each engine shows its unique strengths".
2. The app cannot *understand* a function. It can know a declared kind, not what arbitrary
   `#let` does — so no knobs, no safe unwrap, no scaffold hiding. Two classes of citizen, so E2
   fails exactly where it matters.
3. Reflection needs a successful compile. While the writer is mid-typing, the palette and panel
   go stale or vanish.
4. Typst has (as far as I know; check) no user-defined elements with `set`/`show`, which is why
   39 state cells exist. State + `context` must converge in a few layout passes; a general rule
   system built on it may not converge or may be slow.
5. Editor behaviour (commands, hooks, keys) is not expressible in Typst at all.

### Alt B — The model is the core; engines are printers

Kinds and rules are **declarative data** in the Rust model. The model parses the document,
resolves every rule itself, and hands each engine fully decided values. The app asks the model
everything.

*Good:* one brain. LaTeX/ConTeXt get the whole cascade for free. Provenance is trivial (the
resolver knows). Selectors are tree queries, no layout passes. Testable without compiling. Most
of the 39 state cells could go.

**Attack.**
1. **The file stops meaning anything by itself.** Today a `.typ` plus prelude renders. If rules
   are resolved in Rust, stock Typst renders it differently or not at all. Possibly fatal —
   see question Q1.
2. Some values are only known at layout ("the previous note on this page", page-dependent
   headers, balancing, ibid.). Those stay in the engines, so there are two resolvers, and the
   line between them is the new source of bugs.
3. It is a rewrite of the settled, tested 11,000-line prelude. Regression risk is huge; the
   pixel-level behaviour is in there and undocumented.
4. Declarative-only means a writer can do what we foresaw and nothing else. Notepad with more
   checkboxes.
5. The data model becomes the bottleneck: every new engine strength needs a new model field.

### Alt C — A small core and a real scripting language

The core is text, nodes, views, commands, hooks. Features are scripts (JavaScript, since the app
is web; or Rhai/Lua in Rust; or a Lisp) that register kinds, commands, keys, views — built-ins
included.

```js
ksav.command("note.promote", sel => sel.notes().forEach(n => n.depth -= 1))
ksav.on("note.created", n => { if (n.within("chapter:3")) n.set({size: "small"}) })
```

*Good:* this **is** Emacs. E2, E4 for real. The community can add what we never imagined.

**Attack.**
1. **Shared documents with code are malware delivery.** So scripts may not live in documents,
   so a document depending on a script renders differently for a collaborator. You need a
   permissions model, signing or prompts.
2. Scripts can change editing, not typesetting. To typeset something new they must generate
   Typst/TeX — three times, or one engine.
3. A public API freezes the internals. They are still moving (merge, engine-behind-a-request,
   scanner rewrite). Publishing now means breaking users or being stuck.
4. Two runtimes (browser/Tauri, Rust server, Emacs client): where does the script run? JS will
   not run for the Emacs package or a command-line build.
5. Who writes scripts? Sefer writers mostly will not. Cost is paid now, benefit may have no user
   but the owner — and the owner can edit the source.
6. Hooks reintroduce Emacs's worst part: order-dependent invisible behaviour.

### Alt D — One cascade: selector rules for everything (CSS-like)

Replace all doors with rules. Styling, placement, numbering, view behaviour: `selector → props`.

```typ
#כלל(הערות.עומק(2).בתוך(פרק: 3), גודל: 9pt)
#כלל(זרם("מקורות"), מקום: "סוף_פרק")
```

*Good:* one thing to learn. Infinite depth is natural. "All notes-on-notes in chapter 3
smaller" is one line — today it is several doors and positional care. Provenance: show the
matching rules, like a browser inspector. Old doors become sugar for rules.

**Attack.**
1. **Specificity is where CSS hurts people.** Two rules match; which wins? Specificity scores
   are unteachable. "Last one wins" is teachable but makes order matter.
2. Ksav is **positional** today (a call reaches what is below). CSS is global. Keeping position
   means "later wins, from here on" — workable, but then a `within:` selector that looks
   forward is confusing.
3. Not every property suits a rule: *placement* (foot vs side vs end) changes what gets
   collected and reflowed; a rule matching on depth that moves notes can change the depth of
   what it moved. Cycles.
4. Three engines must evaluate selectors: so either Rust resolves them (Alt B's file problem) or
   Typst does (Alt A's convergence problem).
5. Selector syntax in Hebrew, mixed direction, inside markup. Real usability risk. It must be
   built by a picker, not typed.

*A narrower D survives:* selectors with **no specificity at all** (order only), and properties
split into **look** (rule-able, any selector) and **structure** (placement, numbering series,
source — declared on the kind, one place only, never by selector).

### Alt E — Layered: a declared core, code as an explicit escape

Three layers, each usable without the next.

1. **Declarations** (in the document, plain Typst calls the model can parse): kinds
   (`like:` a base), look rules (narrow D), named layouts. Portable, safe, all engines that
   have the base.
2. **Engine code** (in the document): raw `#let` / LaTeX / ConTeXt, tagged by engine. Works in
   that engine; elsewhere it is named and refused. Gets a key and a button, no knobs.
3. **Editor code** (never in a document): commands, hooks, layers — the user's own machine only.
   Built last, after the internal API has been used by us for long enough to trust.

---

## 6. Comparison

Scenarios a writer would actually want:

| Scenario | 0 | A | B | C | D | E |
|---|---|---|---|---|---|---|
| S1 new stream "variants", side, gematria, own box | partial | yes (Typst) | yes | only via generated code | yes | yes |
| S2 all notes-on-notes in ch.3 smaller | manual | manual-ish | yes | editor only, not print | yes | yes |
| S3 move every note of stream X to end of chapter | partial | yes | yes | yes (edits) | rule or edit | command or declaration |
| S4 my own command "promote note" on a key | macro | no | no | yes | no | layer 1 macro; layer 3 later |
| S5 use a feature only ConTeXt has | raw | **no** | needs model field | generate | no | layer 2 |
| S6 last year's file unchanged | yes | mostly | **risk** | yes | risk | yes (doors stay) |
| S7 collaborator lacks my setup | yes | yes | yes | **breaks** | yes | yes (layers 1–2 travel) |
| S8 "why is this note small?" | no | hard | yes | no | yes | yes |

---

## 7. Recommendation: E, built on a selector, with the model reading but not deciding

**The shape**

```
document (Typst text: prose, calls, declarations, engine code)
        │ parse
   the model ── nodes + kind table + rule list
        │
        ├── query(selector) ──► views, structure ops, search, collect, export
        ├── explain(node, prop) ──► "why does this look like this"
        └── print ──► Typst (prelude resolves look itself, as today)
                      LaTeX / ConTeXt (printer resolves from the same rule list)
   commands: name, applies-to (selector), run → text edits
   layers: global < mode < scope < box (exists)
```

Key decisions, each with why:

1. **The text stays the source of truth.** Every command ends in a text edit; one undo history.
2. **The model reads; the prelude still renders Typst.** No rewrite of 11k lines (avoids B1, B3).
3. **One query function.** Views, ops, search and collectors all call it. This is the largest
   cohesion win and touches no file format.
4. **One kind table**, built from the prelude plus the document's declarations. Palette, panel,
   structure ops and note index read it. A declared kind is a full citizen because the built-ins
   are entries in the same table (E2, for nouns).
5. **Commands declare what they apply to.** "Unwrap, duplicate, move, select, promote, demote,
   convert" each written once against shapes, not per thing (E2, E4 for verbs). Right-click and
   the palette ask: which commands apply here?
6. **Look vs structure.** Look may be set by selector rules; structure only on the kind.
7. **No specificity.** Built-in → base → shared → calls above → this item; `כפה` flips the last
   two. `explain` shows the chain (E3).
8. **Editor scripting deferred**, but everything in 3–5 is written as if a script would call it.

**The test for E2:** re-express margin notes as a declaration plus engine bodies, with no Rust or
TS mentioning them by name. If that cannot be done, the design is not working.

### Attacking the recommendation

- **R1. Two resolvers.** The prelude resolves look for Typst; `explain` and the LaTeX printer
  resolve it in Rust. They *will* disagree. Mitigation: a differential test — Typst emits the
  values it used as metadata, compare with the model's on a corpus. If that test cannot be made
  cheap, this design is unsound and B's honesty (one resolver) is better.
- **R2. A "kind table from the prelude" means parsing Typst or hand-writing a table.** A second
  table beside the registry is the god table of draft 1. It must *replace* `commands.rs` rows and
  the hand lists, not join them.
- **R3. The parser sees text, not meaning.** A writer's `#let` that returns a footnote creates
  notes the model cannot see; queries, views and ops silently miss them. Today the same. Must be
  said in the UI ("made by your own code").
- **R4. "Calls above this point" plus selectors** — a selector rule is also positional. A writer
  will expect "chapter 3 notes" to work wherever they write it. Maybe declarations are global
  and only the old doors are positional: two semantics, which is worse to teach. **Unsolved.**
- **R5. It is still a lot.** Stages 3–5 of the path are weeks of refactor with little visible.
  During a repo merge. Alt 0 may be the right choice for this quarter.
- **R6. Commands on selectors can destroy a sefer in one keystroke.** Needs: preview of what
  matched, count, single undo.
- **R7. Performance.** A query per view per keystroke on a large sefer. Needs an incrementally
  kept index; the note index is a start. Not measured.
- **R8. I may be over-fitting notes.** Parallel texts, critical apparatus, gemara page layout are
  not trees of nodes — they are aligned flows. Draft answer: separate documents linked by
  alignment (already decided, #43). Whether selectors reach across documents is open.

### Alternatives *inside* E (cheap to decide now, expensive later)

**Where declarations live.**
(i) in the document, anywhere — positional, familiar; (ii) a preamble block at the top — global,
clear, one place to look; (iii) sidecar file — clean text, but the file can lose it.
*I lean (ii):* it answers R4 for declarations. Attack: included chapters with conflicting
preambles; a second "settings here" concept next to positional doors.

**How a variant relates to its base.**
(i) live `like:` (base changes, variant follows); (ii) copy at creation; (iii) live, with "detach".
*I lean (iii).* Attack on live: an upgrade to a built-in restyles old books. Attack on copy: the
"change all my notes" gesture stops working.

**Selector surface.**
(i) typed syntax; (ii) picker only, stored as arguments; (iii) "select one, then 'all like this
(here / at this depth / in this chapter)'". *I lean (iii) over (ii)*, never (i). Attack: (iii)
cannot say what the writer has no example of yet.

---

## 8. Cross-cutting problems any alternative must answer

- **Compatibility.** Old `#הגדרות_*` calls keep working forever, or there is a converter. Older
  Ksav meeting a new declaration must degrade, not stop (today: "unexpected argument").
- **Engine strengths.** Propose namespaced properties (`context: (…)`) on a kind or rule: the
  owning engine reads them, others list them as ignored. Never a lowest common denominator.
- **Two languages.** Names are data on the kind (he, en, plural, aliases). English past the first
  level is already patched by hand (`_en_params`, `_mk_set`) — a symptom.
- **Identity.** Notes are identified by position unless pinned with `מזהה`. Commands on many
  nodes and links across documents need identity that survives edits. Unsolved in general.
- **Right-to-left.** Any declaration syntax with mixed direction must be readable in the source.
- **Laws instead of feature tests** (this is what keeps it cohesive over time):
  - every kind × every applicable command × depth 1, 2, 9: the document still parses;
  - wrap then unwrap is identity; move then move back is identity (**fails today** for inline
    notes: arguments dropped, #485);
  - every effective value has a provenance;
  - every command has a name in both languages and can be bound;
  - no built-in name appears outside the kind table and the engine bodies (a grep fence, counted
    down over time).

---

## 9. Path (each stage is useful if we stop there)

| Stage | What | Writer sees | Needs a UI yes? |
|---|---|---|---|
| 0 | Data bugs: note move (#485), English containers (#486), styles panel call/tiers | no lost text | no |
| 1 | Caps report or go | no silent wrong depth | no |
| 2 | `query(selector)` = today's view Scope, moved to the model; views and note index use it | nothing | no |
| 3 | Kind table absorbs the note family and heading levels; hand lists deleted | nothing | no |
| 4 | Shape-based commands: unwrap, duplicate, move, select all like this | works on everything | yes |
| 5 | `explain` in the styles panel | "why" answered | yes |
| 6 | Declared variants, new stream, rename | the Emacs part starts | yes |
| 7 | Selector look rules | S2 | yes |
| 8 | Editor scripting | user code | yes, much later |

**Spikes before committing** (small, throwaway):
- P1 differential resolver test on note size and numbering (decides R1).
- P2 margin notes as a declaration (decides E2 is reachable).
- P3 query index on the largest real sefer: time per keystroke (decides R7).
- P4 one declared kind through all three engines (decides layer 1).

---

## 10. Questions for the owner

Plain ones; my leaning in brackets.

1. **Must a Ksav file still print correctly with Typst alone, without Ksav?** This decides more
   than anything else here. [Yes]
2. Who is this for: you, or writers who will never see code? [Writers first; code possible]
3. Would you ever write your own editor commands? What is one you wish for today? [Need a real
   example before building stage 8]
4. If you restyle "footnote", should your own variants of it follow? [Yes, with "detach"]
5. Settings that start where you write them (today), or "set up the whole book at the top"?
   [Top for new things; old ones keep working]
6. Must LaTeX and ConTeXt support every custom kind, or may they say "not here"? [May say]
7. Should a document ever carry code that runs in the *editor*? [Never]
8. Name three things you tried to do in Ksav or Word and could not. They are the real test set;
   S1–S8 are my guesses.
9. Boxes for new note levels: appear and disappear as you type, or only appear? [Only appear]

---

## 11. For Opus

Attack these; I am least sure of them, in order.

1. **R1 (two resolvers)** vs Alt B's single resolver. Did I reject B too fast? Could the model
   resolve and write explicit values into a *generated* Typst, keeping the file readable and
   renderable (old doors still honoured by the prelude)? What breaks: ibid., page-dependent
   values, preview≠export?
2. **R4 (positional vs global).** Find one semantics a writer can state in one sentence.
3. **Is the selector the right centre?** Candidate rivals: the *flow/series* (parallel texts,
   critical editions) or the *view*. Try S1–S8 plus a Mikraot Gedolot page and a critical
   apparatus with variant readings against each.
4. **Look vs structure split.** Find a property that is both (size changes balancing and hence
   placement; `numbering restart per page` is structural but feels like look).
5. **Kind shapes.** Are (inline-body, block-body, multi-body, row/cell, collector, include,
   no-body) enough to write generic commands safely? Check `#עם_פירוש`, tables, lists whose
   items are calls.
6. **Scripting (Alt C).** Is deferring it self-deception — will an internal API never used from
   outside be the wrong shape? Alternative: make ribbon/bindings/macros go through a
   serialisable command interface *now*, so it is proven without being public.
7. **Do nothing (Alt 0).** Argue for it properly.

**To verify, not assumed true:** Typst user-element/`set` support in 0.14/0.15; Typst's
convergence limit under more state; engine nesting limits (quoted from DESIGN.md, not
remeasured); LaTeX/ConTeXt coverage claims (from dream reports); whether `explain` can be had
for values that depend on layout; whether any real document depends on positional re-setting
mid-file (grep the corpus).

---

## Appendix: draft 1 and what its attack found

Draft 1: kind = one record; depth is a number; variants `כמו:`; settings inherit
document → kind → depth → item; box = which text × shown how × following what; engines say what
they cannot do.

Attack: the inheritance line was wrong (positional calls, `כפה`, shared note style, region and
source chain); "any depth" false (engine limits, silent 16-step walk); "one declaration" false
across three engines; god-table risk; order was backwards (bugs first); variants can strand a
file; generic ops can destroy multi-body text; one box per level costs space and reflows while
typing.

Verified bugs from it, filed: #485 (moving an inline note drops its arguments), #486 (page-break
legality ignores English container names). Not reproduced in the running app.
