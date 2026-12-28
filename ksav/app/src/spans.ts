// One scan of the markup, for everybody.
//
// # Whose answer this is
//
// The lexer is the engine's — `ksav/lex` (`ksav-lex`), the same crate the
// engine's `scan` service reads, compiled to the small synchronous wasm module
// `lexwasm.ts` loads at startup (#443). This file does not lex. It assembles
// the module's facts into the `Scan` every module in the app reads, carries the
// answer across a keystroke by splicing the engine's changed window
// (`applyScanEdit`/`carryScan`), and keeps `scan(text)` synchronous for its
// callers. The TypeScript lexer that used to live beside it is deleted; the
// historical notes below describe the disagreement that made one lexer
// necessary, not a second implementation still kept here.
//
// # The finding this file answers
//
// `README.md` states the architectural centre of the project:
//
// > *"Because Typst itself parses the document, we never reimplement a parser —
// > and arbitrary cross-nesting works for free."*
//
// True of the engine, and it was false of everything in front of it. Ten private
// delimiter matchers lived in `src/`, plus a bracket walk in `bidi.ts` and the
// balance scanner in `brackets.ts`, and they disagreed about all four of the
// questions a scanner has to answer:
//
// | | `"` | `\` | `//` | `{}` |
// |---|---|---|---|---|
// | `ksav-lang` ×3 | no | no | no | no |
// | `headings` | no | **yes** | no | no |
// | `lists` | **yes** | **yes** | no | no |
// | `table` | at depth 0 | no | no | no |
// | `markdown` | no | no | no | no |
// | `spell` | no | no | no | no |
// | `deferred` | at value start | no | via `brackets` | no |
// | `apparatus` | yes | no | no | no |
//
// `brackets.ts` had already written the invariant down — *"the two scanners must
// agree or the lint would contradict the renderer"* — and there were ten more.
// Six one-click contradictions were reproduced from those disagreements, the
// worst of which is that a gershayim (רש״י — the most common word in a sefer)
// silently switched off every list operation in the ribbon.
//
// # There is a right answer, and it is not a compromise
//
// The scanners split over `"` because each had picked a side of a real trade-off:
// treat it as a string delimiter and a Hebrew abbreviation swallows the document;
// treat it as an ordinary character and `#הערה_זרם("a)b")` never closes. Both
// were wrong, because **Typst does not have one rule** — it has two, chosen by
// context, and neither scanner tracked context:
//
//   - inside `[…]` Typst is in *content* mode: `"` is an ordinary character
//     (rendered as a curly quote), and `\` escapes the character after it;
//   - inside `(…)` and `{…}` it is in *code* mode: `"` opens a string literal, in
//     which `\` escapes and every bracket is inert.
//
// Both halves were checked against the real compiler rather than reasoned about
// (`cargo run --example probe`):
//
//   - `#רשימה(פריט[דברי רש"י],)` lays out two bullets — so the gershayim rule
//     `lists.ts` enforced was not merely inconvenient, it disagreed with the
//     engine;
//   - `#הערה_זרם("a)b")[גוף]` lays out a footnote — so the `)` inside the string
//     really is inert, which `ksav-lang.ts` could not see;
//   - `#הדגשה[סוגר \] בתוך גוף]` prints a literal `]` — so the escape is real;
//   - `#הדגשה[אלף // בית]` **fails to compile**, because `//` runs to end of line
//     in content mode too and eats the closing bracket.
//
// So one context-tracked scanner is strictly better than every matcher it
// replaces: it keeps gershayim safe *and* reads strings correctly, which no
// single-rule scanner could do. The disagreements are not arbitrated, they are
// made unrepresentable.
//
// # The correction, and it is the same bug one level down
//
// The paragraph above was right about `"` and wrong about `(`. This file used to
// open code mode on **every** `(`, which meant the gershayim rule it was written
// to enforce switched itself back off the moment a writer put a parenthesis in
// front of one — and `(רש"י)`, `(שו"ע סי' ב')`, `(ע"ב)` are not an edge case in a
// sefer, they are the register. `#הדגשה[ראה (רש"י) כאן]` lost its body, ate the
// rest of the document as a string literal, reported two `unclosed` problems in a
// document the compiler accepts, and `analyze()` spliced `)]` into it — which
// `compile.ts` then compiled speculatively, so the preview showed a page built
// from text nobody typed.
//
// Typst's rule, checked against the compiler rather than reasoned about:
//
//   - `#הדגשה[ראה (רש"י) כאן]`  lays out `ראה (רש”י) כאן` — a bare `(` in markup
//     is a character, no more meaningful than `ג`;
//   - `#הדגשה[ראה(רש"י) כאן]`  lays out `ראה(רש”י) כאן` **too**, so not even a
//     name running up to a `(` makes a call in content mode. The `#` does;
//   - `#let זוג = ("אלף", "בית")` … `#זוג.at(0)` prints `אלף`, so a `#let`
//     statement really is code and its quotes really are string delimiters.
//
// Hence the two rules `lex()` now applies: `(` and `{` open code when the `#` is
// there or when we are already in code, and `#let`/`#set`/`#show`/… put the rest
// of their line in code mode. `mode.ts` had the first half right and this file
// did not, which is how the app ended up with two context walkers disagreeing
// about the commonest construction in the language. There is one now, here, and
// `mode.ts` reads its frame stack off this scan.
//
// # What it does not do
//
// It does not reprint anything. Every structural edit in the app is still a
// textual splice over ranges that the engine's editing services answer — so a
// writer's whitespace, comments and argument order survive an edit exactly as before.
// This file only answers *where things are*, which is the half that was
// duplicated.
//
// It is also deliberately pure (text in, spans out), so it tests without a
// browser, a CodeMirror instance or a compiler. Its imports are data and derived
// structures, never machinery: `engine.gen.ts` — a generated table of literals
// with no imports of its own, carrying the Hebrew↔English pairing that the
// *engine's* prelude makes, which is the difference between this file knowing
// what the engine defines and this file having a second opinion about it — and
// `delimits.ts`, which turns the numbers this file records into the
// `Delimiter[]` the bracket lint reads (see its header for why that is late).

import { bothSpellings, withAliases } from "./engine.gen";
import { delimsOf, demandDelims, type RecordedBrackets } from "./delimits";
import { LEX_HEADER, lexWasmError, readLexWasm, type LexImage } from "./lexwasm";

// ---------------------------------------------------------------- characters

/**
 * Whether a character may begin a Typst name — the one rule every reader of a
 * command name asks (#304).
 *
 * It is a function over character codes rather than a regex class in each
 * caller for a reason: sixteen modules used to spell `[A-Za-z0-9֐-׿_]` for
 * themselves, so a change to what a name is would have had to reach sixteen
 * copies, and the one file that decides what markup is did not own it.
 */
export function isNameStart(c: number): boolean {
  return (
    (c >= 0x41 && c <= 0x5a) || // A-Z
    (c >= 0x61 && c <= 0x7a) || // a-z
    (c >= 0x0590 && c <= 0x05ff) || // Hebrew
    c === 0x5f // _
  );
}

/** Whether a character may continue a Typst name: a start character, a digit,
 *  or a hyphen — which Typst allows inside an identifier (`my-command`). */
export function isNameCh(c: number): boolean {
  return isNameStart(c) || (c >= 0x30 && c <= 0x39) || c === 0x2d;
}

/** One past the end of the name that begins at `at`, or `at` when none does. */
export function nameEnd(text: string, at: number): number {
  if (at >= text.length || !isNameStart(text.charCodeAt(at))) return at;
  let e = at + 1;
  while (e < text.length && isNameCh(text.charCodeAt(e))) e++;
  return e;
}

/** One top-level `#let` in a preamble: its name and where the name ends. */
export interface PreambleDefinition {
  name: string;
  /** One past the last character of the name. */
  after: number;
}

/**
 * The top-level `#let` definitions of a preamble, in declaration order, with the
 * bracket-closing map needed to read each definition's call shape.
 *
 * A definition in a comment, a raw block or a string is not a definition:
 * commenting a command out used to leave it in the palette and the `#`
 * completion, where picking it inserted a name the compiler never bound.
 *
 * A `#let` written inside another definition's body or argument list is local to
 * that definition, not a command of the preamble: a frame whose opener is `#` is
 * the statement's own frame and not an enclosing bracket. A later definition of
 * the same name replaces the earlier one, because that is the one the compiler
 * binds and so the one whose call shape the palette must describe.
 */
export function preambleDefinitions(preamble: string): {
  defs: PreambleDefinition[];
  closes: ReadonlyMap<number, number>;
} {
  const lexical = scan(preamble);
  const ignored = [...lexical.comments, ...lexical.recoveryComments, ...lexical.raws, ...lexical.strings];
  const inQuiet = (from: number, to: number) => ignored.some((r) => from < r.to && to > r.from);
  const nested = (from: number, to: number) =>
    lexical.frames.some((f) => {
      const c = preamble.charCodeAt(f.open);
      return (c === 0x5b || c === 0x28 || c === 0x7b) && f.open < from && to <= f.close;
    });
  const defs: PreambleDefinition[] = [];
  const keyword = /#?let\s+/gu;
  let m: RegExpExecArray | null;
  while ((m = keyword.exec(preamble)) !== null) {
    const at = m.index + m[0].length;
    const end = nameEnd(preamble, at);
    // `let` has to stand on its own: `outlet x` defines nothing.
    const joined = m[0][0] === "l" && m.index > 0 && isNameCh(preamble.charCodeAt(m.index - 1));
    if (end > at && !joined && !inQuiet(m.index, end) && !nested(m.index, end)) {
      const name = preamble.slice(at, end);
      const prior = defs.findIndex((d) => d.name === name);
      if (prior >= 0) defs.splice(prior, 1);
      defs.push({ name, after: end });
    }
    keyword.lastIndex = Math.max(keyword.lastIndex, end);
  }
  return { defs, closes: lexical.closes };
}

/** The start of the name that ends at `end`, or `end` when there is none. */
export function nameStartBefore(text: string, end: number): number {
  let i = end;
  while (i > 0 && isNameCh(text.charCodeAt(i - 1))) i--;
  return i < end && isNameStart(text.charCodeAt(i)) ? i : end;
}

/** A command name read off the text: `#name`, or a bare `name` in code. */
export interface CommandName {
  /** Offset of the `#` when there was one, otherwise of the name. */
  from: number;
  /** One past the last character of the name. */
  to: number;
  name: string;
  hash: boolean;
}

/**
 * The command written at `at`: a `#` and a name, or a bare name when `bare`
 * says so (how Typst writes a call inside an argument list). Null otherwise.
 *
 * `notes.ts`, `mode.ts`, `lists.ts`, `headings.ts`, `deferred.ts` and every
 * other reader of a command name ask here, so the rule about what a name is
 * lives in this file and is checked by a sweep (`spans.test.mjs`).
 */
export function commandAt(text: string, at = 0, bare = false): CommandName | null {
  let start = at;
  let hash = false;
  if (text[at] === "#") {
    hash = true;
    start = at + 1;
  } else if (!bare) return null;
  const end = nameEnd(text, start);
  return end > start ? { from: at, to: end, name: text.slice(start, end), hash } : null;
}

// ---------------------------------------------------------------- the model

/**
 * Which of Typst's two worlds a position sits in.
 *
 * The distinction the ten matchers were missing. A document starts in content;
 * `(` and `{` open code, `[` opens content, and the two nest arbitrarily.
 */
export type Ctx = "content" | "code";

/** A range inside a pair of delimiters — the text, not the brackets. */
export interface Group {
  from: number;
  to: number;
}

/**
 * What a call *is*, as far as the surfaces are concerned.
 *
 * This is the second half of the finding. Six alternations of command names
 * disagreed about which names exist — `ממוספרת_עברית` was a list to the ribbon
 * and not to prose mode, `hlevel` was a heading to the demote button and not to
 * the outline — so a role lives on the node and is derived from one table below.
 * `other` is not a failure: most commands are styling and need no role.
 */
export type Role = "heading" | "list" | "item" | "table" | "cell" | "other";

/** How a list numbers itself. */
export type ListKind = "bullets" | "numbered" | "hebrew";

export interface Node {
  /** The `#`, or the first letter of a call written bare inside an argument list. */
  from: number;
  /** One past the end of the whole call, bodies included. */
  to: number;
  name: string;
  /** Written with a leading `#`. Bare calls are how Typst writes them in code. */
  hash: boolean;
  /** Which spelling of the command this is, so a rewrite keeps the document's language. */
  lang: "he" | "en";
  nameFrom: number;
  nameTo: number;
  /** Inside the `(…)`, or null when the call takes no argument list. */
  args: Group | null;
  /**
   * Every trailing `[…]` group, in order.
   *
   * More than one is real and not a curiosity: `#גוף_הערה[א][…]` names a
   * deferred note in the first and carries its prose in the second, and every
   * scanner that captured only one group had to special-case it by hand.
   */
  bodies: Group[];
  /** The context the call itself sits in — content for `#`-calls, code for bare ones. */
  ctx: Ctx;
  /** Nesting depth among calls, 0 for a call inside no other. */
  depth: number;
  parent: Node | null;
  children: Node[];

  role: Role;
  /** `heading`: the outline level it produces. */
  level?: number;
  /**
   * `heading`: the prelude pins this level and a rewrite cannot change it.
   *
   * `#סימן` is `heading(level: 1, …)` with the level written into the
   * definition, so "demote" has no spelling that keeps the command. Saying so
   * is what lets the surfaces grey the control out instead of rewriting a siman
   * into a `#כותרת2` and losing its numbering.
   */
  levelFixed?: boolean;
  /** `heading`: where the words are, which is not always a body. */
  titleGroups?: Group[];
  /** `list`: how it numbers. */
  listKind?: ListKind;
  /** `table`: the declared column count, track list resolved. */
  cols?: number;
  /** `table`: per-column track sizes when it declares them — `("2fr", "1fr")`. */
  widths?: string[] | null;
  /** `table`: the range of the whole `עמודות: …` argument, for a rewrite. */
  colsArg?: Group;
  /**
   * `table`: this table's own cells, and every argument that is not one.
   *
   * Computed once per scan rather than per question, and that is not
   * micro-optimisation — `tableAt` is on the path of every caret move, and
   * splitting the argument list there cost 1.5 ms on a six-hundred-row table.
   * Splitting it here costs it once and the memo hands it back. (It used to be
   * eighteen times worse still: `structure.availableAt` decided which of the
   * eighteen table controls were enabled by *running* all eighteen. It asks
   * them now — see the note at the top of `structure.ts`.)
   */
  cells?: Node[];
  /** `table`: every named argument that is not a cell and not `עמודות`. */
  options?: string[];
  /** `cell`: written as a header cell. */
  header?: boolean;
  /** `cell`: columns spanned; 1 unless written with `מיזוג`. */
  span?: number;
}

export interface Comment {
  from: number;
  to: number;
  /** A `/*` that never terminates: it silently eats the rest of the document. */
  unterminated?: boolean;
}

/**
 * A region with a mode of its own, and the command that opened it.
 *
 * The frame stack `mode.ts` used to walk the document character-by-character to
 * rebuild. Three of them are brackets — `[…]`, `(…)`, `{…}` — and the fourth is
 * a `#let`/`#set`/`#show` statement, which has no closing delimiter and ends at
 * the newline it started on.
 *
 * `close` is `text.length` for a group that never closes, which is not a
 * degenerate case to be tolerated: half of `#רשימה(` is the normal state of a
 * document being written, and the insertion path has to answer *while* it is.
 */
export interface Frame {
  /** The opening delimiter, or the `#` of a statement. */
  open: number;
  /** The closing delimiter, or `text.length` when nothing closes it. */
  close: number;
  /** The mode **inside** this frame. */
  ctx: Ctx;
  /** The command whose argument list or body this is; `""` for a bare group. */
  name: string;
}

export interface Scan {
  /** Every call, in document order — which is outermost-first. */
  nodes: Node[];
  /** The calls that sit inside no other call. */
  roots: Node[];
  comments: Comment[];
  /** Recovery-mode comments, paired with `delims` for bracket analysis. */
  recoveryComments: Comment[];
  delims: Delimiter[];
  /**
   * Raw regions — `` `…` `` and ```` ```…``` ```` — backticks included.
   *
   * Literal text to Typst, and now to this scanner: a command written inside a
   * code sample is not a call. Kept apart from `comments` because a code sample
   * **prints**, so the words of a range must keep it and colouring it as a comment would
   * grey out the one thing the writer put there to be read.
   */
  raws: Comment[];
  /** Code-mode string literals, contents only. Brackets in here are inert. */
  strings: Group[];
  /**
   * Every `[…]` group that closes, contents only, in document order.
   *
   * A superset of the calls' bodies, and the difference matters: `#סימן("א",
   * [דיני תפילה])` puts its words in a content argument that belongs to no
   * nested call at all. This is the honest definition of "the parts of the
   * document that are prose", which is the question the spell checker is really
   * asking and had been answering with a private recursive walker.
   */
  contentGroups: Group[];
  /** By `from`, for a walker that has a position and wants the call starting there. */
  byStart: Map<number, Node>;
  /** Opener index → closer index, for every delimiter that closes. */
  closes: Map<number, number>;
  /**
   * Every mode-bearing region, in document order — which is outermost-first.
   *
   * This is what makes "one scanner" true of *context* and not only of
   * delimiters. `mode.ts` had its own walker for exactly this, the two
   * disagreed about `(`, and the disagreement was the worst bug in the app.
   */
  frames: Frame[];
  /** The text that was scanned, so a consumer can slice without carrying it. */
  text: string;
}

// ------------------------------------------------------------ the name table
//
// One table, read by every surface. The alternations it replaces disagreed six
// ways; the fence for it is `spans.test.mjs` §4, which checks it in **both**
// directions — every name here is a command the engine defines, and every
// `heading()`-producing command in the prelude is one this table classifies as a
// heading, which is the direction that actually rots.
//
// (This paragraph used to name a second fence, `test/names.test.mjs`, for the
// second direction. That file has never existed. The check it described is real
// and is the one above; the citation was a guarantee pointing at nothing, which
// is a worse failure than a missing test because it stops anybody looking.)

// Every table below is keyed by the **Hebrew** name and paired through
// `engine.gen.ts`, which reads the prelude's own `#let` lines. The English half
// used to be typed beside each entry, and it is the same duplication this file
// was written to end, one level up: §1 replaced fourteen scanners of the markup
// with one, and left the *names* the one scanner recognises stated twice.

/** `#כותרתN` / `#hN` — the level is in the name. */
const NAMED_HEADINGS: Record<string, number> = withAliases({
  "כותרת1": 1,
  "כותרת2": 2,
  "כותרת3": 3,
  "כותרת4": 4,
  "כותרת5": 5,
  "כותרת6": 6,
});

