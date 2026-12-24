# Dream B — the writer's side: what a writer can make without code

Read-only survey of `w-kmerge/ksav` (DESIGN.md, app/src, engine/typst/ksav.typ)
and `~/ksav` (spec.md, decisions/). Paths are relative to the repo root.

## 1. What a writer can define today, and where it lives

| Thing | Lives in | Written as | Composes / based on | Travels with the sefer? | Stops at |
|---|---|---|---|---|---|
| Note stream & region | **document** | `#ערוץ("name", …)` `#אזור("name", …)` (`channels.ts:688, 737, 1293+`) | channel → source channel, channel → region (`ksav.typ:4727`, merge at `6138–6203`) | yes — it is body text (`docs.ts:1071–1108`) | 6 look knobs on a channel + fixed `_ch_knobs` (`ksav.typ:4688`); 36 keys total (`ksav.typ:6060`); no panel creates a name |
| Destination settings | **document** | same `#ערוץ` line | no | yes | only 4 knobs are writable from the panel (`channels.ts:1158–1182`) |
| Custom paragraph style | **document** | `#let NAME(body) = עיצוב(body, …)` at the top (`styles.ts:1200`, `customstyles.ts:152`) | `עיצוב` only — flat knobs, no base (`ksav.typ:8321–8356`) | yes, in the body | 12 knobs; no "like X but …"; no numbering/level |
| Your commands (`#let`) | **settings**, or **the file** | free `#let` text (`settingsdrawer.ts:987`, `commands.ts:56–65`) | Typst itself (anything the language can say) | the file's own `customCommands` travels (`docs.ts:1071`); the app-wide set does not | a document with its own preamble **replaces** yours, does not layer (`commands.ts:61–65`); visible in palette/completion only (`commands.ts:120`), not bindable |
| Macro | **settings** | actions list, record-and-replay (`macros.ts:1–30`) | replays actions + snippets | no (`settings.ts:626`) | no parameters; steps dropped if an action id disappears (`macros.ts:96–110`) |
| Key binding | **settings** | action id → chord (`bindings.ts:28, 481–521`) | overrides one shipped binding | no | a style's binding is `style.<name>` stored globally (`styles.ts:1464`) — same name, another sefer, same key |
| Ribbon layout | **settings** | tree of tabs/groups (`ribbonlayout.ts:44–58`), import/export JSON (`165–181`) | migration by known actions (`79`) | export/import only | cannot name a **style** — `stored()` excludes it (`ribbonlayout.ts:52`) |
| Named window layout | **settings** | pane tree under a name (`layoutpicker.ts:42–60`, `layouts.ts:149–195`) | series by **role**, not by name | no (`settings.ts:87`) | not in the `.ksav` file, not in a link |
| Document's own window | **document record** | `doc.layout` (`layouts.ts:102`, `docs.ts:269`) | derived from declared channels when absent (`layouts.ts:28–48`) | no — `serializeDoc` writes body/customCommands/config only (`docs.ts:1091–1108`) | |
| Snippet | **settings** | `abbrev = expansion` lines (`settings.ts:593`, `insertion.ts:346`) | no | no | |
| Template | **settings** + **engine** | "Save as template" stores the **body text only** (`templates.ts:135–143`); built-ins are `.ksav` files in `engine/templates` | no | no | not the page setup, not `#let` |
| Page setup | **document** (config) + *new document* default (`settings.ts:45–70`) | sliders | no | yes, in file and link (`docs.ts:1098`, `share.ts:38–48`) | |

## 2. What already works and should be kept

- **A stream is a declaration, not a command.** One `#ערוץ` line owns numbering,
  placement and box; the note says only its stream (`channels.ts:2–16`, `ksav.typ:6208`).
  Moving an apparatus from the foot to the back is one word.
- **The three-layer override is already the one model, in the engine.**
  Global default → element's own argument → `כפה: true` (`ksav.typ:540–576`,
  `_cfg_with` at `566`). It is written once and every kind reads it.
- **The counters are the general case, done right.** `#הגדרות_מונה` / `#מונה`
  is a named series with its own look, restartable, and explicitly *not tied to
  notes* (`ksav.typ:1724–1790`). That is the shape the other kinds want.
- **The window derives itself from the document.** Declared channels get boxes
  (`layouts.ts:28–48`), so a new stream does not need a new layout noun.
