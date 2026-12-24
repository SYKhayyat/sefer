# What a new thing costs — dream A

Read only: `ksav/DESIGN.md`, `engine/src/**`, `engine/typst/ksav.typ`, `app/src/**`,
`~/ksav` (`spec.md`, `BACKENDS.md`, `docs/`, `decisions/`). No file changed,
nothing built.

## 1. What it costs today

**(1) A new kind of note / apparatus.** The axes already exist — a channel is a
source plus a placement (`ksav.typ:6060` `_ch_own`, `:4683` `_ch_places`,
`channels.ts:58` `PLACEMENTS`, `views.ts:44`). A new *axis value* is cheap; a new
*named family* is not. The tiered families are cells, not kinds: `הערה_א…ז`,
`מדור_א…ז`, `מדף_א…ז` are hand-kept in `commands.rs:245-260`,
`note-commands.ts:69-73` (`TIERS`, `family()`), `edits.rs:3474-3482` (a `match` of
seven names), `lib.rs:232-252` (`BAND_COMMANDS`, `STREAM_COMMANDS`,
`BAND_CONFIG` by prefix), `apparatus.ts:80`, `styles.ts:442`,
`stylespanel.ts:656` (refuses an eighth), `ksav.typ:2241` (`_ch_tiers`). Adding a
family means touching all of them, then the fences tell you about the rest.

**(2) A new command.** A plain command that carries a body (`ממוספרת_עברית`)
appears in 17 non-test files, 13 hand-written: `commands.rs:103`, `ksav.typ`
(`#let` + `_en_params` at `:31` + `_en_values` at `:193`), `model/vocab.rs:41`,
`docformat.rs:84`, `docnodes.rs`, `edits.rs`, `model/epub.rs`, `model/odt.rs`,
`spans.ts`, `styles.ts`, `placement.ts`, `icons.ts`, `i18n-he.ts`, `i18n-en.ts`,
`ksav-lang.ts` — plus `engine.gen.ts` and `facts.gen.json` (generated).
`docs/your-first-change.md` states the calibrated number for a *setting*: eight
files, one generated. The registry holds 172 rows; 49 of them are `הגדרות_*`
doors (`commands.rs:142` and its eight siblings, one row per heading level).

**(3) A new box part / mode / link.** The registry is real (`views.ts:180-195`,
`views-builtin.ts:59-129`) but a registered mode is not yet drawn by anyone
until it is also spelled by name three more times: `panes.ts:61` (`Renderer`
union), `panes.ts:64-71` (`VIEW` table), `panes.ts:88-97` (`rendererOf` chain),
`panestate.ts:35-43` (`PANE_ROLE_NAME`), `panehost.ts:291-330` (the draw
branch), and `i18n-{he,en}.ts:1975` / `:1916` (`viewMode.*`). The design's own
promise — "there is no private table a built-in reaches into" (`views.ts:13-18`)
— holds for *refusal* and *layers*, not for *rendering*.

**(4) A new output engine.** `Engine` enum, `ALL`, `name`, `read`
(`model/mod.rs:441-467`); a hand-written `match` in `build.rs:253-352`; a
`match` in `main.rs:235-242` and `:532`; routes in `services.rs:175-178`; the
1136-line `capability.rs`, where every feature is a tuple arm
(`capability.rs:167-260`); the `Feature` enum itself (`:34-98`); and a body per
command — `ksav.sty` has 28 `\ksavdefine`s, `ksav-env.tex` 29, read out of the
file (`latex.rs:1447-1455`, `context.rs:1040`) — plus a `_en_values` word table
for every value word.

## 2. Hand-kept lists, caps and per-name special cases

Hand-kept lists (each one a place a new thing must be named twice):

| List | Where |
| --- | --- |
| Command registry | `commands.rs:103` (name, English, category, snippets) |
| English params/values | `ksav.typ:31`, `:193` |
| Model's typed commands | `model/vocab.rs:41` |
| Dropped-by-other-formats | `docformat.rs:84` (plus heuristic `:110-118`) |
| Per-engine command bodies | `ksav.sty`, `ksav-env.tex` |
| Capability rows | `capability.rs:167` |
| Note-body command list | `note-commands.ts:88-115` |
| Note-index rules (generated from it) | `engine/assets/note-rules.json` |
| Collector→dump pairs | `apparatus.ts:70-90` |
| Menu home per category | `placement.ts:167`, `:300-420` |
| Style sections | `styles.ts:27-60`, `stylespanel.ts`, `styles.ts:442` |
| Container names | measured, not listed — `containers.rs:70-77` |
| Per-name fixes | `commands.rs:518`, `edits.rs:3465-3483` |