/** The generic form, which is the only way past level 6. */
const GENERIC_HEADINGS = new Set(bothSpellings("כותרת"));

/**
 * Headings whose level the prelude fixes.
 *
 * `#סימן(מספר, כותרת)` is `heading(level: 1, [סימן #מספר — #כותרת])`. It really
 * is a heading — it numbers, it folds, and it enters `#תוכן` — so leaving it out
 * of the outline would be wrong, and so would offering to demote it.
 */
const FIXED_HEADINGS: Record<string, number> = withAliases({ "סימן": 1 });

/**
 * Commands that look like headings and are not.
 *
 * `#שער` is `align(center, text(size: 2em, weight: "bold", body))` — big centred
 * words with no `heading()` anywhere in it. It does not number, and it does not
 * appear in a compiled `#תוכן`; the editor's outline listed it at level 1
 * anyway, so the outline pane and the printed table of contents disagreed about
 * what the document's sections were. Verified against the compiler: a document
 * of `#תוכן()`, `#שער[…]` and `#כותרת1[…]` prints exactly one contents entry.
 *
 * Named rather than merely omitted, because "not a heading" is the finding.
 */
export const NOT_HEADINGS = new Set([...bothSpellings("שער"), ...bothSpellings("תת_שער")]);

/** Every command the scanner will call a heading — the fence reads this table
 * rather than re-deriving "produces a heading" from prelude text. */
export const HEADINGS: string[] = [
  ...Object.keys(NAMED_HEADINGS),
  ...GENERIC_HEADINGS,
  ...Object.keys(FIXED_HEADINGS),
];

/**
 * A `(a|b|…)` alternation over names, longest first.
 *
 * Longest first because `תא` is a prefix of nothing but `cell` is a suffix of
 * `headcell`: an alternation that offered `cell` before `headcell` would match
 * the tail of the wrong command. Building these from the tables rather than
 * writing them out is the whole point — the four regexes below used to spell
 * both languages by hand, which is the same list a fourth and fifth time.
 */
const alt = (names: Iterable<string>) =>
  [...names].sort((a, b) => b.length - a.length).join("|");

/** Parameter names, which the prelude translates through `_en` rather than `#let`. */
const PARAM = { level: "רמה|level", cols: "עמודות|columns" };

/** The argument that carries a generic heading's level. */
const LEVEL_ARG = new RegExp(`(?:^|,)\\s*(?:${PARAM.level})\\s*:\\s*(\\d+)`, "u");

const LIST_KINDS: Record<string, ListKind> = withAliases<ListKind>({
  "רשימה": "bullets",
  "ממוספרת": "numbered",
  "ממוספרת_עברית": "hebrew",
});

const ITEM_NAMES = new Set(bothSpellings("פריט"));
const TABLE_NAMES = new Set(bothSpellings("טבלה"));

/** Cell commands, and what each one means. */
const CELL_KINDS: Record<string, { header: boolean; merge: boolean }> = withAliases<{
  header: boolean;
  merge: boolean;
}>({
  "תא": { header: false, merge: false },
  "כותרת_תא": { header: true, merge: false },
  "מיזוג": { header: false, merge: true },
});

/** The declared column count or track list. */
const COLS_ARG = new RegExp(`(?:^|,)\\s*(?:${PARAM.cols})\\s*:\\s*`, "u");
/** An argument that is a cell rather than a setting. */
const CELL_ARG = new RegExp(`^(?:${alt(Object.keys(CELL_KINDS))})\\s*[([]`, "u");
const COLS_ARG_HEAD = new RegExp(`^(?:${PARAM.cols})\\s*:`, "u");

/** Every name the table knows, for the fence that checks it against the engine. */
export const STRUCTURAL_NAMES: string[] = [
  ...Object.keys(NAMED_HEADINGS),
  ...GENERIC_HEADINGS,
  ...Object.keys(FIXED_HEADINGS),
  ...NOT_HEADINGS,
  ...Object.keys(LIST_KINDS),
  ...ITEM_NAMES,
  ...TABLE_NAMES,
  ...Object.keys(CELL_KINDS),
];

/**
 * How many levels the editor offers in a document that has nothing deeper — nine.
 *
 * This is not a ceiling on the model: headings parse, nest, number and fold at
 * any depth, and the number box beside the dropdown reaches deeper levels. Nor
 * is it what the per-document menus list: `headings.levelCount` answers nine,
 * or as deep as the document itself goes (#42), and the paragraph-style box
 * and the styles panel take their list from it.
 */
export const MAX_LEVEL = 9;

/** Which spelling of a command this is. Latin first letter means the English one. */
export function langOf(name: string): "he" | "en" {
  const c = name.charCodeAt(0);
  return (c >= 0x41 && c <= 0x5a) || (c >= 0x61 && c <= 0x7a) ? "en" : "he";
}

// -------------------------------------------------------------------- lexing

export interface Head {
  from: number;
  nameFrom: number;
  nameTo: number;
  hash: boolean;
  ctx: Ctx;
}

/** A structural bracket: one that Typst would read as a delimiter. */
export interface Delimiter {
  pos: number;
  ch: "[" | "(" | "{" | "]" | ")" | "}";
  opener: boolean;
  /**
   * The command this opener belongs to, `""` for a bare group and for closers.
   *
   * Carried out of the scan because `bracket-lint.ts` wants it for a lint message —
   * *"#הערה נפתח כאן ואינו נסגר"* reads as an instruction and *"unclosed [ at
   * offset 8412"* does not — and answering it separately is what made
   * `callNameBefore` a fourth context walker that knew nothing about strings,
   * escapes or comments.
   */
  name: string;
  /**
   * Whether this delimiter is structure, or a character in somebody's prose.
   *
   * `[` and `]` are always structure. `(`, `)`, `{` and `}` are structure only
   * in code — after a `#name`, or inside an argument list, an array or a block.
   * **A bare `(` in markup is a parenthesis**, which the scan above has always
   * known (see the frame it opens: the context inside it is the context
   * outside) and reported anyway.
   *
   * The cost of not saying so was a real complaint about the Word import:
   * *"reports missing brackets and then renders correctly"*. It renders because
   * the document is fine. Hebrew typed in visual order — the way a good deal of
   * older Word material was — stores a parenthetical as `)טקסט(`, which reads
   * as a stray closer and an unclosed opener, twice per parenthetical, in a
   * document Typst has no complaint about. And the lint offered to repair it,
   * which would have inserted brackets into the writer's sentences.
   */
  structural: boolean;
}

/** Nothing runs up to this bracket. */
const NO_HEAD = { name: "", hash: false } as const;

/**
 * The command whose argument list or body opens at `i`, and whether it was
 * written with the hash.
 *
 * Skips back over complete groups already written, so the second bracket of
 * `#כותרת(רמה: 2)[…]` and of `#גמרא[ברכות][ב.]` still knows whose it is.
 * `openAt` makes that a table lookup rather than a backwards bracket walk, so
 * the whole routine stays bounded by identifier length on the hot path.
 *
 * `base` is the position `openAt` starts at, and the reason this takes a
 * parameter rather than always reading absolute positions: the lexer allocates
 * one table for the whole document and passes 0, while `walkArgs` starts
 * mid-document — sometimes a half-megabyte in, where a table's argument list
 * begins — and sizes its own table to the range it walks.
 *
 * The hash is the half `mode.ts` did not have and needs. In **content** mode a
 * name running up to a `(` is still prose — `#הדגשה[ראה(רש"י) כאן]` lays out as
 * the four words it looks like — so it is the `#`, not the name, that opens an
 * argument list. `#(1, 2)` and `#{ … }` have no name at all and are code.
 */
function headBefore(
  text: string,
  i: number,
  openAt: Int32Array,
  base: number,
): { name: string; hash: boolean } {
  let j = i - 1;
  for (;;) {
    if (j < 0) return NO_HEAD;
    const c = text.charCodeAt(j);
    if (c !== 0x29 /* ) */ && c !== 0x5d /* ] */) break;
    // Stored plus one, so the array's zero fill is the "no opener" answer.
    const at = openAt[j - base];
    if (at === 0) return NO_HEAD;
    j = at - 2;
  }
  if (!isNameCh(text.charCodeAt(j))) {
    return text.charCodeAt(j) === 0x23 /* # */ ? { name: "", hash: true } : NO_HEAD;
  }
  const end = j + 1;
  while (j >= 0 && isNameCh(text.charCodeAt(j))) j--;
  const start = j + 1;
  // `רמה: 2(x)` is a number, not a call. A name has to start like one.
  if (!isNameStart(text.charCodeAt(start))) return NO_HEAD;
  return { name: text.slice(start, end), hash: j >= 0 && text.charCodeAt(j) === 0x23 };
}

/** Actual full lexer passes, including the exceptional recovery pass. */
let LEX_PASSES = 0;
export function lexPassCount(): number { return LEX_PASSES; }

/** Version-one service facts. All offsets are JavaScript UTF-16 positions. */
export interface ScanWire extends Delimiters {
  version: 1;
  text_length: number;
  strictComments: Comment[];
  raws: Comment[];
  strings: Group[];
  contentGroups: Group[];
  closes: [number, number][];
  heads: Head[];
  frames: Frame[];
}

/** The wire facts each scan was assembled from, when the engine supplied them. */
const WIRE_OF = new WeakMap<Scan, ScanWire>();

/** Scans the wasm lexer built: their wire projection is derived on first ask. */
const WASM_SCAN = new WeakSet<Scan>();

/** Scans `carryScan` carried across a plain prose keystroke (kept out of the wire splice). */
const CARRIED_SCAN = new WeakSet<Scan>();

/**
 * Whether `scan` is one `carryScan` carried across a prose keystroke.
 *
 * Such a scan is the scan of its text from nothing — `scanincremental.test.mjs`
 * holds it to a fresh scan over random edits — so the engine's answer about
 * that same edit has nothing to correct and its splice is skipped (#238).
 */
export function isCarriedScan(scan: Scan | null): boolean {
  return scan !== null && CARRIED_SCAN.has(scan);
}

/** A scan's wire facts: the stored ones, or a wasm scan's built on first ask. */
function wireOf(scan: Scan): ScanWire | undefined {
  const held = WIRE_OF.get(scan);
  if (held !== undefined) return held;
  if (!WASM_SCAN.has(scan)) return undefined;
  const built = lazyWire(scan);
  WIRE_OF.set(scan, built);
  return built;
}

/** Validate a wire projection without re-lexing it, then use normal assembly. */
export function hydrateScan(text: string, value: unknown): Scan {
  const bad = (): never => { throw new Error("scan returned invalid lexical facts"); };
  if (!value || typeof value !== "object") return bad();
  const v = value as ScanWire;
  if (v.version !== 1 || v.text_length !== text.length) return bad();
  const offset = (n: number, end = text.length) => Number.isInteger(n) && n >= 0 && n <= end;
  const context = (ctx: Ctx) => ctx === "code" || ctx === "content";
  const ranges = (items: Group[], comment = false) => {
    if (!Array.isArray(items)) return bad();
    let previous = -1;
    for (const g of items) {
      if (!g || !offset(g.from) || !offset(g.to) || g.to < g.from || g.from < previous ||
          (comment && (g as Comment).unterminated !== undefined &&
            typeof (g as Comment).unterminated !== "boolean")) return bad();
      previous = g.from;
    }
  };
  ranges(v.comments, true);
  ranges(v.strictComments, true);
  ranges(v.raws, true);
  ranges(v.strings);
  ranges(v.contentGroups);
  if (!Array.isArray(v.delims) || !Array.isArray(v.closes) ||
      !Array.isArray(v.heads) || !Array.isArray(v.frames)) return bad();
  let previous = -1;
  for (const d of v.delims) {
    if (!d || !offset(d.pos, text.length - 1) || d.pos <= previous ||
        !"[({])}".includes(d.ch) || d.ch.length !== 1 || text[d.pos] !== d.ch ||
        typeof d.opener !== "boolean" || d.opener !== "[({".includes(d.ch) ||
        typeof d.structural !== "boolean" || typeof d.name !== "string" ||
        (!d.opener && d.name !== "")) return bad();
    previous = d.pos;
  }
  const closes = new Map<number, number>();
  const closePositions = new Set<number>();
  const closeFor = ["]", ")", "}"];
  for (const pair of v.closes) {
    if (!Array.isArray(pair) || pair.length !== 2) return bad();
    const [open, close] = pair;
    if (!offset(open, text.length - 1) || !offset(close, text.length - 1) || open >= close ||
        closes.has(open) || closePositions.has(close) ||
        !"[({".includes(text[open]) || closeFor["[({".indexOf(text[open])] !== text[close]) return bad();
    closes.set(open, close);
    closePositions.add(close);
  }
  previous = -1;
  for (const h of v.heads) {
    if (!h || !offset(h.from) || !offset(h.nameFrom) || !offset(h.nameTo) ||
        h.from <= previous || h.nameTo <= h.nameFrom || typeof h.hash !== "boolean" ||
        h.nameFrom !== h.from + (h.hash ? 1 : 0) || (h.hash && text[h.from] !== "#") ||
        !context(h.ctx) || !isNameStart(text.charCodeAt(h.nameFrom))) return bad();
    for (let i = h.nameFrom; i < h.nameTo; i++) if (!isNameCh(text.charCodeAt(i))) return bad();
    previous = h.from;
  }
  previous = -1;
  for (const f of v.frames) {
    if (!f || !offset(f.open, text.length - 1) || !offset(f.close) || f.open <= previous ||
        f.close <= f.open || !context(f.ctx) || typeof f.name !== "string" ||
        !"[({#".includes(text[f.open])) return bad();
    previous = f.open;
  }
  for (const g of v.contentGroups) {
    if (text[g.from - 1] !== "[" || closes.get(g.from - 1) !== g.to) return bad();
  }
  const scan = assembleScan(text, { comments: v.strictComments, raws: v.raws,
    strings: v.strings, contentGroups: v.contentGroups, closes, heads: v.heads, frames: v.frames }, v.comments, true, v.delims);
  WIRE_OF.set(scan, copyWire(text, v));
  return scan;
}

/** A wire answer's facts as owned copies, so a splice never mutates the one it was given. */
function copyWire(text: string, v: ScanWire): ScanWire {
  return {
    version: 1,
    text_length: text.length,
    delims: v.delims.map((d) => ({ ...d })),
    comments: v.comments.map((c) => ({ ...c })),
    strictComments: v.strictComments.map((c) => ({ ...c })),
    raws: v.raws.map((c) => ({ ...c })),
    strings: v.strings.map((g) => ({ from: g.from, to: g.to })),
    contentGroups: v.contentGroups.map((g) => ({ from: g.from, to: g.to })),
    closes: v.closes.map(([a, b]) => [a, b] as [number, number]),
    heads: v.heads.map((h) => ({ ...h })),
    frames: v.frames.map((f) => ({ ...f })),
  };
}

// ------------------------------------------------- the stateful scan (#238)
//
// The engine keeps the open document and answers each edit with the facts of
// the window it rescanned -- or, when the window could not be shown safe, the
// whole document's facts (`scandoc.rs`). These are the client's half: the
// splice over the cached wire facts, and the same splice applied to a plain
// prose keystroke before the engine's answer lands, so a synchronous reader
// never re-lexes the document on the typing path.

/** One request to the stateful `scan` service (#238). */
export interface ScanDocRequest {
  doc: string;
  /** The whole text: opens the document, or starts it over. */
  text?: string;
  /** One change, in the UTF-16 offsets CodeMirror gives. */
  edit?: { from: number; to: number; insert: string };
  /** Forget the document. */
  close?: boolean;
}

/** A whole-document answer: the service's opening answer, or its fallback. */
export type ScanWhole = ScanWire & { changed?: false };

/** An edit's answer when the engine rescanned a window and the client splices. */
export interface ScanChanged {
  changed: true;
  version: 1;
  text_length: number;
  /** Start of the changed stretch, in the old text's UTF-16 offsets. */
  head: number;
  /** One past its end, in the old text. */
  tail: number;
  /** The UTF-16 length change: what old facts from `tail` on move by. */
  shift: number;
  /** The window's own scan, offsets relative to the window. */
  window: ScanWire;
}

export type ScanDocAnswer = ScanWhole | ScanChanged;

// ------------------------------------------------------- the spliced facts
//
// A scan's fact lists are big and are not all read on the typing path: the
// delimiter list, the close pairs, the head records, the frames and the
// ranges. An edit shifts them, drops the stretch it replaced and inserts the
// window's own facts. Rebuilding those arrays on every keystroke is the work
// this avoids: a list is kept as a few *pieces* of immutable base arrays, each
// piece moved by a constant offset, so a splice is O(pieces) and no fact is
// copied until somebody materializes the list (#238).
//
// Each base array carries the index its questions need — its keys, a prefix
// maximum of its ends, and a range-maximum tree when a range is asked for — so
// "does this edit touch any fact" and "what is the widest fact crossing this
// line" are binary searches over a handful of pieces, not walks over every
// fact of the document. Walking was 22-108 ms per keystroke at 634 KB, and it
// grew with every unflattened knot of the chained descriptors this replaces.

interface IndexedBase {
  /** The item's start (or only) position, ascending. */
  readonly keys: number[];
  /** The item's end — a range's `to`, a closer's index, a head's `nameTo` — or its key for a point. */
  readonly ends: number[];
  /** The largest `end` in `[0, i]`; monotone. */
  readonly prefMax: number[];
  /** Range-maximum tree over `ends`, built on the first non-trivial range query. */
  tree: Float64Array | null;
  size: number;
}

interface FactBase<T> extends IndexedBase {
  readonly items: readonly T[];
}

interface Piece<T> {
  readonly base: FactBase<T>;
  /** The slice of the base's items this piece holds, `lo` inclusive. */
  readonly lo: number;
  /** One past the last item index in the base. */
  readonly hi: number;
  /** Added to every key and every end of this piece. */
  readonly delta: number;
}

/** A fact list as pieces of immutable base arrays; keys ascend across pieces. */
interface FactList<T> {
  readonly pieces: Piece<T>[];
  readonly count: number;
  readonly key: (t: T) => number;
  readonly end: (t: T) => number;
  readonly move: (t: T, by: number) => T;
}

type ListSource<T> = FactList<T> | readonly T[];

/** What the queries below read of a fact list: its pieces and their indexed bases. */
interface Indexed {
  readonly pieces: ReadonlyArray<{
    readonly base: IndexedBase;
    readonly lo: number;
    readonly hi: number;
    readonly delta: number;
  }>;
}

/** Pieces a list may hold before it is flattened into one base array. */
const MAX_PIECES = 96;

