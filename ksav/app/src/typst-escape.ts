// Escaping user text into Typst markup, for the panels that generate calls.
//
// The engine is careful about this — `typst_str` in `engine/src/lib.rs` doubles
// the backslash before escaping the quote, with a test pinning that order — but
// the editor generates far more markup than the engine and was not. Several
// panels interpolated a `prompt()` or a text field straight into a call:
//
//   #הערת_עורך[<text>]            a `]` in the text closed the call early
//   #מקטע_עמוד(כותרת_עליונה: "<h>")  a trailing `\` escaped the closing quote
//
// Both corrupt the document with no diagnostic the writer could act on. This is
// the one shared escaper every such panel now goes through.

import { MARKUP_ESCAPES } from "./engine.gen";

/**
 * Escape a value for a Typst string literal — the `"…"` form.
 *
 * The backslash must be doubled *first*: escaping the quote first would turn `"`
 * into `\"`, and doubling backslashes afterwards would then turn that backslash
 * into `\\"`, closing the literal. Mirrors the engine's `typst_str` exactly.
 */
export function typstString(s: string): string {
  return '"' + s.replace(/\\/g, "\\\\").replace(/"/g, '\\"') + '"';
}

/**
 * Escape a value for a Typst *content* body — the `[…]` form.
 *
 * Here the danger is different from a string literal: an unbalanced `]` closes
 * the enclosing call, a `#` starts a code expression, a `$` opens maths, and a
 * trailing `\` escapes whatever follows. `[` is escaped as well as `]`, so a
 * balanced pair the writer typed does not turn into a nested content block.
 *
 * **The list is not written here.** It was — `/([[\]#$])/`, five characters —
 * while `girsa-ksav`'s escaper had ten, and both of them write
 * `#מראה_מקום(מקור: …)[…]` out of the same Girsa `display` string. The five
 * this side was missing are `*` (strong), `_` (emph), `<` and `>` (a label) and
 * `@` (a ref); Sefaria titles contain them. Same feature, two doors, two
 * documents, and neither list had any way to learn about the other.
 *
 * `engine/src/escape.rs` owns it now and it arrives here as a value.
 */
export function typstContent(s: string): string {
  let out = "";
  const chars = [...s];
  for (const [i, c] of chars.entries()) {
    // `//` and `/*` open comments anywhere in a content body and a backtick
    // opens raw text — each eats the rest of the quote, closing bracket and
    // all. They are escaped here rather than added to `MARKUP_ESCAPES`, which
    // is the engine's list of single-character markers.
    // A slash on its own is ordinary text.
    const opensComment = c === "/" && (chars[i + 1] === "/" || chars[i + 1] === "*" || chars[i - 1] === "/" || chars[i - 1] === "*");
    if (MARKUP_ESCAPES.includes(c) || c === "`" || opensComment) out += "\\";
    out += c;
  }
  return out;
}