Hard caps (a declared ceiling, not a derived one): heading depth 9 in three
copies (`spans.ts:494`, `linked.rs:104`, `docmodel.rs:333`); named heading
commands 6 (`linked.rs:107`, `docmodel.rs:334`); seven note tiers
(`ksav.typ:2241`, `note-commands.ts:47`, `stylespanel.ts:656`); include depth 8
twice (`include.rs:138`, `parts.ts:51`); channel-chain walk 16
(`ksav.typ:4736`); the nine-note footer cap, documented at `ksav.typ:3692`;
region share 0.6 (`geometry.rs:491`); open documents 64 (`noteindex.rs:1069`);
ribbon faces 6/10/2 (`placement.ts:476-480`).

## 3. What already works and should be kept

- **One generated seam.** `facts.gen.json` (20 tables: 171 commands, 390
  prelude bindings, 66 containers, 194 English names) is emitted from the prelude
  + registry and swept by tests (`DESIGN.md`, your-first-change §5).
- **A measured property beats a list.** `containers.rs:1-29` asks Typst whether
  a command is a container rather than writing 97 names down; `_ch_is_native` is
  computed (`ksav.typ:4759`). This is the pattern to copy.
- **Rules cross the seam as data.** `noteindex.rs:12-24` names no command; it
  reads `note-rules.json`, so the CLI and Emacs get the editor's list.
- **The view registry.** `views.ts` + `views-builtin.ts` built the built-ins
  through the same `register*` a contribution would use. Only the renderer half
  is missing.
- **Channel/region as declaration.** `#ערוץ` / `#אזור` mean moving an apparatus
  is a document edit (`channels.ts:1-25`); the region's knobs cross the seam by
  fence (`REGION_KNOBS`, `channels.ts:1343`).
- **Per-engine bodies live in the engine's own file** and are read out of it
  (`latex.rs:1455` `declared`), not copied into Rust. **`register.rs`** reads a
  default out of the prelude instead of storing a copy.
- **A retired command is `deprecated`, not deleted** (`commands.rs:69-80`).

## 4. The one declaration: a **kind**

A kind is one record per thing a writer can put in a document. Everything the
six surfaces need is a projection of it.

```
kind {
  name:    he + en                    // one bilingual pair
  class:   mark | heading{level} | block{bodies} | list | table
         | note{stream} | declare | dump{collects} | counter
         | escape{engine} | include{of:document}
  shape:   where the prose goes      // none | body | body-at(i) | named(kind)
  knobs:   [ {he, en, type, default, unit, per-level?, values?} ]
  home:    menu + group              // the one menu home placement.ts requires
  icon:    id
  engine:  { typst: body, latex: body, context: body }   // absent = refused
}
```

What follows, with no second table:

- **Palette / ribbon**: the registry row and its `insert`, from `shape`; the
  menu home from `class` + `home` (the rule `placement.ts:20-30` states).
- **Lexer**: both spellings from `name`; today `_en_params` is a second copy of
  the pair, 194 entries long.
- **Note index**: `class: note` + `shape` answers "whose body is note prose" —
  the question `note-commands.ts:75-80` answers by hand.
- **Boxes**: a kind that is also a view declares its renderer id, so
  `rendererOf` stops being a name chain.
- **Styles panel**: `knobs` renders its controls and the `הגדרות_*` door; the 49
  `הגדרות_` rows and nine per-level rows are generated (`commands.rs:142-153`).
- **Each engine**: presence of a body is the support answer. `Feature::Command`
  rows and the `(Latex, F::Command(_))` arms (`capability.rs:212-218`) disappear.
- **Formats that cannot carry a kind** become `class`-derived instead of the
  `DROPPED` list (`docformat.rs:84`), which already needed a
  starts-with-`הגדרות_` heuristic because the table drifted (`:110-118`).

## 5. Tested on real commands