/** The index of a base array, built once and kept for as long as the array is. */
const BASES = new WeakMap<object, unknown>();

/**
 * How many facts the splice's questions have touched, since the last reset:
 * one per fact copied out of a piece, one per piece a query looked at. It is
 * the work a keystroke's answer costs before the facts are read, and the fence
 * that the typing path does not walk the document (read by
 * `scanincremental.test.mjs`).
 */
let FACT_VISITS = 0;

/** The work the splice's questions have done since the last reset. */
export function scanWorkCount(): number {
  return FACT_VISITS;
}

function baseOf<T>(items: readonly T[], key: (t: T) => number, end: (t: T) => number): FactBase<T> {
  const held = BASES.get(items);
  if (held !== undefined) return held as FactBase<T>;
  const n = items.length;
  const keys = new Array<number>(n);
  const ends = new Array<number>(n);
  const prefMax = new Array<number>(n);
  let max = -Infinity;
  for (let i = 0; i < n; i++) {
    const item = items[i];
    keys[i] = key(item);
    const e = end(item);
    ends[i] = e;
    if (e > max) max = e;
    prefMax[i] = max;
  }
  const base: FactBase<T> = { items, keys, ends, prefMax, tree: null, size: 0 };
  BASES.set(items, base);
  return base;
}

/** The first index in `[lo, hi)` whose key is not less than `x`. */
function lowerBoundIn(keys: readonly number[], x: number, lo: number, hi: number): number {
  let a = lo;
  let b = hi;
  while (a < b) {
    const mid = (a + b) >>> 1;
    if (keys[mid] < x) a = mid + 1;
    else b = mid;
  }
  return a;
}

function treeOf(base: IndexedBase): Float64Array {
  if (base.tree !== null) return base.tree;
  let size = 1;
  while (size < base.ends.length) size <<= 1;
  const tree = new Float64Array(2 * size);
  tree.fill(-Infinity);
  for (let i = 0; i < base.ends.length; i++) tree[size + i] = base.ends[i];
  for (let i = size - 1; i >= 1; i--) tree[i] = Math.max(tree[2 * i], tree[2 * i + 1]);
  base.size = size;
  base.tree = tree;
  return tree;
}

/** The largest `end` among base items `[lo, hi)`, or -Infinity. */
function rangeMax(base: IndexedBase, lo: number, hi: number): number {
  if (hi <= lo) return -Infinity;
  if (lo === 0) return base.prefMax[hi - 1];
  if (hi - lo <= 8) {
    let m = -Infinity;
    for (let i = lo; i < hi; i++) if (base.ends[i] > m) m = base.ends[i];
    return m;
  }
  const tree = treeOf(base);
  let m = -Infinity;
  let a = lo + base.size;
  let b = hi + base.size;
  while (a < b) {
    if (a & 1) m = Math.max(m, tree[a++]);
    if (b & 1) m = Math.max(m, tree[--b]);
    a >>= 1;
    b >>= 1;
  }
  return m;
}

/** The first index in `[lo, hi)` whose `end` is greater than `threshold`, or -1. */
function firstAbove(base: IndexedBase, lo: number, hi: number, threshold: number): number {
  if (hi - lo <= 8) {
    for (let i = lo; i < hi; i++) if (base.ends[i] > threshold) return i;
    return -1;
  }
  const tree = treeOf(base);
  const size = base.size;
  const descend = (node: number, nl: number, nr: number): number => {
    if (nr <= lo || hi <= nl || tree[node] <= threshold) return -1;
    if (nr - nl === 1) return nl < base.ends.length ? nl : -1;
    const mid = (nl + nr) >> 1;
    const left = descend(node * 2, nl, mid);
    return left >= 0 ? left : descend(node * 2 + 1, mid, nr);
  };
  return descend(1, 0, size);
}

/** One array as a fact list of one piece. */
function factsOf<T>(
  items: readonly T[],
  key: (t: T) => number,
  end: (t: T) => number,
  move: (t: T, by: number) => T,
): FactList<T> {
  const pieces: Piece<T>[] = items.length > 0 ? [{ base: baseOf(items, key, end), lo: 0, hi: items.length, delta: 0 }] : [];
  return { pieces, count: items.length, key, end, move };
}

/**
 * The list after `[head, tail)` is replaced by the window's own facts (in the
 * window's coordinates) and everything from `tail` on moves by `shift`.
 */
function spliceFacts<T>(
  prev: ListSource<T>,
  win: readonly T[],
  head: number,
  tail: number,
  shift: number,
  key: (t: T) => number,
  end: (t: T) => number,
  move: (t: T, by: number) => T,
): FactList<T> {
  const src = Array.isArray(prev) ? factsOf(prev as readonly T[], key, end, move) : (prev as FactList<T>);
  const left: Piece<T>[] = [];
  const right: Piece<T>[] = [];
  for (const p of src.pieces) {
    const keys = p.base.keys;
    const cutHead = lowerBoundIn(keys, head - p.delta, p.lo, p.hi);
    const cutTail = lowerBoundIn(keys, tail - p.delta, cutHead, p.hi);
    if (cutHead > p.lo) left.push({ base: p.base, lo: p.lo, hi: cutHead, delta: p.delta });
    if (cutTail < p.hi) right.push({ base: p.base, lo: cutTail, hi: p.hi, delta: p.delta + shift });
  }
  const pieces: Piece<T>[] = [];
  const push = (p: Piece<T>): void => {
    if (p.hi <= p.lo) return;
    const last = pieces[pieces.length - 1];
    if (last !== undefined && last.base === p.base && last.hi === p.lo && last.delta === p.delta) {
      pieces[pieces.length - 1] = { base: last.base, lo: last.lo, hi: p.hi, delta: last.delta };
    } else {
      pieces.push(p);
    }
  };
  for (const p of left) push(p);
  if (win.length > 0) push({ base: baseOf(win, key, end), lo: 0, hi: win.length, delta: head });
  for (const p of right) push(p);
  let count = 0;
  for (const p of pieces) count += p.hi - p.lo;
  const list: FactList<T> = { pieces, count, key, end, move };
  return pieces.length > MAX_PIECES ? factsOf(listOf(list), key, end, move) : list;
}

/** Every item of a list at its final offsets, materialized. */
function listOf<T>(src: ListSource<T>): T[] {
  if (Array.isArray(src)) return src as T[];
  const list = src as FactList<T>;
  FACT_VISITS += list.count;
  const out = new Array<T>(list.count);
  let at = 0;
  for (const p of list.pieces) {
    const items = p.base.items;
    const by = p.delta;
    if (by === 0) {
      for (let i = p.lo; i < p.hi; i++) out[at++] = items[i];
    } else {
      for (let i = p.lo; i < p.hi; i++) out[at++] = list.move(items[i], by);
    }
  }
  return out;
}

/** The largest end among the items whose key is less than `x`, or -Infinity. */
function maxEndBefore(list: Indexed, x: number): number {
  let best = -Infinity;
  FACT_VISITS += list.pieces.length;
  for (const p of list.pieces) {
    const k = lowerBoundIn(p.base.keys, x - p.delta, p.lo, p.hi);
    if (k <= p.lo) continue;
    const m = rangeMax(p.base, p.lo, k) + p.delta;
    if (m > best) best = m;
  }
  return best;
}

/** How many items have a key less than `x`. */
function countBefore(list: Indexed, x: number): number {
  let n = 0;
  FACT_VISITS += list.pieces.length;
  for (const p of list.pieces) n += lowerBoundIn(p.base.keys, x - p.delta, p.lo, p.hi) - p.lo;
  return n;
}

/**
 * The items whose key is less than `x` and whose end is more than `x - adj`:
 * the earliest start among them and the largest end, or null when there is
 * none. `adj` is 1 where a closer at the line boundary still counts as
 * crossing it.
 */
function crossAt(list: Indexed, x: number, adj: number): { earliest: number; latest: number } | null {
  let earliest = Infinity;
  let latest = -Infinity;
  FACT_VISITS += list.pieces.length;
  for (const p of list.pieces) {
    const k = lowerBoundIn(p.base.keys, x - p.delta, p.lo, p.hi);
    if (k <= p.lo) continue;
    const threshold = x - adj - p.delta;
    const m = rangeMax(p.base, p.lo, k);
    if (m <= threshold) continue;
    if (m + p.delta > latest) latest = m + p.delta;
    const i = firstAbove(p.base, p.lo, k, threshold);
    if (i >= 0 && p.base.keys[i] + p.delta < earliest) earliest = p.base.keys[i] + p.delta;
  }
  return latest === -Infinity ? null : { earliest, latest };
}

// The accessors each list kind reads, and the copy a move makes of an item.

const KEY_DELIM = (d: Delimiter): number => d.pos;
const MOVE_DELIM = (d: Delimiter, by: number): Delimiter => ({ ...d, pos: d.pos + by });
const KEY_PAIR = (p: [number, number]): number => p[0];
const END_PAIR = (p: [number, number]): number => p[1];
const MOVE_PAIR = (p: [number, number], by: number): [number, number] => [p[0] + by, p[1] + by];
const KEY_HEAD = (h: Head): number => h.from;
const END_HEAD = (h: Head): number => h.nameTo;
const MOVE_HEAD = (h: Head, by: number): Head => ({ ...h, from: h.from + by, nameFrom: h.nameFrom + by, nameTo: h.nameTo + by });
const KEY_RANGE = (r: { from: number }): number => r.from;
const END_RANGE = (r: { to: number }): number => r.to;
const MOVE_RANGE = <T extends { from: number; to: number }>(r: T, by: number): T =>
  ({ ...r, from: r.from + by, to: r.to + by });
const KEY_FRAME = (f: Frame): number => f.open;
const END_FRAME = (f: Frame): number => f.close;
const MOVE_FRAME = (f: Frame, by: number): Frame => ({ ...f, open: f.open + by, close: f.close + by });

/** The fact lists behind a wire: its own arrays wrapped, or the pieces a splice left. */
interface WireLists {
  delims?: FactList<Delimiter>;
  closes?: FactList<[number, number]>;
  heads?: FactList<Head>;
  comments?: FactList<Comment>;
  strictComments?: FactList<Comment>;
  raws?: FactList<Comment>;
  strings?: FactList<Group>;
  contentGroups?: FactList<Group>;
  frames?: FactList<Frame>;
}
const WIRE_LISTS = new WeakMap<ScanWire, WireLists>();

function listsOf(w: ScanWire): WireLists {
  let held = WIRE_LISTS.get(w);
  if (held === undefined) {
    held = {};
    WIRE_LISTS.set(w, held);
  }
  return held;
}

function delimsSrc(w: ScanWire): FactList<Delimiter> {
  const l = listsOf(w);
  return (l.delims ??= factsOf(w.delims, KEY_DELIM, KEY_DELIM, MOVE_DELIM));
}
function closesSrc(w: ScanWire): FactList<[number, number]> {
  const l = listsOf(w);
  return (l.closes ??= factsOf(w.closes, KEY_PAIR, END_PAIR, MOVE_PAIR));
}
function headsSrc(w: ScanWire): FactList<Head> {
  const l = listsOf(w);
  return (l.heads ??= factsOf(w.heads, KEY_HEAD, END_HEAD, MOVE_HEAD));
}
function commentsSrc(w: ScanWire): FactList<Comment> {
  const l = listsOf(w);
  return (l.comments ??= factsOf(w.comments, KEY_RANGE, END_RANGE, MOVE_RANGE<Comment>));
}
function strictCommentsSrc(w: ScanWire): FactList<Comment> {
  const l = listsOf(w);
  return (l.strictComments ??= factsOf(w.strictComments, KEY_RANGE, END_RANGE, MOVE_RANGE<Comment>));
}
function rawsSrc(w: ScanWire): FactList<Comment> {
  const l = listsOf(w);
  return (l.raws ??= factsOf(w.raws, KEY_RANGE, END_RANGE, MOVE_RANGE<Comment>));
}
function stringsSrc(w: ScanWire): FactList<Group> {
  const l = listsOf(w);
  return (l.strings ??= factsOf(w.strings, KEY_RANGE, END_RANGE, MOVE_RANGE<Group>));
}
function contentGroupsSrc(w: ScanWire): FactList<Group> {
  const l = listsOf(w);
  return (l.contentGroups ??= factsOf(w.contentGroups, KEY_RANGE, END_RANGE, MOVE_RANGE<Group>));
}
function framesSrc(w: ScanWire): FactList<Frame> {
  const l = listsOf(w);
  return (l.frames ??= factsOf(w.frames, KEY_FRAME, END_FRAME, MOVE_FRAME));
}

function spliceWire(old: ScanWire, win: ScanWire, head: number, tail: number, shift: number, textLength: number): ScanWire {
  const prev = listsOf(old);
  const delims = spliceFacts(prev.delims ??= factsOf(old.delims, KEY_DELIM, KEY_DELIM, MOVE_DELIM), win.delims, head, tail, shift, KEY_DELIM, KEY_DELIM, MOVE_DELIM);
  const closes = spliceFacts(prev.closes ??= factsOf(old.closes, KEY_PAIR, END_PAIR, MOVE_PAIR), win.closes, head, tail, shift, KEY_PAIR, END_PAIR, MOVE_PAIR);
  const heads = spliceFacts(prev.heads ??= factsOf(old.heads, KEY_HEAD, END_HEAD, MOVE_HEAD), win.heads, head, tail, shift, KEY_HEAD, END_HEAD, MOVE_HEAD);
  // Each list is taken from the old wire's pieces when it has them, and only
  // otherwise from its array — which the lazy getter there would build whole.
  const comments = spliceFacts(prev.comments ?? factsOf(old.comments, KEY_RANGE, END_RANGE, MOVE_RANGE<Comment>), win.comments, head, tail, shift, KEY_RANGE, END_RANGE, MOVE_RANGE<Comment>);
  const strictComments = spliceFacts(prev.strictComments ?? factsOf(old.strictComments, KEY_RANGE, END_RANGE, MOVE_RANGE<Comment>), win.strictComments, head, tail, shift, KEY_RANGE, END_RANGE, MOVE_RANGE<Comment>);
  const raws = spliceFacts(prev.raws ?? factsOf(old.raws, KEY_RANGE, END_RANGE, MOVE_RANGE<Comment>), win.raws, head, tail, shift, KEY_RANGE, END_RANGE, MOVE_RANGE<Comment>);
  const strings = spliceFacts(prev.strings ?? factsOf(old.strings, KEY_RANGE, END_RANGE, MOVE_RANGE<Group>), win.strings, head, tail, shift, KEY_RANGE, END_RANGE, MOVE_RANGE<Group>);
  const contentGroups = spliceFacts(prev.contentGroups ?? factsOf(old.contentGroups, KEY_RANGE, END_RANGE, MOVE_RANGE<Group>), win.contentGroups, head, tail, shift, KEY_RANGE, END_RANGE, MOVE_RANGE<Group>);
  const frames = spliceFacts(prev.frames ?? factsOf(old.frames, KEY_FRAME, END_FRAME, MOVE_FRAME), win.frames, head, tail, shift, KEY_FRAME, END_FRAME, MOVE_FRAME);
  const wire = { version: 1, text_length: textLength } as ScanWire;
  const lazy = <K extends keyof ScanWire>(name: K, build: () => ScanWire[K]): void => {
    Object.defineProperty(wire, name, {
      configurable: true,
      enumerable: true,
      get(this: ScanWire) {
        const value = build();
        Object.defineProperty(this, name, { configurable: true, enumerable: true, writable: true, value });
        return value;
      },
    });
  };
  lazy("delims", () => listOf(delims));
  lazy("comments", () => listOf(comments));
  lazy("strictComments", () => listOf(strictComments));
  lazy("raws", () => listOf(raws));
  lazy("strings", () => listOf(strings));
  lazy("contentGroups", () => listOf(contentGroups));
  lazy("closes", () => listOf(closes));
  lazy("heads", () => listOf(heads));
  lazy("frames", () => listOf(frames));
  WIRE_LISTS.set(wire, { delims, closes, heads, comments, strictComments, raws, strings, contentGroups, frames });
  return wire;
}

/**
 * The scan the engine last answered for the open document — one slot, not
 * subject to the four-entry snippet cache: a title or a note's words scanned
 * between two keystrokes must not evict the document and send the next
 * synchronous `scan(doc)` back to a whole-document lex.
 */
let INSTALLED: Scan | null = null;

/** Remember an engine answer for a text, so `scan(text)` finds it without lexing. */
function rememberScan(scan: Scan): void {
  INSTALLED = scan;
  CACHE.push(scan);
  if (CACHE.length > CACHE_SIZE) CACHE.shift();
  if (scan.text.length >= INCREMENTAL_FROM) RESUME = scan;
}

/** Install a whole wire answer as the scan of `text`, and remember it. */
export function installScan(text: string, wire: ScanWire, remember = true): Scan {
  const scan = hydrateScan(text, wire);
  if (remember) rememberScan(scan);
  return scan;
}

/** The scan already held for `text`, or null. Never lexes. */
export function cachedScan(text: string): Scan | null {
  if (INSTALLED?.text === text) return INSTALLED;
  for (const s of CACHE) if (s.text === text) return s;
  return null;
}

/**
 * Apply one changed-window answer to the previous scan of the document,
 * splicing the facts and reusing the nodes outside the window: the client's
 * half of the stateful `scan` service. Null when the previous scan did not
 * come from the engine (no wire facts to splice) or the answer does not fit
 * the new text.
 */
export function applyScanEdit(old: Scan, answer: ScanChanged, newText: string, remember = true): Scan | null {
  const fresh = spliceScan(old, answer, newText);
  if (fresh && remember) rememberScan(fresh);
  return fresh;
}

/** One run of source nodes, moved by a constant offset, in a spliced scan. */
interface NodePiece {
  readonly src: readonly Node[];
  /** The half-open range of `src` this piece covers. */
  lo: number;
  hi: number;
  /** Added to every position inside the source nodes. */
  readonly offset: number;
}

/** Scans whose node list is still a list of pieces rather than one array. */
const NODE_PIECES = new WeakMap<Scan, NodePiece[]>();
/** Moved copies already made for a partial reader of one scan. */
const NODE_CACHE = new WeakMap<Scan, Map<Node, Node>>();

/** The pieces of a scan, or one whole piece for a scan still in one array. */
function basePieces(scan: Scan): NodePiece[] {
  const held = NODE_PIECES.get(scan);
  return held ?? [{ src: scan.nodes, lo: 0, hi: scan.nodes.length, offset: 0 }];
}