- **Named layouts name roles, not series names** (`layouts.ts:184–195`) — a
  "commentary box" applies to the next sefer whatever it calls its commentary.
- **The shell is drawn from a composite of writer definitions.** `placed()` takes
  built-in actions, the registry, saved macros and custom styles (`placement.ts:33–37`);
  being in `actions()` is what gives a thing a key, a palette row, a ribbon face
  and a chord (`styles.ts:1455`, `macros.ts:130`). This is the single best hook
  in the codebase for anything new.
- **The `.ksav` file carries the document's own `#let` and page setup**
  (`docs.ts:1071–1108`), and the share link now carries the same two
  (`share.ts:38–48`). A shared sefer compiles for its reader.
- **Fences that hold the tables together** (`enginefacts.test.mjs`, mentioned in
  DESIGN.md): the placement list, the argument table and the value table are
  checked against `ksav.typ` in both directions (`channels.ts:29–34, 229–240`).

## 3. The seam: one shape, nine homes

Every writer-made thing above is *a name bound to a body that answers to a fixed
schema*, and every one of them is implemented separately:

- the schema is a Typst table per kind (`_ch_own`, `_rg_own`, `_ct_own`, `_cfg_with`
  kinds) — fine, and it is one shape already;
- the **home** differs for no reason a writer can guess: styles are in the document
  body, your commands are in settings *or* in the file's `customCommands`, macros
  and keys and layouts are in settings, a template is body-only. A writer who asks
  "where does my formatting live" gets three answers, which is the complaint that
  built `stylespanel.ts` (`stylespanel.ts:1–10`);
- the **identity** differs: a style and a macro are action ids (`style.X`,
  `macro.X`) and thus bindable; a `#let` command is only a completion row; a
  channel is a string in a note argument. So the same act — "I made this, give it
  a key and put it on my ribbon" — works for two kinds and is impossible for the other two;
- **creation** is one-way: panels edit names that already exist (`destinations.ts:78–94`
  lists only declared/used names; only two presets ever write a new region,
  `channels.ts:1081–1103`). To make a new stream you type its line by hand, and
  then the panel will happily edit it;
- **rename** exists for a document only (`docswitch.ts:454`). Renaming a stream or a
  style means editing the one line and every reference by hand.

## 4. Is there one model? Yes — and the engine is already a third of the way

**A definition: a name, a kind, an optional base definition, and what differs.**

- *kind* = the prelude command it stands for (`ערוץ`, `אזור`, `עיצוב`, a `#let`, a
  counter). The schema is that kind's table — already written, already validated
  (`ksav.typ:577–600`).
- *base* = another definition of the same kind, or a built-in. One word, `כמו: "X"`
  (`like:`), resolved by the same walk `_ch_source` already does with a guard
  (`ksav.typ:4750–4770`). "Based on" is not a new mechanism: `_ch_place` already
  inherits a channel's placement from its region (`ksav.typ:4715–4724`), and
  `_ch_depth` already inherits depth along the source chain.
- *what differs* = the named arguments of the declaration. The merge is `_cfg_with`,
  already shared (`ksav.typ:566`).
- *where it lives*: in the document when it describes this sefer (channels, regions,
  styles already are); in one library in settings when it is the writer's tool
  (macros, keys, layouts already are); one "definitions" block beside
  `customCommands`/`config` in the `.ksav` file so the two can travel together.
- *what it reaches*: everything that already reads `actions()` and `placed()`
  (`placement.ts:33–37`) — a key, a ribbon face, a palette row, a menu row — plus
  the note destination list (`destinations.ts:78`), read off the definition list
  instead of off a hard-coded table.

None of this needs a new engine. It needs the *app* to stop keeping one table per
kind (`PLACEMENTS`, `DESTINATION_KNOBS`, `REGION_KNOBS`, `INSTANCE_COMMANDS`,
`STYLE_FIELDS`) and read the definitions, in the way the window already reads the
document's channels.

## 5. Three cases, today and under that model