Fits: `#הדגשה` (mark, no knobs); `#כותרת1…9` (`heading{level}` — the door
`#הגדרות_כותרתN` derives from `level`, collapsing nine hand rows at
`commands.rs:142-153`); `#הערה` (`note`; the channel model is already the right
axis, `ksav.typ:6060`); `#כותרת_בהערה` (a block with one knob group);
`#לטך`/`#קונטקסט` (only because `engine` may name one engine alone — the class
`escape{engine}` is what `capability.rs:177` spells by hand); `#כלול` and
`#מקביל` (once `include{of:document}` is a field — it is what `parts.ts:31-45`
finds with a second regular expression, and the missing field explains the
duplicate `MAX_DEPTH` at `include.rs:138` / `parts.ts:51`).

Does not fit as written, and why:

1. `#הערה_בשם("x", סוג: מדף_בדרגה, 2)` — the kind of the call is a *value* given
   at runtime (`deferred.ts:53-81`). The record needs an argument that names
   another kind. `capability.rs:83-93` (`Feature::Own`) already admits this case;
   the declaration must too.
2. `#ערוץ` / `#אזור` — declarations that write state read `.final()` by
   everything (`ksav.typ:6127`), with no printed result. `class: declare` must
   exist, or the model has no place for them; and their knob lists (`_ch_own`
   `:6060`, `_rg_own` `:6079`) are the ones duplicated into `RegionSettings` +
   `REGION_KNOBS` + two i18n tables.
3. `#הצג_אזור` / `#הערות_בסוף` — a dump names the collector it drains; that is a
   relationship between two kinds, not a name. `apparatus.ts:70-90` is the hand
   list of that relationship. Two independent records cannot keep the pair
   honest; one record with `dump{collects}` can.
4. `#סימן("א", [דיני תפילה])` — the body is the *second* positional argument.
   `containers.rs:71-77` exists because of this: five shapes, tried in order.
   `shape: body-at(i)` is required; "has a body" is not enough.
5. `#הערה_א…ז`, `#מדור_א…ז`, `#מדף_א…ז` — cells of (stream × tier), still
   commands, still spelled in eight files. A record per kind would re-create the
   list eight times: the declaration is the axis, and the cells must be *derived*
   from a family record — `note-commands.ts:63-73` already does this for the
   editor only.
6. `#עם_פירוש([עיקר], [פירוש], יחס: 1.7)` — two content bodies and a ratio
   (`ksav.typ:10687`): one `body` field cannot hold it, `block{bodies: 2}` can.

So the declaration holds for the shape of a thing and the shape of its prose. It
needs three fields before it is honest: **where** the body is, **what it links
to** (kind, document), and **whether it declares or prints**.

## 6. Small steps, each useful alone
1. **Derive the registry row from the prelude** the way `facts.rs` already
   derives bindings. Deletes the bilingual pair copy in `_en_params`; nothing
   else changes.
2. **Give the registry a `shape` field** (where the body is) and make
   `containers.rs`'s five `SHAPES` the fallback instead of the rule. Fixes the
   `#סימן` class of mistake at source.
3. **Generate the `הגדרות_*` doors** from a `knobs` tuple per kind. Removes 49
   registry rows and the nine per-level rows; `styles.ts`/`stylespanel.ts` read
   the same tuple.
4. **Move `class` into the note-rules emitter.** `note-rules.json` already
   crosses the seam; adding `notes`/`collects` to it removes `apparatus.ts:70-90`
   and lets the engine answer "who drains this" itself.
5. **Derive support from the per-engine body**, leaving `capability.rs` only the
   features that are not commands. A new engine then adds bodies, not rows.
6. **Register the renderer with the mode** in `views-builtin.ts`, and delete the
   name chain in `panes.ts:88-97` as each mode moves over. One mode per step.
7. **One cap per fact**: `MAX_LEVEL` in one generated place, not
   `spans.ts:494` / `linked.rs:104` / `docmodel.rs:333`; `MAX_DEPTH` shared by
   `include.rs:138` and `parts.ts:51`. A cap declared on the kind that needs it
   (nesting) is then lifted by editing one number.
8. **Write the family record** for the three tiered families (`note-commands.ts`
   generalised), so `commands.rs:245-260`, `edits.rs:3474-3482` and
   `lib.rs:232-252` read it instead of repeating it.