function pushPiece(out: NodePiece[], piece: NodePiece): void {
  if (piece.hi <= piece.lo) return;
  const last = out[out.length - 1];
  if (last && last.src === piece.src && last.offset === piece.offset && last.hi === piece.lo) {
    last.hi = piece.hi;
    return;
  }
  out.push({ src: piece.src, lo: piece.lo, hi: piece.hi, offset: piece.offset });
}

/** Where in a piece's source the first node at or after `at` (new coordinates) lies. */
function pieceBound(piece: NodePiece, at: number): number {
  let lo = piece.lo;
  let hi = piece.hi;
  while (lo < hi) {
    const mid = (lo + hi) >>> 1;
    if (piece.src[mid].from + piece.offset < at) lo = mid + 1;
    else hi = mid;
  }
  return lo;
}

/** The node pieces after replacing `[head, tail)` and moving the tail by `shift`. */
function spliceNodePieces(old: NodePiece[], head: number, tail: number, shift: number, mid: Node[]): NodePiece[] {
  const out: NodePiece[] = [];
  for (const piece of old) {
    const cut = pieceBound(piece, head);
    if (cut > piece.lo) pushPiece(out, { src: piece.src, lo: piece.lo, hi: cut, offset: piece.offset });
  }
  if (mid.length) pushPiece(out, { src: mid, lo: 0, hi: mid.length, offset: 0 });
  for (const piece of old) {
    const cut = pieceBound(piece, tail);
    if (piece.hi > cut) pushPiece(out, { src: piece.src, lo: cut, hi: piece.hi, offset: piece.offset + shift });
  }
  return out;
}

/** The moved forest, materialized in one pass and linked as `contain` would. */
function materializeNodes(pieces: NodePiece[]): { nodes: Node[]; roots: Node[] } {
  const nodes: Node[] = [];
  const bySource = new Map<Node, Node>();
  for (const piece of pieces) {
    for (let i = piece.lo; i < piece.hi; i++) {
      const src = piece.src[i];
      const node = piece.offset === 0 ? src : moveNode(src, piece.offset);
      bySource.set(src, node);
      nodes.push(node);
    }
  }
  for (const piece of pieces) {
    if (piece.offset === 0) continue;
    for (let i = piece.lo; i < piece.hi; i++) {
      const src = piece.src[i];
      const node = bySource.get(src)!;
      node.parent = src.parent ? bySource.get(src.parent) ?? null : null;
      node.depth = src.depth;
      node.children = [];
      for (const child of src.children) {
        const moved = bySource.get(child);
        if (moved) node.children.push(moved);
      }
      if (src.cells !== undefined) {
        node.cells = [];
        for (const cell of src.cells) {
          const moved = bySource.get(cell);
          if (moved) node.cells.push(moved);
        }
      }
    }
  }
  const roots = nodes.filter((n) => n.parent === null);
  return { nodes, roots };
}

/** Install a spliced node list lazily: `nodes` and `roots` materialize on first read. */
function holdNodePieces(scan: Scan, pieces: NodePiece[]): void {
  NODE_PIECES.set(scan, pieces);
  let ready = false;
  const build = (): void => {
    if (ready) return;
    ready = true;
    const whole = materializeNodes(pieces);
    Object.defineProperty(scan, "nodes", { configurable: true, enumerable: true, writable: true, value: whole.nodes });
    Object.defineProperty(scan, "roots", { configurable: true, enumerable: true, writable: true, value: whole.roots });
  };
  Object.defineProperty(scan, "nodes", {
    configurable: true,
    enumerable: true,
    get() {
      build();
      return scan.nodes;
    },
  });
  Object.defineProperty(scan, "roots", {
    configurable: true,
    enumerable: true,
    get() {
      build();
      return scan.roots;
    },
  });
}

/** The piece a source node came from, or null. */
function sourcePiece(pieces: NodePiece[], node: Node): NodePiece | null {
  for (const piece of pieces) {
    if (piece.hi <= piece.lo) continue;
    const first = piece.src[piece.lo];
    const last = piece.src[piece.hi - 1];
    if (node.from < first.from || node.from > last.from) continue;
    let lo = piece.lo;
    let hi = piece.hi;
    while (lo < hi) {
      const mid = (lo + hi) >>> 1;
      if (piece.src[mid].from < node.from) lo = mid + 1;
      else hi = mid;
    }
    for (let i = Math.max(piece.lo, lo - 2); i < Math.min(piece.hi, lo + 3); i++) {
      if (piece.src[i] === node) return piece;
    }
  }
  return null;
}

/** One source node in the new coordinates, copied only when its piece moved. */
function nodeFromPiece(scan: Scan, pieces: NodePiece[], src: Node, cache: Map<Node, Node>): Node {
  const hit = cache.get(src);
  if (hit) return hit;
  const piece = sourcePiece(pieces, src);
  if (!piece || piece.offset === 0) {
    cache.set(src, src);
    return src;
  }
  const node = moveNode(src, piece.offset);
  cache.set(src, node);
  node.parent = src.parent ? nodeFromPiece(scan, pieces, src.parent, cache) : null;
  node.depth = src.depth;
  let children: Node[] | null = null;
  Object.defineProperty(node, "children", {
    configurable: true,
    enumerable: true,
    get() {
      if (!children) children = src.children.map((child) => nodeFromPiece(scan, pieces, child, cache));
      return children;
    },
    set(value: Node[]) {
      children = value;
    },
  });
  if (src.cells !== undefined) {
    let cells: Node[] | null = null;
    Object.defineProperty(node, "cells", {
      configurable: true,
      enumerable: true,
      get() {
        if (!cells) cells = src.cells!.map((cell) => nodeFromPiece(scan, pieces, cell, cache));
        return cells;
      },
      set(value: Node[]) {
        cells = value;
      },
    });
  }
  return node;
}

function nodeCache(scan: Scan): Map<Node, Node> {
  let cache = NODE_CACHE.get(scan);
  if (!cache) {
    cache = new Map();
    NODE_CACHE.set(scan, cache);
  }
  return cache;
}

interface PiecePosition {
  piece: number;
  index: number;
}

/** Position of the first node at or after `at`, in document order. */
function firstNodeAtOrAfter(pieces: NodePiece[], at: number): PiecePosition {
  let lo = 0;
  let hi = pieces.length;
  while (lo < hi) {
    const mid = (lo + hi) >>> 1;
    const piece = pieces[mid];
    const last = piece.src[piece.hi - 1].from + piece.offset;
    if (last < at) lo = mid + 1;
    else hi = mid;
  }
  if (lo >= pieces.length) return { piece: pieces.length, index: 0 };
  const piece = pieces[lo];
  return { piece: lo, index: pieceBound(piece, at) };
}

/** The node before a position, across pieces, or null. */
function nodeBefore(pieces: NodePiece[], at: PiecePosition): PiecePosition | null {
  if (at.piece >= pieces.length) {
    for (let p = pieces.length - 1; p >= 0; p--) {
      if (pieces[p].hi > pieces[p].lo) return { piece: p, index: pieces[p].hi - 1 };
    }
    return null;
  }
  if (at.index > pieces[at.piece].lo) return { piece: at.piece, index: at.index - 1 };
  for (let p = at.piece - 1; p >= 0; p--) {
    if (pieces[p].hi > pieces[p].lo) return { piece: p, index: pieces[p].hi - 1 };
  }
  return null;
}

/** The nodes whose calls begin in `[from, to)`, in document order. */
export function nodesBetween(scan: Scan, from: number, to: number): Node[] {
  const pieces = NODE_PIECES.get(scan);
  if (!pieces) {
    return scan.nodes.slice(lowerBound(scan.nodes, from, (n) => n.from), lowerBound(scan.nodes, to, (n) => n.from));
  }
  const cache = nodeCache(scan);
  const out: Node[] = [];
  const start = firstNodeAtOrAfter(pieces, from);
  let pi = start.piece;
  let index = start.index;
  while (pi < pieces.length) {
    const piece = pieces[pi];
    while (index < piece.hi) {
      const src = piece.src[index];
      if (src.from + piece.offset >= to) return out;
      out.push(nodeFromPiece(scan, pieces, src, cache));
      index++;
    }
    pi++;
    index = pi < pieces.length ? pieces[pi].lo : 0;
  }
  return out;
}

/**
 * The frames whose openers stand in `[from, to)`, in document order, at their
 * final offsets.
 *
 * For whoever keeps an index over the frames (the tag nesting) and only needs
 * to look at the stretch an edit reached rather than materialize every frame.
 */
export function framesBetween(scan: Scan, from: number, to: number): Frame[] {
  const wire = wireOf(scan);
  if (!wire) return scan.frames.filter((f) => f.open >= from && f.open < to);
  const list = framesSrc(wire);
  const out: Frame[] = [];
  for (const p of list.pieces) {
    const lo = lowerBoundIn(p.base.keys, from - p.delta, p.lo, p.hi);
    const hi = lowerBoundIn(p.base.keys, to - p.delta, lo, p.hi);
    for (let i = lo; i < hi; i++) out.push(p.delta === 0 ? p.base.items[i] : list.move(p.base.items[i], p.delta));
  }
  return out;
}

/** Visit every node of a scan with the offset its piece carries. */
export function forEachScanNode(scan: Scan, visit: (node: Node, shift: number) => void): void {
  const pieces = NODE_PIECES.get(scan);
  if (!pieces) {
    for (const node of scan.nodes) visit(node, 0);
    return;
  }
  for (const piece of pieces) {
    for (let i = piece.lo; i < piece.hi; i++) visit(piece.src[i], piece.offset);
  }
}

function spliceScan(old: Scan, answer: ScanChanged, newText: string): Scan | null {
  const oldWire = wireOf(old);
  if (!oldWire || answer.version !== 1 || answer.text_length !== newText.length) return null;
  const { head, tail, shift } = answer;
  const win = answer.window;
  if (!win || win.version !== 1 || win.text_length !== tail - head + shift) return null;
  if (!(head >= 0 && head <= tail && tail <= oldWire.text_length)) return null;
  if (oldWire.text_length + shift !== newText.length) return null;
  // Every fact list except the frames is kept as a lazy splice descriptor: an
  // edit shifts the untouched facts, drops the stretch it replaced and puts
  // the window's facts in its place, and the arrays are built only if somebody
  // reads them (#238).
  const newWire = spliceWire(oldWire, win, head, tail, shift, newText.length);
  // The window's own close pairs are all a window node can close against: the
  // window was widened until no fact of the old scan crossed its edges.
  const winCloses = new Map<number, number>();
  for (const [o, c] of win.closes) winCloses.set(o + head, c + head);

  // Nodes: none crosses a window boundary the engine called safe, so the three
  // runs are three forests and the window's heads are the only new nodes.
  //
  // The tail is kept as pieces with a shared offset, not copied node by node:
  // a prose keystroke in the middle of the sefer shifts about 7,700 calls, and
  // allocating a moved copy of every one of them (plus its body groups and
  // child list) was the largest cost left in the carry. A reader that only
  // needs a window (the drawing's stretch, the fold gutter, syntax colouring,
  // bidi) gets the few nodes it asks for; a reader that asks for `scan.nodes`
  // still gets the whole moved forest, materialized once.
  const mid = win.heads.map((h) => buildNode(newText, h.from + head, h.nameFrom + head, h.nameTo + head, h.hash, h.ctx, winCloses));
  contain(mid, []);
  tableParts(newText, mid);
  const pieces = spliceNodePieces(basePieces(old), head, tail, shift, mid);
  const fresh: Scan = {
    nodes: [],
    roots: [],
    comments: [],
    recoveryComments: [],
    delims: [],
    raws: [],
    strings: [],
    contentGroups: [],
    byStart: new Map(),
    closes: new Map(),
    frames: [],
    text: newText,
  };
  const lazyField = <T>(key: string, build: () => T): void => {
    Object.defineProperty(fresh, key, {
      configurable: true,
      enumerable: true,
      get(this: Scan) {
        const built = build();
        Object.defineProperty(this, key, { configurable: true, enumerable: true, writable: true, value: built });
        return built;
      },
    });
  };
  const w = newWire;
  lazyField("delims", () => listOf(delimsSrc(w)));
  lazyField("comments", () => listOf(strictCommentsSrc(w)));
  lazyField("recoveryComments", () => listOf(commentsSrc(w)));
  lazyField("raws", () => listOf(rawsSrc(w)));
  lazyField("strings", () => listOf(stringsSrc(w)));
  lazyField("contentGroups", () => listOf(contentGroupsSrc(w)));
  lazyField("closes", () => {
    const built = new Map<number, number>();
    for (const [o, c] of listOf(closesSrc(w))) built.set(o, c);
    return built;
  });
  lazyField("frames", () => listOf(framesSrc(w)));
  holdNodePieces(fresh, pieces);
  demandByStart(fresh);
  WIRE_OF.set(fresh, newWire);
  let mark = MARK_OF.get(old);
  if (!mark) MARK_OF.set(old, (mark = {}));
  EDIT_OF.set(fresh, { was: mark, head, tail: Math.min(tail, oldWire.text_length), delta: shift });
  return fresh;
}

/** One change, in the coordinates of the text before it. */
export interface ScanChange {
  from: number;
  to: number;
  insert: string;
}