**A new commentary stream 'באר הגולה' — its own look, numbering, placement, box.**
Today: type two lines (`#אזור("באר הגולה", מיקום: "רגל", גובה: "12%", פריסה: …)`
and `#ערוץ("באר הגולה", מיקום: "רגל", מספור: "א", גודל: 0.9em, טורים: 1, אזור: "באר הגולה")`).
It works, it gets its own box automatically (`layouts.ts:28–48`), and the panel
will edit it afterwards (`destinations.ts:131+`). What it cannot do: be *based* on
`הערה_ב` ("same as that tier, at the foot, lettered") without retyping every
knob; be renamed with its references; be created from any surface. Under the
model: `#ערוץ("באר הגולה", כמו: "הערה_ב", מיקום: "רגל", מספור: "א")` — and the
"new stream" dialog is a kind picker, a base picker and the knobs that differ.

**A variant of a heading.** Today a heading's look is a per-level array
(`#הגדרות_כותרות`, `styles.ts:556`), a single heading can be overruled in place
(`#כותרת1(צבע: red)[…]`, `ksav.typ:540–576`), and one switch sweeps the one-offs
back (`כפה`). A *named, reusable* variant is impossible: custom styles go through
`עיצוב` only (`styles.ts:1021`, `ksav.typ:8321`), which has no level, no counter
and no numbering, and `styleNameError` refuses a registry name (`styles.ts:1222`).
So the writer writes their own `#let` in "your commands" — it compiles and is
offered (`commands.ts:120`), and then it has no key, no ribbon button, no menu home,
because it is not an action. Under the model: a definition whose kind is
`כותרת1`, which is an action the moment it exists — the way a macro and a style
already are (`macros.ts:130`, `styles.ts:1464`).

**A gemara-page arrangement, saved and reused.** Today the *page* half (a region
with `פריסה`/`מחזור` and two channels pointed at it) lives only in the body; the
*window* half can be saved under a name (`layoutpicker.ts:42`) and is stored in
settings, role-keyed (`layouts.ts:184–195`); "Save as template" saves the body
only (`templates.ts:135–143`); the `.ksav` file does not carry the window
(`docs.ts:1091–1108`). So the arrangement is in three stores and two of them do
not move. Under the model: the page arrangement is a set of definitions in the
document (it already is) and the window is a named layout that *references* the
streams by role (it already does); "save this arrangement" writes both, and a
template is the same file with an empty body.

## 6. A path of small steps, each useful alone

1. **Let the panel create a name it does not find.** `destinations.ts:78–94` gains a
   "new stream / new region" row writing `#ערוץ`/`#אזור` through `channels.ts:737`.
   Useful the day it lands; needs no engine change.
2. **Rename a declaration and its references.** One function over `channels.ts:334`
   (`declarationsIn`) plus `usedChannels`/`scanDoc`: rewrite the `#ערוץ` name and
   every `#הערה(ערוץ: "old")` with it. Same for a custom style (`styles.ts:1093`).
3. **Add `כמו:` ("like") to `#ערוץ` and `#אזור`.** Merge base record, then own, with
   the bounded walk already used for `_ch_source` (`ksav.typ:4750–4770`). Panel field:
   a base picker. This is the "variant" mechanism, in the one place it is cheapest.
4. **Make a custom style a kind with a base, not only a wrapper of `עיצוב`.** Let the
   style form choose its kind (`עיצוב` / a heading level / a list) and write the same
   `#let` line. The knobs come from the kind's table (`_cfg_validate`, `ksav.typ:588`),
   so no new list.
5. **Put the writer's own `#let` commands into `actions()`** beside macros and styles
   (`placement.ts:33–37`). A command becomes bindable, placeable on the ribbon, and
   listed in the keys drawer with no new surface.
6. **Layer the preambles instead of replacing them.** A document's `#let` set should
   win per name over the writer's global set, not erase it (`commands.ts:61–65`).
   Same rule as the three layers, applied to the one place it is missing.
7. **One modal for "new …"** — kind, base, what differs — writing the declaration
   for whichever kind was picked. It is the same form `customstyles.ts:152` already
   opens, generalised to the kinds in step 4.
8. **Make a saved arrangement carry both halves.** Store the page declarations and the
   window in one saved record; write the "definitions" field into `serializeDoc`
   (`docs.ts:1091`) and `SharedDoc` (`share.ts:38`). Then a template is that record
   with an empty body (`templates.ts:135`).

Each step uses tables that already exist and that the fence already checks; none
requires a new store, a new parser or a changed engine rule.

## Shortcuts taken that would be costly to reverse: none (read-only survey)