const PROSE_INSERT = /^[\p{L}\p{M}\p{N}\s.,;:!?'‘’“”„–—׳״%-]*$/u;
const WORD_CHAR = /[\p{L}\p{M}\p{N}_-]/u;
const MARKUP_CHAR = /[#`\\/"'()[\]{}:*_@<>=~$|]/;

/** Whether a fact of `wire`, or a call, touches the stretch an edit changes. */
function editTouchesMarkup(wire: ScanWire, scan: Scan, a: number, b: number): boolean {
  // A fact touches the edit when it starts before the edit's end and ends after
  // its start; an insertion (`a === b`) touches only a fact that strictly
  // contains the point. Both are one question of a list's index: the largest
  // end of the facts starting before `b`. This used to walk every fact of the
  // document on every keystroke.
  const overlaps = (list: Indexed): boolean => maxEndBefore(list, b) > a;
  if (overlaps(commentsSrc(wire))) return true;
  if (overlaps(strictCommentsSrc(wire))) return true;
  if (overlaps(rawsSrc(wire))) return true;
  if (overlaps(stringsSrc(wire))) return true;
  if (overlaps(contentGroupsSrc(wire))) return true;
  if (overlaps(framesSrc(wire))) return true;
  if (overlaps(closesSrc(wire))) return true;
  if (overlaps(headsSrc(wire))) return true;
  const touches = (s: number, e: number): boolean => (a === b ? s < a && e > a : s < b && e > a);
  for (const n of nodesAcross(scan, a, b)) if (touches(n.from, n.to)) return true;
  // Only a replacement or deletion looks inside the delimiter list: a point,
  // counted on either side of the stretch the edit replaces.
  if (a !== b) {
    const delims = delimsSrc(wire);
    if (countBefore(delims, b) - countBefore(delims, a + 1) > 0) return true;
  }
  return false;
}

/**
 * Carry the held scan across plain prose edits before the engine's answer
 * lands -- the keystroke between answers, as `notes.ts::carryIndex` does for
 * the note index. True when the shifted scan was installed for `after`.
 *
 * Only an edit whose text and neighbours are prose, and which no fact of the
 * scan touches, is carried: a `#`, a bracket, a fence, a comment or an edit
 * inside a group is left for the engine's answer.
 */
export function carryScan(before: string, edits: readonly ScanChange[], after: string): boolean {
  let current = before;
  let scan = cachedScan(before);
  if (!scan) return false;
  for (let i = 0; i < edits.length; i++) {
    const { from: a, to: b, insert } = edits[i];
    if (a > b || b > current.length) return false;
    if (!PROSE_INSERT.test(insert) || !PROSE_INSERT.test(current.slice(a, b))) return false;
    if (MARKUP_CHAR.test((current[a - 1] ?? "") + (current[b] ?? ""))) return false;
    let lo = a;
    while (lo > 0 && WORD_CHAR.test(current[lo - 1] ?? "")) lo--;
    let hi = b;
    while (hi < current.length && WORD_CHAR.test(current[hi] ?? "")) hi++;
    if (current[lo - 1] === "#" || "[(.".includes(current[hi] ?? " ")) return false;
    const wire = wireOf(scan);
    if (!wire || editTouchesMarkup(wire, scan, a, b)) return false;
    const next = i === edits.length - 1 ? after : current.slice(0, a) + insert + current.slice(b);
    if (i === edits.length - 1 && next.length !== current.length - (b - a) + insert.length) return false;
    const delta = insert.length - (b - a);
    const empty: ScanWire = {
      version: 1,
      text_length: insert.length,
      delims: [],
      comments: [],
      strictComments: [],
      raws: [],
      strings: [],
      contentGroups: [],
      closes: [],
      heads: [],
      frames: [],
    };
    const answer: ScanChanged = { changed: true, version: 1, text_length: next.length, head: a, tail: b, shift: delta, window: empty };
    const fresh = spliceScan(scan, answer, next);
    if (!fresh) return false;
    CARRIED_SCAN.add(fresh);
    scan = fresh;
    current = next;
  }
  if (current !== after) return false;
  rememberScan(scan);
  return true;
}

// ----------------------------------------------------------------- assembly

function skipSpaceTab(text: string, i: number): number {
  const n = text.length;
  while (i < n) {
    const c = text.charCodeAt(i);
    if (c !== 0x20 && c !== 0x09) break;
    i++;
  }
  return i;
}

/**
 * Split an argument list at its top-level commas.
 *
 * Depth- and string-aware through the same rules as the scan, so a cell body
 * full of commas and a `יישור: (left, right)` both survive.
 */
export function splitArgs(text: string, from: number, to: number): Group[] {
  return splitArgsRaw(text, from, to).filter((g) => text.slice(g.from, g.to).trim() !== "");
}

/**
 * The same split, keeping empty segments.
 *
 * A trailing comma is idiomatic Typst (`#רשימה(פריט[א],)`), so an empty final
 * segment is normal and most callers want it dropped. `deferred.ts` does not:
 * it rewrites one argument of a call in place and needs every segment's real
 * position, including the blank ones it is going to write into.
 */
export function splitArgsRaw(text: string, from: number, to: number): Group[] {
  const out: Group[] = [];
  let start = from;
  walkArgs(text, from, to, (i, c) => {
    if (c !== ",") return false;
    out.push({ from: start, to: i });
    start = i + 1;
    return false;
  });
  out.push({ from: start, to });
  return out;
}

/**
 * The index of the `:` that makes this argument a named one, or -1.
 *
 * Top level only: `יישור: (left, right)` names one argument, and the colon
 * inside a nested group names nothing.
 */
export function topLevelColon(text: string, from: number, to: number): number {
  let found = -1;
  walkArgs(text, from, to, (i, c) => {
    if (c !== ":") return false;
    found = i;
    return true; // stop
  });
  return found;
}

/**
 * Walk `[from, to)` at argument-list top level, calling `visit` on each
 * character that is neither nested, quoted, escaped nor commented.
 *
 * The shared body of every "split this argument list" routine in `src/`. There
 * were four of them in `styles.ts` alone — none of which the survey that
 * started this work counted — plus one in `table.ts`, one in `deferred.ts` and
 * one here, and all four of the `styles.ts` ones opened a string on any `"`
 * including inside a `[…]` body, where Typst does not.
 */
function walkArgs(
  text: string,
  from: number,
  to: number,
  visit: (i: number, ch: string) => boolean,
): void {
  let depth = 0;
  let ctx: Ctx = "code";
  const stack: Ctx[] = [];
  // Local, because this walk starts mid-document: a `)` here may close a group
  // that opened before `from`, and then there is no opener to skip back over.
  // `headBefore` answers `NO_HEAD` for that, which in code mode changes nothing.
  // Its own `closer → opener` table, over its own range: absolute positions
  // minus `from`, because this walk starts mid-document and a table's argument
  // list can end a half-megabyte into the file. `Math.max` because a caller with
  // a reversed range gets an empty walk rather than a `RangeError` from the
  // length, which is what the map this replaced would have done.
  const openAt = new Int32Array(Math.max(0, to - from + 1));
  const opens: number[] = [];
  for (let i = from; i < to; i++) {
    const c = text[i];
    if (c === "/" && (text[i + 1] === "/" || text[i + 1] === "*")) {
      if (text[i + 1] === "/" && text[i - 1] !== ":") {
        const nl = text.indexOf("\n", i);
        i = (nl < 0 || nl > to ? to : nl) - 1;
        continue;
      }
      if (text[i + 1] === "*") {
        const end = text.indexOf("*/", i + 2);
        i = (end < 0 || end + 2 > to ? to : end + 2) - 1;
        continue;
      }
    }
    if (ctx === "content" && c === "\\") {
      i++;
      continue;
    }
    if (ctx === "code" && c === '"') {
      let j = i + 1;
      while (j < to && text[j] !== '"') j += text[j] === "\\" ? 2 : 1;
      i = j;
      continue;
    }
    if (c === "(" || c === "[" || c === "{") {
      stack.push(ctx);
      // The same `(` rule the lexer applies, for the same reason: an argument
      // list holding `פריט[דברי (רש"י) כאן]` used to put everything after the
      // parenthesis into code mode, where the gershayim opened a string and the
      // commas inside it stopped separating arguments — so `splitArgs` merged
      // two list items into one.
      ctx =
        c === "["
          ? "content"
          : ctx === "code" || headBefore(text, i, openAt, from).hash
            ? "code"
            : ctx;
      opens.push(i);
      depth++;
    } else if (c === ")" || c === "]" || c === "}") {
      if (depth > 0) {
        depth--;
        ctx = stack.pop() ?? "code";
        const open = opens.pop();
        if (open != null) openAt[i - from] = open + 1;
      } else if (visit(i, c)) return; // closes the list this walk started in
    } else if (depth === 0) {
      if (visit(i, c)) return;
    }
  }
}

/** Trim a range down to the text inside it, whitespace excluded. */
function trimmed(text: string, g: Group): Group {
  let { from, to } = g;
  while (from < to && /\s/.test(text[from])) from++;
  while (to > from && /\s/.test(text[to - 1])) to--;
  return { from, to };
}

interface AssemblyLex {
  comments: Comment[];
  raws: Comment[];
  strings: Group[];
  contentGroups: Group[];
  closes: Map<number, number>;
  heads: Head[];
  frames: Frame[];
}

/** What assembly asks of the close pairs: opener position to closer position. */
interface Closes {
  get(open: number): number | undefined;
}

interface ArgFacts {
  closes: Closes;
  ignored: Map<number, number>;
}

/** Prepared once for all calls; a nested body is one lookup, not another walk. */
function argumentFacts(
  facts: { comments: Comment[]; raws: Comment[]; strings: Group[]; closes: Closes },
  length: number,
): ArgFacts {
  const ignored = new Map<number, number>();
  for (const g of facts.comments) ignored.set(g.from, g.to);
  for (const g of facts.raws) ignored.set(g.from, g.to);
  for (const g of facts.strings) ignored.set(g.from - 1, Math.min(length, g.to + 1));
  return { closes: facts.closes, ignored };
}

function splitArgsFromFacts(text: string, from: number, to: number, facts: ArgFacts): Group[] {
  const out: Group[] = [];
  let depth = 0;
  let start = from;
  for (let i = from; i < to; i++) {
    const ignoredEnd = facts.ignored.get(i);
    if (ignoredEnd !== undefined) {
      i = Math.min(to, ignoredEnd) - 1;
      continue;
    }
    const close = facts.closes.get(i);
    if (close !== undefined && close < to) { i = close; continue; }
    // Unpaired groups can occur inside a call with balanced outer delimiters.
    // Keep the argument walk's pop-on-any-closer behavior for those groups.
    if ("[({".includes(text[i])) depth++;
    else if ("])}".includes(text[i])) depth = Math.max(0, depth - 1);
    else if (depth === 0 && text[i] === ",") {
      out.push({ from: start, to: i });
      start = i + 1;
    }
  }
  out.push({ from: start, to });
  return out.filter((g) => text.slice(g.from, g.to).trim() !== "");
}

/**
 * What a name *is*, decided once per distinct name rather than once per node.
 *
 * The ladder below used to run against the node: `NOT_HEADINGS.has`, then three
 * `Record` reads, then three `Set.has` calls, then `CELL_KINDS` — up to eight
 * hash lookups for a single `#תא`, on a document where `הערה` and `פריט` and
 * `תא` are each written thousands of times. A sefer has a vocabulary of dozens
 * of command names and 15,390 nodes, so the answer for a name cannot change
 * inside a document, and it cannot change between documents either: every table
 * this reads is a module constant with no writer. Profiling at 1,000 pages put
 * the ladder at **4.5% of the whole scan**, most of it in those lookups.
 *
 * The tables stay exactly where they were, exported and documented; this only
 * remembers what they said. `role: "other"` is the memo of "nothing here
 * matches", which is the common case for a span or a `#ברכה`.
 */
interface Kind {
  role: Role;
  /** Heading level, for a heading whose level is fixed or implied by the name. */
  level?: number;
  levelFixed?: boolean;
  listKind?: ListKind;
  header?: boolean;
  merge?: boolean;
}

const KINDS = new Map<string, Kind>();

function kindOf(name: string): Kind {
  const hit = KINDS.get(name);
  if (hit) return hit;
  const kind = decide(name);
  KINDS.set(name, kind);
  return kind;
}

function decide(name: string): Kind {
  // `#שער` is not a heading, and that is a decision rather than an omission.
  if (NOT_HEADINGS.has(name)) return { role: "other" };

  const fixed = FIXED_HEADINGS[name];
  if (fixed != null) return { role: "heading", level: fixed, levelFixed: true };

  const named = NAMED_HEADINGS[name];
  if (named != null) return { role: "heading", level: named, levelFixed: false };

  if (GENERIC_HEADINGS.has(name)) return { role: "heading", levelFixed: false };

  const listKind = LIST_KINDS[name];
  if (listKind) return { role: "list", listKind };

  if (ITEM_NAMES.has(name)) return { role: "item" };
  if (TABLE_NAMES.has(name)) return { role: "table" };

  const cell = CELL_KINDS[name];
  if (cell) return { role: "cell", header: cell.header, merge: cell.merge };

  return { role: "other" };
}

function classify(text: string, node: Node, closes: Closes, facts?: ArgFacts): void {
  const kind = kindOf(node.name);

  if (kind.role === "other") return;

  if (kind.role === "heading" && kind.level != null && kind.levelFixed) {
    node.role = "heading";
    node.level = kind.level;
    node.levelFixed = true;
    // `#סימן("א", [דיני תפילה])` — the words are in the content argument, not in
    // a body, which is why an outline built from `[…]` groups on the line found
    // the title and an editing model built from `#name[…]` found nothing at all.
    node.titleGroups = node.args
      ? (facts ? splitArgsFromFacts(text, node.args.from, node.args.to, facts) : splitArgs(text, node.args.from, node.args.to))
          .map((g) => trimmed(text, g))
          .filter((g) => text[g.from] === "[")
          .map((g) => ({ from: g.from + 1, to: g.to - 1 }))
      : [];
    if (node.titleGroups.length === 0 && node.bodies.length) node.titleGroups = node.bodies;
    return;
  }

  if (kind.role === "heading") {
    node.role = "heading";
    // A generic `#כותרת(רמה: 2)[…]` carries its level in the argument; a named
    // one carries it in the table. Both are the heading the writer asked for.
    const m = kind.level == null && node.args ? LEVEL_ARG.exec(text.slice(node.args.from, node.args.to)) : null;
    node.level = kind.level ?? (m ? Math.max(1, parseInt(m[1], 10)) : 1);
    node.levelFixed = false;
    node.titleGroups = node.bodies.slice(0, 1);
    return;
  }

  if (kind.role === "list") {
    node.role = "list";
    node.listKind = kind.listKind;
    return;
  }

  if (kind.role === "item") {
    node.role = "item";
    return;
  }

  if (kind.role === "table") {
    node.role = "table";
    readColumns(text, node, closes, facts);
    return;
  }

  // `#מיזוג(2)[…]` — the span is the one positional argument.
  node.role = "cell";
  node.header = kind.header ?? false;
  let span = 1;
  if (kind.merge && node.args) {
    const m = /^\s*(\d+)\s*$/.exec(text.slice(node.args.from, node.args.to));
    if (m) span = Math.max(1, parseInt(m[1], 10));
  }
  node.span = span;
}

/**
 * A table's declared width, in either of the two forms Typst accepts.
 *
 * `columns:` takes a count *or* a list of track sizes, and the engine passes the
 * argument straight through — so `#טבלה(עמודות: (2fr, 1fr, 1fr))` has always
 * rendered as three columns. Two readers only understood `\d+`: prose mode drew
 * it as a two-column grid, and one ribbon click on `table.widerColumn` — which
 * is the control that *produces* a track list — rewrote a three-column table as
 * `עמודות: 2` with the cells reflowed into the wrong rows.
 */
function readColumns(text: string, node: Node, closes: Closes, facts?: ArgFacts): void {
  node.cols = 2;
  node.widths = null;
  if (!node.args) return;
  const args = text.slice(node.args.from, node.args.to);
  const m = COLS_ARG.exec(args);
  if (!m) return;
  const valueAt = node.args.from + m.index + m[0].length;
  node.colsArg = { from: node.args.from + m.index + (m[0].length - m[0].trimStart().length), to: valueAt };
  if (text[valueAt] === "(") {
    const shut = closes.get(valueAt);
    if (shut == null) return;
     const widths = (facts ? splitArgsFromFacts(text, valueAt + 1, shut, facts) : splitArgs(text, valueAt + 1, shut)).filter((g) => text.slice(g.from, g.to).trim() !== "").map((g) => text.slice(g.from, g.to).trim());
    if (widths.length) {
      node.widths = widths;
      node.cols = widths.length;
    }
    return;
  }
  const digits = /^\d+/.exec(text.slice(valueAt));
  if (digits) node.cols = Math.max(1, parseInt(digits[0], 10));
}

/**
 * Scan a document once.
 *
 * The result is a flat list in document order (outermost first), a root list,
 * and the comment and string regions the scan resolved on the way. Every
 * consumer in `src/` reads this and nothing else.
 *
 * Memoised, and that is not an optimisation detail — it is what makes "one
 * scan" true at runtime rather than only in the source. Prose mode, the notes
 * pane, the ribbon's eighteen table controls and the spell checker all answer
 * questions about the same document within one keystroke; each calling `scan`
 * for itself would be the old duplication with a nicer spelling and a bigger
 * bill. A handful of entries covers a keystroke and the speculative healed copy
 * compiled beside it.
 */
export function scan(text: string): Scan {
  return scanBy(text);
}

/** One whole-document scan through the wasm lexer, or a thrown error. */
function scanThroughWasm(text: string): Scan {
  const fresh = readLexWasm(text, (image) => scanFromImage(text, image));
  if (fresh === null) {
    throw new Error(`the lexer module could not scan the text: ${lexWasmError() ?? "not installed"}`);
  }
  return fresh;
}

function scanBy(text: string): Scan {
  if (INSTALLED?.text === text) {
    if (text.length >= INCREMENTAL_FROM) RESUME = INSTALLED;
    return INSTALLED;
  }
  for (let i = 0; i < CACHE.length; i++) {
    if (CACHE[i].text === text) {
      // Most-recent last, so the eviction below drops the coldest entry.
      const hit = CACHE.splice(i, 1)[0];
      CACHE.push(hit);
      if (text.length >= INCREMENTAL_FROM) RESUME = hit;
      return hit;
    }
  }
  // An edit of the text just held: carry the facts across the changed stretch
  // before falling back to a whole-document scan. The mirror does the same on
  // each update; doing it here as well keeps a reader that asks between the
  // keystroke and the plugin's update on the carried splice rather than on a
  // whole scan.
  if (INSTALLED && INSTALLED.text !== text) {
    const before = INSTALLED.text;
    const edit = editOf(before, text);
    if (edit !== null && carryScan(before, [edit], text)) {
      const carried = cachedScan(text);
      if (carried) return carried;
    }
  }
  // The engine's stateful scan owns the document's answer (#238): the mirror
  // installs what the engine answered (or the splice carried across the
  // keystroke). What is left for a text no answer is held for -- a snippet, a
  // title, the frame before the engine replied, a unit test with no backend --
  // is the engine's lexer compiled to wasm (#443), with the same windowed
  // rescan the engine makes: an edit of a large document rescans the stretch
  // between two line boundaries its facts do not cross.
  const resumed = rescan(text);
  if (resumed === null) SCAN_MISSES++;
  const fresh = resumed ?? scanThroughWasm(text);
  if (text.length >= INCREMENTAL_FROM) {
    // The document, not a snippet: this is the scan of the open document now,
    // and the next keystroke is carried across from it by `carryScan` rather
    // than found again by `rescan` (which pays a window lex and the crossing
    // search). Without this, a build with no engine behind it had nothing in
    // `INSTALLED` at all, so the carry branch above never ran and every
    // keystroke made the windowed rescan.
    rememberScan(fresh);
  } else {
    CACHE.push(fresh);
    if (CACHE.length > CACHE_SIZE) CACHE.shift();
  }
  return fresh;
}

/**
 * The scan the next edit is scanned from: the last one asked for whose text is
 * long enough to be edited incrementally.
 *
 * Not simply the last one asked for. The memo above is shared with every
 * small string anything scans — a note's words for a pane, a title, a cell —
 * and one of those between two keystrokes would make the second keystroke an
 * "edit" of a title: the whole document scanned as the changed stretch.
 */
let RESUME: Scan | null = null;

/**
 * Below this a whole scan is cheaper than finding the edit. Measured at the
 * crossover: a 16 KB document scans in well under a millisecond.
 */
const INCREMENTAL_FROM = 16_384;

const CACHE_SIZE = 4;
const CACHE: Scan[] = [];
let SCAN_MISSES = 0;
let EDIT_FINDS = 0;

/**
 * Number of whole-document scans since the last test reset: scans taken from
 * nothing rather than from the last scan of the document by the window the
 * edit changed.
 *
 * This is deliberately a counter rather than a timing assertion: the useful
 * boundary is that the typing path does not re-derive the document, not that a
 * shared runner has a particular speed today. It is read by the focused
 * scan-seam regression and by the browser's `incremental` fence (#445).
 */
export function scanMissCount(): number {
  return SCAN_MISSES;
}

/**
 * How many times the edit between two texts was found by comparing them over
 * the document (`editOf`) since the last reset.
 *
 * A keystroke's change is already known to the transaction that made it
 * (`ksav-lang.ts::proseMode` carries the scan from `tr.changes`), so the
 * typing path should not have to find the edit in the text at all.
 */
export function editFindCount(): number {
  return EDIT_FINDS;
}

/** Reset the scan counters, without evicting any scan. */
export function resetScanInstrumentation(): void {
  SCAN_MISSES = 0;
  EDIT_FINDS = 0;
  LEX_PASSES = 0;
  FACT_VISITS = 0;
}

/**
 * Check that a supplied scan was built for the text a consumer is reading.
 *
 * A Scan carries all offsets as positions in its own text. Accepting one for a
 * different document turns those offsets into plausible but wrong edits, which
 * is substantially worse than refusing the call at the seam.
 */
export function assertScanText(text: string, supplied: Scan): Scan {
  if (supplied.text !== text) {
    throw new Error("supplied Scan belongs to different text");
  }
  return supplied;
}

/**
 * The same answer, for a document identified by a stable object.
 *
 * **The memo above is O(document) to *look in*, and typing is its worst case.**
 * It linear-probes four slots with `CACHE[i].text === text`, and while somebody
 * is writing, every slot holds a document of the *same length* differing by one
 * character — the previous keystroke, the speculative healed copy, the current
 * text. V8's length and pointer fast paths both miss, so each probe is a full
 * comparison. Measured on a 420 KB document: **0.002 ms with one entry, 0.435 ms
 * with the editing set.** The comment above calls a handful of entries free, and
 * that handful is precisely the pathological one.
 *
 * There is no cheaper *string* test — a fingerprint that could miss a one-
 * character edit would return a stale scan, which is a far worse bug than a slow
 * one. So the hot callers stop asking by value. CodeMirror's `Text` is immutable
 * and shared between states that did not change it, which makes it a key: same
 * object, same content, always.
 *
 * `text` is a thunk because `doc.toString()` is itself an O(document) allocation
 * and a hit must not pay it. Two different `Text` objects holding identical
 * content are simply two misses — never a wrong answer.
 */
let KEYED = new WeakMap<object, Scan>();

export function scanOf(key: object, text: () => string): Scan {
  key = firstOf(key);
  const hit = KEYED.get(key);
  if (hit) return hit;
  const fresh = scan(text());
  KEYED.set(key, fresh);
  return fresh;
}

/**
 * Say that one document holds the text another already holds.
 *
 * Every box in a window is an editor over the whole document, and a change
 * made in one is applied to each of the others. Applying it makes a `Text`
 * that is equal to the first box's and is not the same object. Keyed on the
 * object, such a document is a stranger: it is flattened again, and each memo
 * that answers by the string — the scan's, the note index's, a list's — finds
 * the first box's entry only by comparing two strings of the whole document's
 * length, character by character.
 *
 * Whoever applies the change knows the two are equal, and says so here before
 * the box is asked anything. The later document is then answered as the
 * earlier one: one string and one scan for a version, however many boxes hold
 * it.
 *
 * A claim that cannot be true is not taken — the two differ in length or in
 * lines — and that document is flattened for itself. Equal length is not
 * equal text: the claim is the caller's to make only where one change has
 * been applied to two documents that were equal.
 */
let SAME = new WeakMap<object, object>();

export function holdsTextOf(doc: Sized, source: Sized): void {
  const first = firstOf(source);
  if (first === doc || doc.length !== source.length || doc.lines !== source.lines) return;
  SAME.set(doc, first);
}

/** The first document that held this one's text: itself, unless it was said to hold another's. */
function firstOf<T extends object>(doc: T): T {
  let first: object = doc;
  for (let said = SAME.get(first); said !== undefined; said = SAME.get(first)) first = said;
  return first as T;
}

interface Sized {
  readonly length: number;
  readonly lines: number;
}

/**
 * The document as a string — **once per version of it**.
 *
 * `doc.toString()` walks a rope and allocates. Thirty-five call sites in `src/`
 * each did their own, so one keystroke in a 200 KB sefer allocated and copied it
 * a dozen times over: the context bar, the three lints, the notes pane, the
 * outline, the review panel, the compile, the save. That is the obvious half of
 * the cost.
 *
 * The half that is not obvious is what it does to every *memo* downstream. Both
 * `scan`'s four-slot cache and `structure.contextAt`'s single slot decide a hit
 * with `===` on the text. Two strings with identical content and different
 * identities are `===` — after a full character-by-character comparison, because
 * a length check cannot separate them and there is no pointer to match. So a
 * dozen independent `toString()`s per keystroke turned every cache probe in the
 * application into a 200 KB `memcmp`. Hand every caller the *same* string and
 * each of those probes is a pointer compare that succeeds immediately.
 *
 * Keyed on the `Text` itself, which CodeMirror shares between states that did
 * not change it, so same object always means same content. Two `Text` objects
 * holding identical text are simply two entries — never a wrong answer.
 *
 * Duck-typed rather than importing `Text`, for the same reason `scanOf` takes a
 * bare `object`: this module is the one every other module depends on, and it
 * depends on nothing.
 */
let TEXTS = new WeakMap<object, string>();

export function docTextOf(doc: { toString(): string } | string): string {
  // A string is already the answer, and it is not a legal `WeakMap` key.
  //
  // Not defensiveness: the declared parameter is *anything with a `toString`*,
  // which a string satisfies, and `WeakMap.set` throws on one. So the signature
  // invited a call that the body could not survive — and `docTextOf(view?.state
  // .doc ?? "")`, which reads as the careful spelling, is exactly that call. It
  // took the whole application down at boot, with a blank page and an empty
  // console, because the throw landed in an unawaited `boot()`.
  //
  // A string caller gets no memo, which is the honest cost of not having a
  // `Text` to key on.
  if (typeof doc === "string") return doc;
  doc = firstOf(doc);
  const hit = TEXTS.get(doc);
  if (hit !== undefined) return hit;
  const fresh = doc.toString();
  TEXTS.set(doc, fresh);
  return fresh;
}

/**
 * The text after `edits` applied to `before`, front to back in `before`'s
 * coordinates.
 *
 * Slices and joins rather than `doc.toString()`: CodeMirror's `Text#toString`
 * concatenates every leaf chunk into a rope of hundreds of pieces and then the
 * first character read flattens all of it — 0.98 ms at 634 KB in Node, against
 * 0.43 ms for one slice-and-join built from the text the previous version's
 * scan already holds. The result is the same characters (the tests hold it
 * against `doc.toString()`), only not a second walk of the document tree.
 */
export function textAfterEdits(before: string, edits: readonly ScanChange[]): string {
  if (edits.length === 0) return before;
  if (edits.length === 1) {
    const e = edits[0];
    return before.slice(0, e.from) + e.insert + before.slice(e.to);
  }
  let out = "";
  let pos = 0;
  for (const e of edits) {
    out += before.slice(pos, e.from) + e.insert;
    pos = e.to;
  }
  return out + before.slice(pos);
}

/**
 * Record the text of a document version, for `docTextOf` to hand to everybody
 * asking about it before CodeMirror has to be read for it.
 */
export function holdTextOf(doc: { toString(): string }, text: string): void {
  if (typeof doc === "string") return;
  TEXTS.set(firstOf(doc), text);
}

/** A transaction's changes as `ScanChange`s, front to back in the old text. */
export function scanChangesOf(changes: {
  iterChanges(
    f: (fromA: number, toA: number, fromB: number, toB: number, inserted: { toString(): string }) => void,
  ): void;
}): ScanChange[] {
  const out: ScanChange[] = [];
  changes.iterChanges((from, to, _fromB, _toB, inserted) => out.push({ from, to, insert: inserted.toString() }));
  return out;
}

/**
 * The text of a transaction's new document version, held for `docTextOf`.
 *
 * Computed once per version from the text the previous version already holds
 * and the transaction's changes (see `textAfterEdits`), whoever asks first —
 * a state field before `proseMode` (narrowing's hiding) and `proseMode` itself.
 */
export function changedTextOf(tr: {
  startState: { doc: { toString(): string } };
  state: { doc: { toString(): string } };
  changes: {
    iterChanges(
      f: (fromA: number, toA: number, fromB: number, toB: number, inserted: { toString(): string }) => void,
    ): void;
  };
}): string {
  const doc = tr.state.doc;
  if (typeof doc !== "string") {
    const hit = TEXTS.get(firstOf(doc));
    if (hit !== undefined) return hit;
  }
  const before = docTextOf(tr.startState.doc);
  const after = textAfterEdits(before, scanChangesOf(tr.changes));
  holdTextOf(doc, after);
  return after;
}

/** The scan of a CodeMirror document, paying for its text at most once. */
export function scanDoc(doc: { toString(): string }): Scan {
  return scanOf(doc, () => docTextOf(doc));
}

/** Drop every memo. Only tests need this — a scan is a pure function of its text. */
export function clearScanCache(): void {
  CACHE.length = 0;
  INSTALLED = null;
  RESUME = null;
  KEYED = new WeakMap();
  TEXTS = new WeakMap();
  SAME = new WeakMap();
  DELIM_KEYED = new WeakMap();
  resetScanInstrumentation();
}

/** One call, from its head and the delimiters that close. */
function buildNode(
  text: string,
  from: number,
  nameFrom: number,
  nameTo: number,
  hash: boolean,
  ctx: Ctx,
  closes: Closes,
  preparedArgs?: ArgFacts,
): Node {
  const name = text.slice(nameFrom, nameTo);
  let at = skipSpaceTab(text, nameTo);
  let args: Group | null = null;
  if (text[at] === "(") {
    const close = closes.get(at);
    // An argument list that never closes leaves the call head-only rather than
    // swallowing the document — the same choice every matcher here made, kept.
    if (close != null) {
      args = { from: at + 1, to: close };
      at = skipSpaceTab(text, close + 1);
    }
  }
  const bodies: Group[] = [];
  while (text[at] === "[") {
    const close = closes.get(at);
    if (close == null) break;
    bodies.push({ from: at + 1, to: close });
    at = skipSpaceTab(text, close + 1);
  }
  const to =
    bodies.length > 0
      ? bodies[bodies.length - 1].to + 1
      : args != null
        ? args.to + 1
        : nameTo;

  const node: Node = {
    from,
    to,
    name,
    hash,
    lang: langOf(name),
    nameFrom,
    nameTo,
    args,
    bodies,
    ctx,
    depth: 0,
    parent: null,
    children: [],
    role: "other",
  };
  classify(text, node, closes, preparedArgs);
  return node;
}

/**
 * Containment, from the flat list. `heads` is already in document order, so a
 * stack of still-open ancestors is enough and no sorting is needed.
 */
function contain(nodes: Node[], roots: Node[]): void {
  const open: Node[] = [];
  for (const node of nodes) {
    while (open.length && open[open.length - 1].to <= node.from) open.pop();
    const parent = open[open.length - 1] ?? null;
    node.parent = parent;
    node.depth = parent ? parent.depth + 1 : 0;
    if (parent) parent.children.push(node);
    else roots.push(node);
    open.push(node);
  }
}

/**
 * A table's cells and its non-cell arguments, once per scan. This needs the
 * containment tree, so it cannot happen in `classify`.
 */
function tableParts(text: string, nodes: Node[], preparedArgs?: ArgFacts): void {
  for (const node of nodes) {
    if (node.role !== "table" || !node.args) continue;
    node.cells = node.children.filter((c) => c.role === "cell");
    node.options = (preparedArgs ? splitArgsFromFacts(text, node.args.from, node.args.to, preparedArgs) : splitArgs(text, node.args.from, node.args.to))
      .map((g) => text.slice(g.from, g.to).trim())
      .filter((a) => !CELL_ARG.test(a) && !COLS_ARG_HEAD.test(a));
  }
}

function assembleScan(
  text: string,
  lex: AssemblyLex,
  recoveryComments: Comment[],
  suppliedFacts = false,
  suppliedDelims?: Delimiter[],
): Scan {
  const { comments, raws, strings, contentGroups, closes, heads, frames } = lex;
  const nodes: Node[] = [];
  const byStart = new Map<number, Node>();
  const preparedArgs = suppliedFacts ? argumentFacts(lex, text.length) : undefined;

  for (const h of heads) {
    const node = buildNode(text, h.from, h.nameFrom, h.nameTo, h.hash, h.ctx, closes, preparedArgs);
    nodes.push(node);
    byStart.set(node.from, node);
  }

  const roots: Node[] = [];
  contain(nodes, roots);
  tableParts(text, nodes, preparedArgs);

  const scan: Scan = {
    nodes, roots, comments, recoveryComments,
    // Filled below, one way or the other: whole, or on demand.
    delims: suppliedDelims ?? [],
    raws, strings, contentGroups, byStart, closes, frames, text,
  };
  return scan;
}

// ------------------------------------------------- the wasm lexer's answer

/** The first word of a section, checked to lie inside the module's answer. */
function sectionAt(words: Int32Array, at: number, stride: number): number {
  const count = words[at];
  const offset = words[at + 1];
  if (count < 0 || offset < 0 || offset + count * stride > words.length) {
    throw new Error("lexwasm: section outside the answer");
  }
  return offset;
}

/** A range section of the wasm answer as comment objects (`to` bit 31: unterminated). */
function commentsFromLex(words: Int32Array, at: number, count: number, length: number): Comment[] {
  const out = new Array<Comment>(count);
  let previous = -1;
  for (let i = 0; i < count; i++) {
    const index = at + i * 2;
    const from = words[index];
    const raw = words[index + 1];
    const to = raw & 0x7fffffff;
    if (from < previous || to < from || to > length) {
      throw new Error("lexwasm: comment range out of bounds");
    }
    previous = from;
    out[i] = raw < 0 ? { from, to, unterminated: true } : { from, to };
  }
  return out;
}

/** A range section of the wasm answer as plain groups. */
function groupsFromLex(words: Int32Array, at: number, count: number, length: number): Group[] {
  const out = new Array<Group>(count);
  let previous = -1;
  for (let i = 0; i < count; i++) {
    const index = at + i * 2;
    const from = words[index];
    const to = words[index + 1];
    if (from < previous || to < from || to > length) {
      throw new Error("lexwasm: group range out of bounds");
    }
    previous = from;
    out[i] = { from, to };
  }
  return out;
}

/** One UTF-8 name out of the module's name blob (packed little-endian words). */
function nameFromUtf8(blob: Int32Array, base: number, from: number, to: number): string {
  const byte = (at: number): number => (blob[base + (at >> 2)] >>> ((at & 3) * 8)) & 0xff;
  let out = "";
  let i = from;
  while (i < to) {
    const b0 = byte(i);
    if (b0 < 0x80) {
      out += String.fromCharCode(b0);
      i += 1;
    } else if (b0 < 0xe0) {
      out += String.fromCharCode(((b0 & 0x1f) << 6) | (byte(i + 1) & 0x3f));
      i += 2;
    } else if (b0 < 0xf0) {
      out += String.fromCharCode(
        ((b0 & 0x0f) << 12) | ((byte(i + 1) & 0x3f) << 6) | (byte(i + 2) & 0x3f),
      );
      i += 3;
    } else {
      const point =
        ((b0 & 0x07) << 18) |
        ((byte(i + 1) & 0x3f) << 12) |
        ((byte(i + 2) & 0x3f) << 6) |
        (byte(i + 3) & 0x3f);
      const v = point - 0x10000;
      out += String.fromCharCode(0xd800 + (v >> 10), 0xdc00 + (v & 0x3ff));
      i += 4;
    }
  }
  return out;
}

/**
 * The scan assembled straight from the wasm lexer's ABI-3 answer (#443).
 *
 * No intermediate wire objects and no second validating/copying pass: the
 * typed arrays the module wrote are read once into the scan's own facts, and
 * the node tree is built from the head records directly. The facts nobody
 * reads on the keystroke path -- the delimiter list, the frame list, the close
 * map, the node-start index, and the wire a splice splices -- are built on
 * first read out of small copied arrays, the way the TypeScript scanner built
 * its own delimiter list lazily (`delimits.ts`). A small document builds
 * everything eagerly: that is cheaper than dressing it in lazy accessors.
 */
function scanFromImage(text: string, image: LexImage): Scan {
  const length = text.length;
  const words = image.words;
  if (words[LEX_HEADER.textLength] !== length) throw new Error("lexwasm: text length does not match");
  LEX_PASSES += words[LEX_HEADER.passes];
  const frameCount = words[LEX_HEADER.frameCount];
  const frameAt = sectionAt(words, LEX_HEADER.frameCount, 4);
  const closerCount = words[LEX_HEADER.closerCount];
  const closerAt = sectionAt(words, LEX_HEADER.closerCount, 1);
  const commentCount = words[LEX_HEADER.commentCount];
  const commentAt = sectionAt(words, LEX_HEADER.commentCount, 2);
  const strictCount = words[LEX_HEADER.strictCommentCount];
  const strictAt = sectionAt(words, LEX_HEADER.strictCommentCount, 2);
  const rawCount = words[LEX_HEADER.rawCount];
  const rawAt = sectionAt(words, LEX_HEADER.rawCount, 2);
  const stringCount = words[LEX_HEADER.stringCount];
  const stringAt = sectionAt(words, LEX_HEADER.stringCount, 2);
  const groupCount = words[LEX_HEADER.groupCount];
  const groupAt = sectionAt(words, LEX_HEADER.groupCount, 2);
  const closeCount = words[LEX_HEADER.closeCount];
  const closeAt = sectionAt(words, LEX_HEADER.closeCount, 2);
  const headCount = words[LEX_HEADER.headCount];
  const headAt = sectionAt(words, LEX_HEADER.headCount, 4);
  const nameCount = words[LEX_HEADER.nameCount];
  const nameOffsetsAt = words[LEX_HEADER.nameOffsetOffset];
  const blobLength = words[LEX_HEADER.nameBlobLength];
  const blobAt = words[LEX_HEADER.nameBlobOffset];
  if (nameCount < 0 || blobLength < 0 || nameOffsetsAt < 0 || blobAt < 0 ||
      nameOffsetsAt + nameCount + 1 > words.length || blobAt * 4 + blobLength > words.length * 4) {
    throw new Error("lexwasm: name table outside the answer");
  }

  const comments = commentsFromLex(words, commentAt, commentCount, length);
  const strictComments = commentsFromLex(words, strictAt, strictCount, length);
  const raws = commentsFromLex(words, rawAt, rawCount, length);
  const strings = groupsFromLex(words, stringAt, stringCount, length);
  const contentGroups = groupsFromLex(words, groupAt, groupCount, length);

  // Small documents are cheaper to build eagerly than to dress in four lazy
  // accessors and copy the sections out of the module's memory: a snippet has
  // a handful of facts (#443).
  const small = frameCount <= 256 && closeCount <= 256 && headCount <= 256 && closerCount <= 256;

  // The close pairs: a Map for a small document, a dense lookup for assembling
  // a big one (the Map is built only if somebody reads `scan.closes`).
  let closesMap: Map<number, number> | null = null;
  let closeLookup: Closes;
  let closeData: Int32Array | null = null;
  if (small) {
    closesMap = new Map<number, number>();
    for (let i = 0; i < closeCount; i++) {
      const open = words[closeAt + i * 2];
      const close = words[closeAt + i * 2 + 1];
      if (open < 0 || close <= open || close > length) {
        throw new Error("lexwasm: close pair out of bounds");
      }
      closesMap.set(open, close);
    }
    closeLookup = closesMap;
  } else {
    closeData = words.slice(closeAt, closeAt + closeCount * 2);
    const closeTable = new Int32Array(length + 1);
    for (let i = 0; i < closeData.length; i += 2) {
      const open = closeData[i];
      const close = closeData[i + 1];
      if (open < 0 || close <= open || close > length) {
        throw new Error("lexwasm: close pair out of bounds");
      }
      closeTable[open] = close;
    }
    closeLookup = {
      get(open: number): number | undefined {
        const close = closeTable[open];
        return close === 0 ? undefined : close;
      },
    };
  }

  let previousOpen = -1;
  for (let i = 0; i < frameCount; i++) {
    const at = frameAt + i * 4;
    const open = words[at];
    if (open <= previousOpen || words[at + 1] <= open || words[at + 1] > length) {
      throw new Error("lexwasm: frame out of bounds");
    }
    previousOpen = open;
  }
  for (let i = 0; i < closerCount; i++) {
    const packed = words[closerAt + i];
    if (packed < 0 || packed >> 1 >= length) throw new Error("lexwasm: closer out of bounds");
  }

  const argFacts: ArgFacts | undefined = small
    ? undefined
    : argumentFacts({ comments: strictComments, raws, strings, closes: closeLookup }, length);
  const nodes: Node[] = new Array<Node>(headCount);
  const byStart = small ? new Map<number, Node>() : null;
  let previousFrom = -1;
  for (let i = 0; i < headCount; i++) {
    const at = headAt + i * 4;
    const from = words[at];
    const nameFrom = words[at + 1];
    const nameTo = words[at + 2];
    const flags = words[at + 3];
    if (from <= previousFrom || nameFrom < from || nameTo <= nameFrom || nameTo > length) {
      throw new Error("lexwasm: head out of bounds");
    }
    previousFrom = from;
    const node = buildNode(
      text,
      from,
      nameFrom,
      nameTo,
      (flags & 1) === 1,
      (flags & 2) === 2 ? "code" : "content",
      closeLookup,
      argFacts,
    );
    nodes[i] = node;
    if (byStart !== null) byStart.set(node.from, node);
  }
  const roots: Node[] = [];
  contain(nodes, roots);
  tableParts(text, nodes, argFacts);

  if (small) {
    const frames = framesFromLex(
      words,
      frameAt,
      frameCount,
      words,
      nameOffsetsAt,
      nameCount,
      words,
      blobAt,
      blobLength,
    );
    const closers = words.subarray(closerAt, closerAt + closerCount);
    const scan: Scan = {
      nodes,
      roots,
      comments: strictComments,
      recoveryComments: comments,
      delims: delimsOf({ frames, closers }, text),
      raws,
      strings,
      contentGroups,
      byStart: byStart as Map<number, Node>,
      closes: closesMap as Map<number, number>,
      frames,
      text,
    };
    WASM_SCAN.add(scan);
    return scan;
  }

  // The views die with the next scan, so the lazy facts keep copies.
  const frameData = words.slice(frameAt, frameAt + frameCount * 4);
  const nameOffsets = words.slice(nameOffsetsAt, nameOffsetsAt + nameCount + 1);
  const blobWords = words.slice(blobAt, blobAt + ((blobLength + 3) >> 2));
  const closerData = words.slice(closerAt, closerAt + closerCount);
  const scan: Scan = {
    nodes,
    roots,
    comments: strictComments,
    recoveryComments: comments,
    delims: [],
    raws,
    strings,
    contentGroups,
    byStart: new Map(),
    closes: new Map(),
    frames: [],
    text,
  };
  demandFrames(scan, frameData, nameOffsets, blobWords, blobLength);
  demandCloses(scan, closeData as Int32Array);
  demandByStart(scan);
  const bracketRecord = {
    get frames(): Frame[] {
      return scan.frames;
    },
    closers: closerData,
  } as RecordedBrackets;
  demandDelims(scan, bracketRecord, text);
  WASM_SCAN.add(scan);
  return scan;
}

/** The frame objects from the module's frame records. */
function framesFromLex(
  data: Int32Array,
  dataAt: number,
  count: number,
  nameOffsets: Int32Array,
  offsetsAt: number,
  nameCount: number,
  blob: Int32Array,
  blobAt: number,
  blobLength: number,
): Frame[] {
  const names: (string | undefined)[] = new Array<string | undefined>(nameCount);
  const nameOf = (index: number): string => {
    if (index < 0 || index >= nameCount) throw new Error("lexwasm: name index out of bounds");
    const held = names[index];
    if (held !== undefined) return held;
    const from = nameOffsets[offsetsAt + index];
    const to = nameOffsets[offsetsAt + index + 1];
    if (from < 0 || to < from || to > blobLength) {
      throw new Error("lexwasm: name slice out of bounds");
    }
    const value = to === from ? "" : nameFromUtf8(blob, blobAt, from, to);
    names[index] = value;
    return value;
  };
  const out: Frame[] = new Array<Frame>(count);
  for (let i = 0; i < count; i++) {
    const at = dataAt + i * 4;
    out[i] = {
      open: data[at],
      close: data[at + 1],
      ctx: (data[at + 3] & 1) === 1 ? "code" : "content",
      name: nameOf(data[at + 2]),
    };
  }
  return out;
}

/** The close map from the module's close pairs. */
function closesFromPairs(pairs: Int32Array): Map<number, number> {
  const built = new Map<number, number>();
  for (let i = 0; i < pairs.length; i += 2) built.set(pairs[i], pairs[i + 1]);
  return built;
}

/** Make `scan.frames` answer from the module's records on first read. */
function demandFrames(
  scan: Scan,
  data: Int32Array,
  nameOffsets: Int32Array,
  blob: Int32Array,
  blobLength: number,
): void {
  Object.defineProperty(scan, "frames", {
    configurable: true,
    enumerable: true,
    get(this: Scan) {
      const out = framesFromLex(
        data,
        0,
        data.length >> 2,
        nameOffsets,
        0,
        nameOffsets.length - 1,
        blob,
        0,
        blobLength,
      );
      Object.defineProperty(this, "frames", {
        configurable: true,
        enumerable: true,
        writable: true,
        value: out,
      });
      return out;
    },
  });
}

/** Make `scan.closes` answer from the module's close pairs on first read. */
function demandCloses(scan: Scan, pairs: Int32Array): void {
  Object.defineProperty(scan, "closes", {
    configurable: true,
    enumerable: true,
    get(this: Scan) {
      const built = closesFromPairs(pairs);
      Object.defineProperty(this, "closes", {
        configurable: true,
        enumerable: true,
        writable: true,
        value: built,
      });
      return built;
    },
  });
}

/** The wire projection a splice needs, built from a wasm scan's facts on first read. */
function lazyWire(scan: Scan): ScanWire {
  let delims: Delimiter[] | null = null;
  let heads: Head[] | null = null;
  let closes: [number, number][] | null = null;
  return {
    version: 1,
    text_length: scan.text.length,
    get delims(): Delimiter[] {
      return (delims ??= scan.delims);
    },
    comments: scan.recoveryComments,
    strictComments: scan.comments,
    raws: scan.raws,
    strings: scan.strings,
    contentGroups: scan.contentGroups,
    get closes(): [number, number][] {
      if (closes === null) closes = [...scan.closes];
      return closes;
    },
    get heads(): Head[] {
      if (heads === null) {
        // One node per head record, in the same order (`assembleScan`).
        heads = scan.nodes.map((node) => ({
          from: node.from,
          nameFrom: node.nameFrom,
          nameTo: node.nameTo,
          hash: node.hash,
          ctx: node.ctx,
        }));
      }
      return heads;
    },
    get frames(): Frame[] {
      return scan.frames;
    },
  };
}

/**
 * The scan of `text` from nothing, reading and writing no cache — the oracle
 * the incremental path is held to, and the scan of a string that is not a
 * document (the note chips ask the engine's `words` service now, #373).
 */
export function scanFromScratch(text: string): Scan {
  return scanThroughWasm(text);
}

// ---------------------------------------------------------------- an edit
//
// #238. The stateful engine scan answers each edit with the window it rescanned
// (`scandoc.rs`), and `applyScanEdit` below splices that answer onto the scan it
// was made from. A scan made here from nothing has no window to splice; an edit
// of it is scanned whole unless the engine holds the document.

/** The first index whose key is at least `at`, in a list sorted by key. */
function lowerBound<T>(items: readonly T[], at: number, key: (t: T) => number): number {
  let lo = 0;
  let hi = items.length;
  while (lo < hi) {
    const mid = (lo + hi) >>> 1;
    if (key(items[mid]) < at) lo = mid + 1;
    else hi = mid;
  }
  return lo;
}

/**
 * `byStart`, built when first read: most keystrokes never look a node up by
 * its start, and a map of every node is a third of what a rescan would cost.
 */
function demandByStart(scan: Scan): void {
  Object.defineProperty(scan, "byStart", {
    configurable: true,
    enumerable: true,
    get(this: Scan) {
      const built = new Map<number, Node>();
      for (const n of this.nodes) built.set(n.from, n);
      Object.defineProperty(this, "byStart", { configurable: true, enumerable: true, writable: true, value: built });
      return built;
    },
  });
}

/** A tail node, moved. Its tree is rebuilt by `contain`; `options` are text and do not move. */
function moveGroup(r: Group, delta: number): Group {
  return { from: r.from + delta, to: r.to + delta };
}

function moveNode(o: Node, delta: number): Node {
  const bodies = o.bodies.length === 0 ? [] : o.bodies.map((r) => moveGroup(r, delta));
  const n: Node = {
    from: o.from + delta,
    to: o.to + delta,
    name: o.name,
    hash: o.hash,
    lang: o.lang,
    nameFrom: o.nameFrom + delta,
    nameTo: o.nameTo + delta,
    args: o.args && moveGroup(o.args, delta),
    bodies,
    ctx: o.ctx,
    depth: 0,
    parent: null,
    children: [],
    role: o.role,
  };
  // In the order `classify` and `tableParts` write them, so a moved node has the
  // shape a fresh one has.
  if (o.level !== undefined) n.level = o.level;
  if (o.levelFixed !== undefined) n.levelFixed = o.levelFixed;
  if (o.titleGroups !== undefined) n.titleGroups = o.titleGroups === o.bodies ? bodies : o.titleGroups.map((r) => moveGroup(r, delta));
  if (o.listKind !== undefined) n.listKind = o.listKind;
  if (o.cols !== undefined) n.cols = o.cols;
  if (o.widths !== undefined) n.widths = o.widths;
  if (o.colsArg !== undefined) n.colsArg = moveGroup(o.colsArg, delta);
  if (o.cells !== undefined) n.cells = [];
  if (o.options !== undefined) n.options = o.options;
  if (o.header !== undefined) n.header = o.header;
  if (o.span !== undefined) n.span = o.span;
  return n;
}

/** A scan's facts in the version-one wire shape a splice works over. */
function windowWire(scan: Scan): ScanWire {
  return {
    version: 1,
    text_length: scan.text.length,
    delims: scan.delims,
    comments: scan.recoveryComments,
    strictComments: scan.comments,
    raws: scan.raws,
    strings: scan.strings,
    contentGroups: scan.contentGroups,
    closes: [...scan.closes],
    heads: scan.nodes.map((node) => ({
      from: node.from,
      nameFrom: node.nameFrom,
      nameTo: node.nameTo,
      hash: node.hash,
      ctx: node.ctx,
    })),
    frames: scan.frames,
  };
}

/**
 * The edit between two versions of one text: the stretch between the longest
 * common prefix and the longest common suffix, or null when the documents
 * differ in a way that is not one replaced stretch.
 *
 * The comparisons are native chunk comparisons first: a keystroke in the
 * middle of a 634 KB sefer used to walk one `charCodeAt` per character of the
 * untouched half before it found the edit (4.2 ms a keystroke in the browser),
 * and a keystroke near the top walked the whole rest of the document.
 */
function editOf(before: string, after: string): ScanChange | null {
  EDIT_FINDS += 1;
  const room = Math.min(before.length, after.length);
  const delta = after.length - before.length;
  const CHUNK = 4096;
  let p = 0;
  while (p + CHUNK <= room && before.slice(p, p + CHUNK) === after.slice(p, p + CHUNK)) p += CHUNK;
  while (p < room && before.charCodeAt(p) === after.charCodeAt(p)) p++;
  let q = 0;
  for (let m = 16; ; m *= 2) {
    const a = p + m;
    const b = a + delta;
    if (a >= before.length || b >= after.length) break;
    if (b >= p && before.slice(a) === after.slice(b)) {
      q = before.length - a;
      break;
    }
  }
  while (q < room - p && before.charCodeAt(before.length - 1 - q) === after.charCodeAt(after.length - 1 - q)) q++;
  const from = p;
  const to = before.length - q;
  if (to < from) return null;
  return { from, to, insert: after.slice(from, after.length - q) };
}

/**
 * The scan of `text`, from the most recent scan and a wasm scan of only the
 * stretch the edit touched — or null, to scan it whole.
 *
 * The same window the engine's stateful scan chooses (`scandoc.rs`): from the
 * line start before the edit to the line end after it, when no fact of the old
 * scan crosses either boundary and the window's own facts do not run off its
 * edge. The window's answer is spliced onto the previous scan by
 * `spliceScan`, the same client half the engine's window answers go through.
 */
function rescan(text: string): Scan | null {
  if (text.length < INCREMENTAL_FROM) return null;
  const was = RESUME;
  const oldWire = was && wireOf(was);
  if (!was || !oldWire) return null;
  const old = was.text;

  // The edit: what is left between the longest common prefix and suffix.
  const delta = text.length - old.length;
  const found = editOf(old, text);
  if (found === null) return null;
  const { from: p, to: oldEnd, insert } = found;

  // The window: the edit's lines, widened until no fact of the old scan crosses
  // either boundary — so a call spanning several lines (a table, a list) is
  // included whole, the way the old scanner's `safe` newlines did.
  const lineStartAt = (pos: number): number =>
    pos === 0 ? 0 : old.lastIndexOf("\n", pos - 1) + 1;
  const lineEndAfter = (exclusiveEnd: number): number => {
    const at = old.indexOf("\n", Math.max(0, exclusiveEnd - 1));
    return at < 0 ? old.length : at + 1;
  };
  // The widest fact crossing the head and the tail: each list's index answers
  // it by binary search (frames and close pairs end at their closer,
  // inclusive). This used to walk every fact of the document on every
  // keystroke.
  const crossings = (h: number, t: number): { earliest: number; latest: number } => {
    let earliest = -1;
    let latest = -1;
    const through = (list: Indexed, adj: number): void => {
      const atHead = crossAt(list, h, adj);
      if (atHead !== null && (earliest < 0 || atHead.earliest < earliest)) earliest = atHead.earliest;
      const atTail = crossAt(list, t, adj);
      if (atTail !== null && atTail.latest > latest) latest = atTail.latest;
    };
    through(framesSrc(oldWire), 1);
    through(closesSrc(oldWire), 1);
    through(commentsSrc(oldWire), 0);
    through(strictCommentsSrc(oldWire), 0);
    through(rawsSrc(oldWire), 0);
    through(stringsSrc(oldWire), 0);
    through(contentGroupsSrc(oldWire), 0);
    through(headsSrc(oldWire), 0);
    const see = (a: number, end: number): void => {
      if (a < h && end > h && (earliest < 0 || a < earliest)) earliest = a;
      if (a < t && end > t && end > latest) latest = end;
    };
    for (const n of was.nodes) see(n.from, n.to);
    return { earliest, latest };
  };

  let head = lineStartAt(p);
  // The line the edit ends on: the next newline at or after the edit's end
  // (not the character before it, which may be the newline being deleted).
  const tailNewline = old.indexOf("\n", oldEnd);
  let tail = tailNewline < 0 ? old.length : tailNewline + 1;
  for (let guard = 0; guard < 4096; guard++) {
    const { earliest, latest } = crossings(head, tail);
    let changed = false;
    if (earliest >= 0) {
      const next = lineStartAt(earliest);
      if (next < head) {
        head = next;
        changed = true;
      }
    }
    if (latest >= 0) {
      const next = lineEndAfter(latest);
      if (next > tail) {
        tail = next;
        changed = true;
      }
    }
    if (!changed) break;
  }
  if (head === 0 && tail === old.length) return null;

  const shift = delta;
  const winText = old.slice(head, p) + insert + old.slice(oldEnd, tail);
  const reachesEnd = head + winText.length === text.length;

  const win = scanThroughWasm(winText);
  const winWire = windowWire(win);
  const openEnded =
    winWire.comments.some((c) => c.unterminated === true) ||
    winWire.raws.some((r) => r.unterminated === true) ||
    winWire.strings.some((s) => s.to >= winText.length) ||
    winWire.frames.some((f) => f.close >= winText.length);
  if (!reachesEnd && openEnded) return null;

  const answer: ScanChanged = {
    changed: true,
    version: 1,
    text_length: text.length,
    head,
    tail,
    shift,
    window: winWire,
  };
  return spliceScan(was, answer, text);
}

/**
 * What an incremental scan is, said of the scan it was made from: the same
 * scan with the stretch `[head, tail)` of its text scanned again, and
 * everything from `tail` on moved by `delta`. Both ends are line starts, and no
 * call, comment or group crosses either.
 */
export interface ScanEdit {
  head: number;
  tail: number;
  delta: number;
}

/**
 * Which scan an edit was made from, by a mark and not by the scan: an edit
 * that held its scan would keep every version of the document alive behind the
 * newest one.
 */
const MARK_OF = new WeakMap<Scan, object>();
const EDIT_OF = new WeakMap<Scan, ScanEdit & { was: object }>();

/**
 * The edit that made `now` out of `was`, or null when it was not made from it
 * — scanned whole, or from some other scan.
 *
 * For whoever keeps something worked out from a scan (the writer's drawing):
 * what lies outside the stretch is the same in both, moved, so only the
 * stretch has to be worked out again.
 */
export function editBetween(was: Scan, now: Scan): ScanEdit | null {
  const edit = EDIT_OF.get(now);
  if (!edit || edit.was !== MARK_OF.get(was)) return null;
  return { head: edit.head, tail: edit.tail, delta: edit.delta };
}

/**
 * The stable identity of a scan: the mark an edit made from it carries.
 *
 * For an index kept with a scan (the tag nesting, the headings by line) to be
 * found again from the next scan without holding the old scan or its text.
 */
export function scanMark(scan: Scan): object {
  return markOfScan(scan);
}

/**
 * The edit `now` was made by, and the mark of the scan it was made from, or
 * null when it was scanned whole or from a scan nothing here holds.
 */
export function editOfScan(now: Scan): (ScanEdit & { was: object }) | null {
  const edit = EDIT_OF.get(now);
  return edit ? { head: edit.head, tail: edit.tail, delta: edit.delta, was: edit.was } : null;
}

/**
 * A string with its own characters, cut loose from the string it was sliced
 * out of.
 *
 * A slice is a window onto its parent in every engine this runs in, and the
 * parent here is the whole document. What is kept from one version of the
 * document to the next for as long as nobody types near it — a chip of the
 * writer's drawing (`ksav-lang.ts::redrawn`), a note of the index
 * (`notes.ts::indexAfter`) — would, holding a slice, hold that version's
 * text: a megabyte each, one for every paragraph edited since. Joining two
 * halves is the spelling that
 * copies in both V8 and JavaScriptCore: `(" " + s).slice(1)` lets go of the
 * parent in the first and not in the second.
 */
export function ownCopy(s: string): string {
  const half = s.length >> 1;
  return [s.slice(0, half), s.slice(half)].join("");
}

// ------------------------------------------------------------------- context
//
// `mode.ts` used to answer these by walking the document from character zero on
// every call — its own scanner, its own `(` rule, and the two disagreed. They
// are lookups over the frame list now, and there is no second opinion left to
// diverge.
//
// A lookup, not a walk. Frames arrive in the order they open, and two of them
// either nest or stand apart, so each has one frame it sits directly inside.
// With that worked out once per scan, the frames around a place are found by
// bisecting for the last one to open before it and climbing: the cost is the
// logarithm of the frame count plus the depth, where a walk from the top cost
// every frame before the place — and a caller asking about every node in a
// document paid that for each of them.

const PARENTS = new WeakMap<Scan, Int32Array | null>();

/**
 * For each frame, the index of the frame it sits directly inside, or -1.
 *
 * `null` when the frames do not nest. The lexer's stack cannot produce that,
 * but a scan can also arrive over the wire, where `hydrateScan` checks each
 * frame and not how two of them stand to each other — and an index that
 * assumed nesting would then answer wrongly where a walk answers rightly. The
 * check is the loop's own comparison, so it is made here rather than trusted.
 */
export function frameParents(scan: Scan): Int32Array | null {
  const hit = PARENTS.get(scan);
  if (hit !== undefined) return hit;
  const made = parentsOf(scan.frames);
  PARENTS.set(scan, made);
  return made;
}

function parentsOf(frames: Frame[]): Int32Array | null {
  const parent = new Int32Array(frames.length);
  // The innermost frame still open where the next one opens; its `parent`
  // chain is the rest of the stack.
  let around = -1;
  for (let i = 0; i < frames.length; i++) {
    const f = frames[i];
    if (i > 0 && f.open <= frames[i - 1].open) return null;
    while (around >= 0 && frames[around].close < f.open) around = parent[around];
    if (around >= 0 && f.close > frames[around].close) return null;
    parent[i] = around;
    around = i;
  }
  return parent;
}

/**
 * The index of the innermost frame around `pos`, or -1.
 *
 * Half-open the way an editor needs it: a caret *at* a closer is still inside
 * the group, and a caret one past it is not. The last frame to open before
 * `pos` is found by bisection; if it has closed already, whatever holds `pos`
 * holds it too, so the answer is the first of its ancestors that has not.
 */
function frameAround(scan: Scan, parent: Int32Array, pos: number): number {
  const frames = scan.frames;
  let lo = 0;
  let hi = frames.length;
  while (lo < hi) {
    const mid = (lo + hi) >> 1;
    if (frames[mid].open < pos) lo = mid + 1;
    else hi = mid;
  }
  let i = lo - 1;
  while (i >= 0 && frames[i].close < pos) i = parent[i];
  return i;
}

/** The frames containing `pos`, outermost first. */
export function framesAt(scan: Scan, pos: number): Frame[] {
  const out: Frame[] = [];
  const parent = frameParents(scan);
  if (!parent) {
    for (const f of scan.frames) {
      if (f.open >= pos) break; // opens ascend, so nothing later can contain `pos`
      if (f.close >= pos) out.push(f);
    }
    return out;
  }
  for (let i = frameAround(scan, parent, pos); i >= 0; i = parent[i]) out.push(scan.frames[i]);
  return out.reverse();
}

/** Which of Typst's two worlds `pos` sits in. Top level is content. */
export function ctxAt(scan: Scan, pos: number): Ctx {
  const parent = frameParents(scan);
  if (parent) {
    const i = frameAround(scan, parent, pos);
    return i < 0 ? "content" : scan.frames[i].ctx;
  }
  let ctx: Ctx = "content";
  for (const f of scan.frames) {
    if (f.open >= pos) break;
    if (f.close >= pos) ctx = f.ctx; // the last one that contains `pos` is the innermost
  }
  return ctx;
}

// ------------------------------------------------------------------- windows
//
// What is on screen is a few dozen lines of a document that may be a thousand
// pages, and the things drawn over it — syntax colours, bidi isolates — are
// made again on every edit and every scroll. Each of them walked every call
// and every comment in the document and kept the few that touched the screen.
// Calls are in document order and nest, and comments are in document order and
// do not overlap, so the ones that touch a stretch are found by halving.

/**
 * Every call whose extent touches `[from, to]`, in document order.
 *
 * Two kinds: the calls that begin inside the stretch, which are a run of
 * `scan.nodes`; and the calls that began before it and have not ended — which
 * are the last call to begin before the stretch and its ancestors, because a
 * call that contains a place contains every call that begins before that place
 * and reaches it. Touching counts at both ends, the way a decoration that ends
 * where the screen begins still counts as on it.
 */
export function nodesAcross(scan: Scan, from: number, to: number): Node[] {
  const pieces = NODE_PIECES.get(scan);
  if (pieces) {
    const cache = nodeCache(scan);
    const at = (pos: PiecePosition): Node => {
      const piece = pieces[pos.piece];
      return nodeFromPiece(scan, pieces, piece.src[pos.index], cache);
    };
    const start = firstNodeAtOrAfter(pieces, from);
    const out: Node[] = [];
    const prev = nodeBefore(pieces, start);
    for (let n: Node | null = prev ? at(prev) : null; n; n = n.parent) {
      if (n.to >= from) out.push(n);
    }
    out.reverse();
    let pi = start.piece;
    let index = start.index;
    while (pi < pieces.length) {
      const piece = pieces[pi];
      while (index < piece.hi) {
        const src = piece.src[index];
        if (src.from + piece.offset > to) return out;
        out.push(nodeFromPiece(scan, pieces, src, cache));
        index++;
      }
      pi++;
      index = pi < pieces.length ? pieces[pi].lo : 0;
    }
    return out;
  }
  const nodes = scan.nodes;
  // The first call that begins at or after `from`.
  let lo = 0;
  let hi = nodes.length;
  while (lo < hi) {
    const mid = (lo + hi) >> 1;
    if (nodes[mid].from < from) lo = mid + 1;
    else hi = mid;
  }
  const out: Node[] = [];
  for (let n: Node | null = lo > 0 ? nodes[lo - 1] : null; n; n = n.parent) {
    if (n.to >= from) out.push(n);
  }
  out.reverse();
  for (let i = lo; i < nodes.length && nodes[i].from <= to; i++) out.push(nodes[i]);
  return out;
}

/**
 * Every `[…]` group whose contents touch `[from, to]`, in document order.
 *
 * Groups nest, so — like calls — they are a run of the list that begins inside
 * the stretch, plus the groups already open where it begins. Those are the `[`
 * frames around `from`, and a frame that closes is one group.
 */
export function groupsAcross(scan: Scan, from: number, to: number): Group[] {
  const groups = scan.contentGroups;
  // The first group that begins at or after `from`.
  let lo = 0;
  let hi = groups.length;
  while (lo < hi) {
    const mid = (lo + hi) >> 1;
    if (groups[mid].from < from) lo = mid + 1;
    else hi = mid;
  }
  const out: Group[] = [];
  for (const f of framesAt(scan, from)) {
    // `open + 1 < from`: one that begins exactly at `from` is in the run below.
    if (scan.text.charCodeAt(f.open) === 0x5b /* [ */ && f.open + 1 < from && scan.closes.get(f.open) === f.close) {
      out.push({ from: f.open + 1, to: f.close });
    }
  }
  for (let i = lo; i < groups.length && groups[i].from <= to; i++) out.push(groups[i]);
  return out;
}

/** Every one of `ranges` — in order, not overlapping — that touches `[from, to]`. */
export function rangesAcross<T extends { from: number; to: number }>(ranges: T[], from: number, to: number): T[] {
  // The first range that ends at or after `from`.
  let lo = 0;
  let hi = ranges.length;
  while (lo < hi) {
    const mid = (lo + hi) >> 1;
    if (ranges[mid].to < from) lo = mid + 1;
    else hi = mid;
  }
  const out: T[] = [];
  for (let i = lo; i < ranges.length && ranges[i].from <= to; i++) out.push(ranges[i]);
  return out;
}

// ------------------------------------------------------------------ helpers

/**
 * The index of the delimiter matching the one at `at`, or null.
 *
 * The replacement for all ten private matchers. It costs a scan of the text
 * before `at` as well as after, because a `"` two lines up decides whether the
 * bracket in hand is structure or prose — which is exactly the context the
 * matchers that took only `(text, at)` could not have.
 */
export function matchGroup(text: string, at: number): number | null {
  return scan(text).closes.get(at) ?? null;
}

/**
 * Every bracket in `text` that is structure rather than prose, in order.
 *
 * The one thing `bracket-lint.ts` needs and cannot get from the node tree: a node
 * tree is a description of a *balanced* document, and the whole job over there
 * is to describe an unbalanced one. So the balance judgement stays in that file
 * and the question of what counts as a bracket comes from here — which is the
 * split that had been missing, and it was not free. Its own scanner skipped
 * comments and nothing else, so on three documents the compiler accepts:
 *
 *   - `#הערה_זרם("a)b")[גוף]` — the `)` inside the string was read as a real
 *     closer, the lint reported a stray `)`, and the one-click heal **deleted
 *     the call's actual closing paren**;
 *   - `#הדגשה[סוגר \] בתוך]` — the escaped `]` was read as a closer and the heal
 *     deleted the real one;
 *   - `#f("x[y")[ok]` — a `[` inside a string was reported unclosed and a `]`
 *     appended at end of file.
 *
 * In each case a correct document was marked broken and the repair broke it,
 * and because `compile.ts` compiles the *healed* copy speculatively, the
 * preview was rendering the corrupted text.
 *
 * It is the same loop as the scan, with `recover` on — see `LexOpts`. It used to
 * be a second copy of it, and the copy had drifted: this one popped on any
 * closer and the scan ignored a mismatched one, so on `#f(] "רש"י ) עוד` the
 * lint and the renderer read the same sixteen characters in different modes.
 */
export type Delimiters = { delims: Delimiter[]; comments: Comment[] };

/**
 * The second full lex of the document, and — until this memo — the one with no
 * cache at all. `scan` sits a few hundred lines up with a four-slot value cache
 * and a `WeakMap` keyed on `Text`; `delimiters` is the *other* whole-document
 * lex (same loop, `recover`/`delims` on) and every caller re-ran it: a single
 * pause in typing lexed the document at least twice — compile's `analyze`, then
 * the bracket linter — plus once per fold or export. The same two layers apply
 * verbatim, and because every caller hands in the shared `docTextOf` string the
 * value probe below is a pointer compare that hits immediately.
 */
export function delimiters(text: string): Delimiters {
  const held = cachedScan(text) ?? scan(text);
  return { delims: held.delims, comments: held.recoveryComments };
}

/** The delimiters of a CodeMirror document, paying for its text at most once. */
let DELIM_KEYED = new WeakMap<object, Delimiters>();

export function delimitersOf(doc: { toString(): string }): Delimiters {
  const key = firstOf(doc);
  const hit = DELIM_KEYED.get(key);
  if (hit) return hit;
  const fresh = delimiters(docTextOf(doc));
  DELIM_KEYED.set(key, fresh);
  return fresh;
}

/**
 * The per-depth index over one scan's nodes.
 *
 * Containment is the query, and it used to be answered by walking the whole
 * node list per call — 6.3 ms per caret move at 1,000 pages, growing faster
 * than the document (the audit's #157, measured through #159's fixture: ×5.8
 * cost for a ×4.3 document). Two facts make a cheap index:
 *
 *   - the scan's node list is in document order — `from` ascending, and among
 *     equal `from` the parent before the child, so **each depth level is
 *     sorted by `from` on its own**;
 *   - nodes at the same depth are disjoint and in order, so **at most one of
 *     them contains any position**.
 *
 * So the index is one bucket per depth, each sorted as the scan's own list
 * already is, built once per scan (a WeakMap keyed on the Scan — never on the
 * text, which is the expensive identity) and shared by every query. One
 * containment answer is a binary search plus one bounds check, and "the stack"
 * is the handful of levels that have an answer, collected from the deepest
 * outward.
 */
interface NodeIndex {
  /** Nodes at each depth. Level `d` is sorted by `from`; levels are disjoint. */
  levels: Node[][];
  maxDepth: number;
}

const NODE_INDEX = new WeakMap<Scan, NodeIndex>();

function nodeIndex(s: Scan): NodeIndex {
  let idx = NODE_INDEX.get(s);
  if (idx) return idx;
  const levels: Node[][] = [];
  for (const n of s.nodes) {
    // Growing by length leaves holes at depths a document never reaches, and
    // pushing into one is the same crash with a shorter trace.
    while (levels.length <= n.depth) levels.push([]);
    levels[n.depth].push(n);
  }
  const maxDepth = levels.length - 1;
  idx = { levels, maxDepth };
  NODE_INDEX.set(s, idx);
  return idx;
}

const BY_NAME = new WeakMap<Scan, Map<string, Node[]>>();
/** The same index, by the mark an edit carries from the scan it was made of. */
const NAME_INDEX_OF_MARK = new WeakMap<object, Map<string, Node[]>>();
/** Nodes put into a name index, for the fence that counts what a rule reads. */
let NAME_INDEX_READS = 0;

/** Reset the node-read counter without evicting any index. */
export function resetNameIndexInstrumentation(): void {
  NAME_INDEX_READS = 0;
}

/** How many nodes the name index has read since the last reset. */
export function nameIndexReads(): number {
  return NAME_INDEX_READS;
}

function markOfScan(s: Scan): object {
  let mark = MARK_OF.get(s);
  if (!mark) MARK_OF.set(s, (mark = {}));
  return mark;
}

function pushNamed(byName: Map<string, Node[]>, n: Node): void {
  NAME_INDEX_READS++;
  const held = byName.get(n.name);
  if (held) held.push(n);
  else byName.set(n.name, [n]);
}

/**
 * The by-name index of a scan, kept through an edit (item 9 of the plan).
 *
 * Built whole for a fresh scan the first time a lint asks; after an edit, the
 * calls before the stretch the edit reached are kept from the index before it
 * (they are the same nodes, unmoved), and only the stretch and what follows are
 * read from the new scan. That is the same carrying-forward the writer's
 * drawing does with `editBetween`, applied to the calls by name.
 */
function nameIndex(s: Scan): Map<string, Node[]> {
  const kept = BY_NAME.get(s);
  if (kept) return kept;
  const edit = EDIT_OF.get(s);
  const old = edit ? NAME_INDEX_OF_MARK.get(edit.was) : undefined;
  const byName = new Map<string, Node[]>();
  if (old && edit) {
    for (const [name, arr] of old) {
      // `arr` is in scan order, so the calls before the stretch are a prefix.
      let lo = 0;
      let hi = arr.length;
      while (lo < hi) {
        const mid = (lo + hi) >> 1;
        if (arr[mid].from < edit.head) lo = mid + 1;
        else hi = mid;
      }
      if (lo > 0) byName.set(name, arr.slice(0, lo));
    }
    for (let i = lowerBound(s.nodes, edit.head, (n) => n.from); i < s.nodes.length; i++) {
      pushNamed(byName, s.nodes[i]);
    }
  } else {
    for (const n of s.nodes) pushNamed(byName, n);
  }
  BY_NAME.set(s, byName);
  NAME_INDEX_OF_MARK.set(markOfScan(s), byName);
  return byName;
}

/**
 * Every call spelt with one of these names, in document order.
 *
 * "Where is `#הערות_בסוף` called" was asked by filtering the node list, once
 * per question: the lint for notes that are collected and never printed asked
 * four times, the deferred scan under it three times more, and the channel
 * declarations three after that — each a pass over every call in the sefer to
 * find a handful, or none. The calls of a scan by name are worked out in one
 * pass and kept with it, so a question costs what it finds.
 *
 * Whether a call has its `#` is the asker's to check: the names are what is
 * indexed, and a bare name inside an argument list is a call too.
 */
export function nodesNamed(s: Scan, names: readonly string[]): readonly Node[] {
  const byName = nameIndex(s);
  let only: Node[] | null = null;
  let several: Node[] | null = null;
  const asked = new Set<string>();
  for (const name of names) {
    if (asked.has(name)) continue;
    asked.add(name);
    const held = byName.get(name);
    if (!held) continue;
    if (!only) only = held;
    else several = (several ?? only.slice()).concat(held);
  }
  if (!several) return only ?? [];
  // Each name's calls are in the scan's order already; two names' are not in
  // each other's. The scan's order is by `from`, and of two calls at one
  // offset the parent comes first.
  return several.sort((a, b) => a.from - b.from || a.depth - b.depth);
}

/** The node at this level containing `pos`, or none — one binary search. */
function atLevel(nodes: Node[], pos: number): Node | null {
  let lo = 0;
  let hi = nodes.length - 1;
  let ans: Node | null = null;
  // Rightmost `from <= pos`. Equal-from nodes are parent-first, so the last
  // match at this level is the one to bounds-check.
  while (lo <= hi) {
    const mid = (lo + hi) >> 1;
    if (nodes[mid].from <= pos) {
      ans = nodes[mid];
      lo = mid + 1;
    } else hi = mid - 1;
  }
  return ans && pos <= ans.to ? ans : null;
}

/** Every call containing `pos`, outermost first. */
export function stackAt(scan: Scan, pos: number): Node[] {
  const { levels } = nodeIndex(scan);
  const out: Node[] = [];
  for (let d = 0; d < levels.length; d++) {
    const n = atLevel(levels[d] ?? [], pos);
    if (n) out.push(n);
  }
  return out;
}

/** The scan of `doc` and the stack of nodes containing `pos`, read once. */
export function atPos(doc: string, pos: number): { scan: Scan; nodes: Node[] } {
  const found = scan(doc);
  return { scan: found, nodes: stackAt(found, pos) };
}

/**
 * Is `pos` inside this call's body — including a body whose `]` has not been
 * typed yet?
 *
 * `node.to` cannot answer this, and the reason is a decision worth keeping: a
 * call whose argument list or body never closed is **head-only**, because a
 * half-typed mark must never be *acted* on (`review.ts` states the same rule as
 * "an unclosed mark is not a mark" — accepting one would remove text nobody
 * selected). A reader of *state* wants the other answer, though. A writer who has
 * typed `#הדגשה[של` is inside bold and every keystroke until the `]` is, which is
 * what the frame scan already says: a `[` with no closer stays open to the end of
 * the text. Reading `node.bodies` alone said no, so B showed unpressed on the
 * line where the writer was plainly bold (#247).
 *
 * The two are read together here, in one place: a closed body by its range, and a
 * single unclosed one by the bracket the scan itself would have used — after the
 * argument list, when there is one.
 */
export function inBody(scan: Scan, n: Node, pos: number): boolean {
  if (n.bodies.some((b) => pos >= b.from && pos <= b.to)) return true;
  // Bodies that exist and do not hold `pos` settle it: nothing about the text
  // makes the caret inside one of them.
  if (n.bodies.length > 0) return false;
  let at = skipSpaceTab(scan.text, n.nameTo);
  if (n.args != null) at = skipSpaceTab(scan.text, n.args.to + 1);
  else if (scan.text[at] === "(") return false; // an unclosed argument list is not a body
  return scan.text[at] === "[" && pos > at;
}

/** Is `pos` inside a comment? */
export function inComment(scan: Scan, pos: number): boolean {
  return scan.comments.some((c) => pos >= c.from && pos < c.to);
}

/** The whole `[…]` body a position sits in, if any. */
export function bodyAt(scan: Scan, pos: number): Group | null {
  const { levels } = nodeIndex(scan);
  // Innermost wins, so walk from the deepest level out; a level holds at most
  // one containing node, and its bodies are in order (only one can hold `pos`).
  for (let d = levels.length - 1; d >= 0; d--) {
    const n = atLevel(levels[d] ?? [], pos);
    if (!n) continue;
    for (const b of n.bodies) if (pos >= b.from && pos <= b.to) return b;
  }
  return null;
}

