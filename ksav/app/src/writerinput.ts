// The writer view's one input layer (#148).
//
// The source and the drawn page disagree wherever the drawing hides something:
// a command's `#name[`, its `]`, a list's scaffolding, an escaping backslash.
// Every key that edits or moves in the writer goes through here, so that one set
// of rules answers where the caret really is and what a key means:
//
//  - typed and pasted characters are literal text (#162);
//  - Enter starts a paragraph, Shift+Enter a line break the page also has (#161);
//  - bold, italic and underline are switches (#163).
//
// It reads what is hidden from the writer's own drawing (`proseMode`), so there
// is no second opinion about what is on the screen.
//
// # One switch
//
// `writerInput` is the whole of the writer's rules and `writerRules` says they
// are on. A markup mode (keys mean what the source says) is the writer drawing
// without this extension.
//
// The functions above `the view` are pure over an `EditorState` that holds
// `proseMode`; they return what to dispatch.

import { ChangeSet, EditorState, Facet, Prec, Transaction } from "@codemirror/state";
import type { Extension, TransactionSpec } from "@codemirror/state";
import { EditorView, keymap } from "@codemirror/view";
import { isStyleCall, proseMode } from "./ksav-lang";
import { MARKUP_ESCAPES } from "./engine.gen";
import { docTextOf, scan } from "./spans";
import type { Node, Scan } from "./spans";

export { proseMode };

/** Whether the writer's input rules apply to this state. */
export const writerRules = Facet.define<boolean, boolean>({ combine: (v) => v.some(Boolean) });

export type Intent =
  | { type: "type"; text: string; from?: number; to?: number }
  | { type: "enter" }
  | { type: "lineBreak" }
  /** `name` is the command to write: bold, italic or underline, either spelling. */
  | { type: "toggle"; name: string };

// ---------------------------------------------------------------- what is hidden

interface Hidden {
  from: number;
  to: number;
  /** A widget that stands for something (a note, a table): deleted whole. */
  chip: boolean;
}

/** The replaced spans of the drawing that touch `pos`. */
function hiddenAt(state: EditorState, pos: number): Hidden[] {
  const out: Hidden[] = [];
  state.field(proseMode, false)?.deco.between(pos, pos, (from, to, value) => {
    if (!value.point || to <= from) return;
    // A widget whose source ends with `[` is an opening (a list bullet, the
    // setup head, the gap between two bodies), not a thing of its own.
    const chip = !!value.spec.widget && state.doc.sliceString(to - 1, to) !== "[";
    out.push({ from, to, chip });
  });
  return out;
}

const starting = (state: EditorState, pos: number) => hiddenAt(state, pos).find((h) => h.from === pos);

/** The first and last source position drawn at the same place as `pos`. */
function left(state: EditorState, pos: number): number {
  for (;;) {
    const h = hiddenAt(state, pos).find((s) => s.from < pos && pos <= s.to && !s.chip);
    if (!h) return pos;
    pos = h.from;
  }
}
function right(state: EditorState, pos: number): number {
  for (;;) {
    const h = hiddenAt(state, pos).find((s) => s.from <= pos && pos < s.to && !s.chip);
    if (!h) return pos;
    pos = h.to;
  }
}

/** Whether an odd run of backslashes ends at `pos`. */
function escapedAt(doc: string, pos: number): boolean {
  let n = 0;
  while (doc[pos - 1 - n] === "\\") n++;
  return n % 2 === 1;
}

// ---------------------------------------------------------------- where text may go

const lineStart = (doc: string, pos: number) => (pos <= 0 ? 0 : doc.lastIndexOf("\n", pos - 1) + 1);
const lineEnd = (doc: string, pos: number) => {
  const i = doc.indexOf("\n", pos);
  return i < 0 ? doc.length : i;
};

/** The frame `pos` is inside, innermost. */
function frameAt(s: Scan, pos: number) {
  let found = null;
  for (const f of s.frames) if (f.open < pos && pos <= f.close) found = f;
  return found;
}

/** Whether a character written at `pos` is text on the page. */
function textPos(state: EditorState, s: Scan, pos: number): boolean {
  const doc = s.text;
  if (hiddenAt(state, pos).some((h) => h.from < pos && pos < h.to)) return false;
  if (pos < doc.length && escapedAt(doc, pos)) return false;
  const f = frameAt(s, pos);
  if (f && doc[f.open] !== "[") return false;
  for (const n of s.nodes) {
    if (n.from >= pos) break;
    const open = n.args ? n.args.from - 1 : n.bodies[0] ? n.bodies[0].from - 1 : n.nameTo - 1;
    if (pos <= open) return false;
    if (n.bodies.some((b, i) => i < n.bodies.length - 1 && pos === b.to + 1)) return false;
  }
  return true;
}

/** A line of running prose: a single newline after it is a space on the page. */
function isProse(line: string): boolean {
  const t = line.trim();
  return !!t && !t.endsWith(")") && !t.endsWith("\\") && !/^#(כותרת|h[1-6]|סימן|שער)/u.test(t);
}

/**
 * Whether `pos` is on the blank line that only separates two paragraphs: drawn
 * as their spacing, and no place to stand. In a run of blank lines every other
 * one is a paragraph of its own (`a`, gap, empty, gap, `b`).
 */
function separator(doc: string, pos: number): boolean {
  let start = lineStart(doc, pos);
  if (doc.slice(start, lineEnd(doc, pos)).trim()) return false;
  let blank = 0;
  while (start > 0) {
    const prevStart = lineStart(doc, start - 1);
    const line = doc.slice(prevStart, start - 1);
    if (line.trim()) return blank % 2 === 0 && isProse(line);
    blank++;
    start = prevStart;
  }
  return false;
}

/** Whether `pos` is on the hidden line that opens a list: the place above it. */
export function aboveTheCall(doc: string, pos: number): number | null {
  const start = lineStart(doc, pos);
  const opening = /^([ \t]*)#[^\s#()[\]]+\((?:[^()[\]]*,)?[ \t]*$/u.exec(doc.slice(start, pos));
  if (!opening || !/^[ \t]*\r?\n\s*[^\s#()[\],]+\[/u.test(doc.slice(pos, pos + 200))) return null;
  return start + opening[1].length;
}

/** Whether the caret may rest at `pos`. */
function stop(state: EditorState, s: Scan, pos: number): boolean {
  return textPos(state, s, pos) && !separator(s.text, pos);
}

/**
 * The rule of #148: where a caret put at `pos` really stands.
 *
 * Positions with only hidden source between them are one place on the screen.
 * There the caret takes the formatting of the character before it, as in Word,
 * and at the start of a line that of the character after it. A position that is
 * not beside anything hidden is left alone.
 */
export function place(state: EditorState, pos: number, forward = true): number {
  const s = scan(docTextOf(state.doc));
  const doc = s.text;
  if (aboveTheCall(doc, pos) !== null) return pos;
  const a = left(state, pos);
  const b = right(state, pos);
  if (a === pos && b === pos && stop(state, s, pos)) return pos;
  const spots = [a];
  for (let p = a; p < b; ) {
    const h = starting(state, p);
    p = h ? h.to : p + 1;
    spots.push(p);
  }
  const good = spots.filter((p) => stop(state, s, p));
  if (good.length) return a === 0 || doc[a - 1] === "\n" ? good[good.length - 1] : good[0];
  const look = (step: 1 | -1) => {
    for (let p = pos + step; p >= 0 && p <= doc.length; p += step) if (stop(state, s, p)) return p;
    return null;
  };
  return look(forward ? 1 : -1) ?? look(forward ? -1 : 1) ?? pos;
}

// ---------------------------------------------------------------- literal text

/** Markup that `typstContent` does not list: the non-breaking space. */
const ALWAYS = MARKUP_ESCAPES + "`~";

/**
 * `text` as source that prints exactly `text` when written at `at` of `doc`.
 *
 * Newlines are paragraphs, as a paste into Word makes them.
 */
export function literal(text: string, doc: string, at: number): string {
  const paragraphs = text.replace(/\r\n?/gu, "\n").split(/\n+/u);
  const before = doc.slice(lineStart(doc, at), at);
  let out = "";
  paragraphs.forEach((para, i) => {
    if (i) out += "\n\n";
    // What stands on the line in front of this paragraph.
    let line = i ? "" : before;
    let prev = i ? "" : before.slice(-1);
    let prevEscaped = !i && escapedAt(doc, at - 1);
    for (const c of para) {
      const opensLine = /(?:^|\[)\s*$/u.test(line);
      let esc = ALWAYS.includes(c);
      if (c === "/") esc = (prev === "/" && !prevEscaped) || opensLine || doc[at] === "/" || doc[at] === "*";
      else if ("-+=".includes(c)) esc = opensLine;
      else if (c === ".") esc = /(?:^|\[)\s*\d+$/u.test(line) || ((prev === "]" || prev === ")") && !prevEscaped);
      else if (c === "(") esc = (prev === "]" || prev === ")") && !prevEscaped;
      const piece = esc ? "\\" + c : c;
      out += piece;
      line += piece;
      prev = c;
      prevEscaped = esc;
    }
  });
  return out;
}

/** A bare `#name` at `at` would swallow these characters into itself. */
function glue(s: Scan, at: number, text: string): string {
  if (!/^[\p{L}\p{N}\p{M}_\-.(]/u.test(text)) return "";
  const bare = s.nodes.some((n) => n.hash && n.to === at && !n.args && !n.bodies.length);
  return bare ? ";" : "";
}

// ---------------------------------------------------------------- typing

interface One {
  from: number;
  to: number;
  insert: string;
  caret: number;
}

const spec = (o: One, userEvent: string): TransactionSpec => ({
  changes: { from: o.from, to: o.to, insert: o.insert },
  selection: { anchor: o.caret },
  scrollIntoView: true,
  userEvent,
});

/** The source edit that types `text` over `from`..`to`. */
function typed(state: EditorState, from: number, to: number, text: string): One {
  const s = scan(docTextOf(state.doc));
  const doc = s.text;
  if (from === to) {
    const above = aboveTheCall(doc, from);
    if (above !== null) {
      // A paragraph of its own above the list.
      const lit = literal(text, "", 0);
      return { from: above, to: above, insert: lit + "\n", caret: above + lit.length };
    }
    if (!textPos(state, s, from)) from = to = place(state, from);
  }
  let lit = literal(text, doc, from);
  let head = glue(s, from, lit);
  let tail = "";
  // Text on an empty line is a paragraph of its own, not the end of the last.
  if (from === to && lit.trim() && !doc.slice(lineStart(doc, from), lineEnd(doc, from)).trim()) {
    const start = lineStart(doc, from);
    const end = lineEnd(doc, from);
    if (start > 0 && isProse(doc.slice(lineStart(doc, start - 1), start - 1))) head = "\n";
    if (end < doc.length && doc.slice(end + 1, lineEnd(doc, end + 1)).trim() && doc[end + 1] !== "#") tail = "\n";
  }
  return { from, to, insert: head + lit + tail, caret: from + head.length + lit.length };
}

// ---------------------------------------------------------------- Enter

/** The calls whose bodies hold `pos`, outermost first. */
function around(s: Scan, pos: number): { n: Node; body: { from: number; to: number } }[] {
  const out: { n: Node; body: { from: number; to: number } }[] = [];
  for (const n of s.nodes) {
    if (n.from >= pos) break;
    const body = n.bodies.find((b) => b.from <= pos && pos <= b.to);
    if (body) out.push({ n, body });
  }
  return out;
}

const openerOf = (s: Scan, n: Node) => s.text.slice(n.from, n.bodies[0].from);

/** Enter at `pos`, a caret. Null when there is nothing to do. */
function entered(state: EditorState, pos: number): One | null {
  const s = scan(docTextOf(state.doc));
  const doc = s.text;
  if (!textPos(state, s, pos)) pos = place(state, pos);
  const chain = around(s, pos);
  if (chain.some((c) => c.n.role === "cell")) return broken(state, pos);
  const at = chain.map((c) => c.n.role).lastIndexOf("item");
  if (at >= 0) return enteredItem(s, pos, chain.slice(at));

  // The formatting around the caret, innermost last, up to the first call that
  // is not formatting (a note keeps its paragraphs to itself).
  let first = chain.length;
  while (first > 0 && chain[first - 1].n.bodies.length === 1 && isStyleCall(chain[first - 1].n)) first--;
  const styles = chain.slice(first);
  let p = pos;
  while (styles.length) {
    const inner = styles[styles.length - 1];
    if (p === inner.body.to) p = inner.n.to;
    else if (p === inner.body.from) p = inner.n.from;
    else break;
    styles.pop();
  }
  const start = lineStart(doc, p);
  if (!styles.length && !doc.slice(start, lineEnd(doc, p)).trim()) {
    // After a line break, Enter makes it a paragraph.
    if (start > 1 && doc[start - 2] === "\\" && escapedAt(doc, start - 1)) {
      return { from: start - 2, to: p, insert: "\n\n", caret: start };
    }
    // An empty paragraph already: a second one would not be on the page.
    return null;
  }
  const close = "]".repeat(styles.length);
  const open = styles.map((c) => openerOf(s, c.n)).join("");
  return { from: p, to: p, insert: close + "\n\n" + open, caret: p + close.length + 2 + open.length };
}

/** Enter inside a list item: split it, or end the list on an empty one. */
function enteredItem(s: Scan, pos: number, chain: { n: Node; body: { from: number; to: number } }[]): One {
  const doc = s.text;
  const item = chain[0].n;
  const body = chain[0].body;
  const list = item.parent;
  const words = doc.slice(body.from, body.to);
  if (list && list.role === "list" && list.args && !words.replace(/#[^\s#()[\]]+\[|\]/gu, "").trim()) {
    const items = list.children.filter((c) => c.role === "item" && c.bodies[0]);
    const i = items.indexOf(item);
    const head = doc.slice(list.from, items[0].from);
    const kept = (some: Node[]) => (some.length ? head + some.map((c) => doc.slice(c.from, c.to)).join(",\n  ") + ",\n)" : "");
    const before = kept(items.slice(0, Math.max(0, i)));
    const after = kept(items.slice(i + 1));
    const lead = before ? before + "\n\n" : "";
    return { from: list.from, to: list.to, insert: lead + (after ? "\n\n" + after : ""), caret: list.from + lead.length };
  }
  const styles = chain.slice(1).filter((c) => c.n.bodies.length === 1 && isStyleCall(c.n));
  const close = "]".repeat(styles.length);
  const open = styles.map((c) => openerOf(s, c.n)).join("");
  const start = lineStart(doc, item.from);
  const indent = /^[ \t]*/u.exec(doc.slice(start, item.from))![0];
  const next = `],\n${indent}${doc.slice(item.from, body.from)}`;
  return { from: pos, to: pos, insert: close + next + open, caret: pos + close.length + next.length + open.length };
}

/** Shift+Enter: Typst's own line break, which the editor and the page both show. */
function broken(state: EditorState, pos: number): One {
  const s = scan(docTextOf(state.doc));
  if (!textPos(state, s, pos)) pos = place(state, pos);
  return { from: pos, to: pos, insert: "\\\n", caret: pos + 2 };
}

/**
 * What the key `intent` does to the document: `{}` when the key is the writer's
 * and changes nothing.
 */
export function writerEdit(state: EditorState, intent: Intent): TransactionSpec {
  const main = state.selection.main;
  if (intent.type === "type") {
    return spec(typed(state, intent.from ?? main.from, intent.to ?? main.to, intent.text), "input.type");
  }
  if (intent.type === "toggle") return toggled(state, intent.name);
  // A selection is deleted first, and the key then acts on what is left.
  const cut: ChangeSet = state.changes(main.empty ? [] : { from: main.from, to: main.to });
  const after = main.empty
    ? state
    : state.update({ changes: cut, selection: { anchor: main.from } }).state;
  const pos = after.selection.main.head;
  const o = intent.type === "enter" ? entered(after, pos) : broken(after, pos);
  if (!o) return main.empty ? {} : { changes: cut, selection: { anchor: pos }, userEvent: "delete.selection" };
  const next = after.changes({ from: o.from, to: o.to, insert: o.insert });
  return { changes: cut.compose(next), selection: { anchor: o.caret }, scrollIntoView: true, userEvent: "input" };
}

// ---------------------------------------------------------------- the switches (#163)

const SWITCHES = [
  ["הדגשה", "bold"],
  ["נטוי", "italic"],
  ["קו_תחתון", "uline", "underline"],
];

/** The command a snippet switches, when it is one of the three switches. */
export function switchOf(snippet: string): string | null {
  const name = /^#([^\s[\]()|]+)\[\|\]$/u.exec(snippet.trim())?.[1];
  return name && SWITCHES.some((s) => s.includes(name)) ? name : null;
}

interface Change {
  from: number;
  to?: number;
  insert?: string;
}

/** The switch pressed with nothing selected. */
function toggledAt(state: EditorState, name: string, same: (n: Node) => boolean): TransactionSpec {
  const s = scan(docTextOf(state.doc));
  const doc = s.text;
  let pos = state.selection.main.head;
  if (!textPos(state, s, pos)) pos = place(state, pos);
  const chain = around(s, pos);
  const at = chain.map((c) => same(c.n)).lastIndexOf(true);
  const done = (o: One) => spec(o, "input");
  const move = (caret: number): TransactionSpec => ({ selection: { anchor: caret }, scrollIntoView: true });
  if (at < 0) {
    // Just past the end of this formatting: back into it.
    const closed = s.nodes.find((n) => same(n) && n.to === pos && n.bodies.length === 1);
    if (closed) return move(closed.bodies[0].to);
    const open = `${glue(s, pos, "#") ? ";" : ""}#${name}[`;
    return done({ from: pos, to: pos, insert: open + "]", caret: pos + open.length });
  }
  const { n, body } = chain[at];
  const inner = chain.slice(at + 1).filter((c) => c.n.bodies.length === 1 && isStyleCall(c.n));
  if (body.from === body.to) return done({ from: n.from, to: n.to, insert: "", caret: n.from });
  const opens = inner.map((c) => openerOf(s, c.n)).join("");
  const closes = "]".repeat(inner.length);
  // Nothing but closing brackets to one side: step out of that side.
  const outside = /^\]*$/u.test(doc.slice(pos, body.to)) ? n.to : /^(?:#[^\s#()[\]]+\[)*$/u.test(doc.slice(body.from, pos)) ? n.from : null;
  if (outside !== null) {
    if (!inner.length) return move(outside);
    return done({ from: outside, to: outside, insert: opens + closes, caret: outside + opens.length });
  }
  const head = closes + "]" + opens;
  return done({ from: pos, to: pos, insert: head + closes + openerOf(s, n) + opens, caret: pos + head.length });
}

/** The switch pressed over a selection: off where all of it is on, else on. */
function toggledOver(state: EditorState, name: string, same: (n: Node) => boolean): TransactionSpec {
  const s = scan(docTextOf(state.doc));
  const doc = s.text;
  let { from, to } = state.selection.main;
  if (escapedAt(doc, from)) from--;
  if (escapedAt(doc, to)) to++;
  // What the selection only half covers is cut around: the scaffolding of
  // calls that reach outside it, and line breaks.
  const cuts: { from: number; to: number }[] = [];
  for (const n of s.nodes) {
    if (n.to <= from || n.from >= to || (n.from >= from && n.to <= to)) continue;
    const list = n.role === "list" && n.args;
    if (!list && !n.bodies.length) continue;
    cuts.push({ from: n.from, to: list ? n.args!.from : n.bodies[0].from });
    cuts.push({ from: list ? n.args!.to : n.bodies[n.bodies.length - 1].to, to: n.to });
  }
  for (const m of doc.slice(from, to).matchAll(/(?:\\?\n[ \t,]*)+/gu)) {
    cuts.push({ from: from + m.index, to: from + m.index + m[0].length });
  }
  cuts.sort((a, b) => a.from - b.from);
  const pieces: { from: number; to: number }[] = [];
  let p = from;
  for (const c of [...cuts, { from: to, to }]) {
    let a = p;
    let b = Math.min(c.from, to);
    while (a < b && /\s/u.test(doc[a])) a++;
    while (b > a && /\s/u.test(doc[b - 1])) b--;
    if (a < b) pieces.push({ from: a, to: b });
    p = Math.max(p, c.to);
  }
  if (!pieces.length) return {};
  const marks = s.nodes.filter((n) => same(n) && n.bodies.length === 1);
  const on = (x: { from: number; to: number }) =>
    marks.some((n) => (n.bodies[0].from <= x.from && x.to <= n.bodies[0].to) || (n.from === x.from && n.to === x.to));
  const changes: Change[] = [];
  if (pieces.every(on)) {
    for (const n of marks) {
      const body = n.bodies[0];
      if (n.to <= from || n.from >= to) continue;
      let a = Math.max(from, body.from);
      let b = Math.min(to, body.to);
      // A call inside is not cut in two: the edge moves round it.
      for (const m of s.nodes) {
        if (m.from <= n.from || m.to > body.to) continue;
        if (m.from < a && a < m.to) a = m.from;
        if (m.from < b && b < m.to) b = m.to;
      }
      if (a >= b) continue;
      changes.push(a > body.from ? { from: a, insert: "]" } : { from: n.from, to: body.from });
      changes.push(b < body.to ? { from: b, insert: openerOf(s, n) } : { from: body.to, to: n.to });
    }
  } else {
    for (const x of pieces) {
      if (on(x)) continue;
      changes.push({ from: x.from, insert: `#${name}[` });
      for (const n of marks) {
        if (n.from < x.from || n.to > x.to) continue;
        changes.push({ from: n.from, to: n.bodies[0].from }, { from: n.bodies[0].to, to: n.to });
      }
      changes.push({ from: x.to, insert: "]" });
    }
  }
  const set = state.changes(changes);
  return {
    changes: set,
    selection: { anchor: set.mapPos(pieces[0].from, 1), head: set.mapPos(pieces[pieces.length - 1].to, -1) },
    scrollIntoView: true,
    userEvent: "input",
  };
}

function toggled(state: EditorState, name: string): TransactionSpec {
  const names = SWITCHES.find((s) => s.includes(name)) ?? [name];
  const same = (n: Node) => names.includes(n.name);
  return (state.selection.main.empty ? toggledAt : toggledOver)(state, name, same);
}

// ---------------------------------------------------------------- paste

let copied = "";

/** Whether `text` is source whose brackets all close. */
function whole(text: string): boolean {
  const s = scan(text);
  return s.frames.every((f) => f.close < text.length || text[f.open] === "#") && s.delims.every((d) => !d.structural || (d.opener ? s.closes.has(d.pos) : [...s.closes.values()].includes(d.pos)));
}

/**
 * What a paste of `text` writes: literal text, except what was copied from the
 * writer itself, which keeps its formatting.
 */
export function pasted(state: EditorState, text: string): string {
  const plain = text.replace(/\r\n?/gu, "\n");
  if (plain === copied && whole(plain)) return plain;
  const at = state.selection.main.from;
  return literal(plain, docTextOf(state.doc), at);
}

// ---------------------------------------------------------------- the view

/** Caret moves and drops from elsewhere obey the same rule as the keys. */
export const writerFilter = EditorState.transactionFilter.of((tr) => {
  if (!tr.startState.field(proseMode, false)) return tr;
  if (!tr.docChanged) {
    const sel = tr.newSelection.main;
    if (!tr.selection || !sel.empty || !tr.isUserEvent("select")) return tr;
    const p = place(tr.startState, sel.head, sel.head >= tr.startState.selection.main.head);
    return p === sel.head ? tr : [tr, { selection: { anchor: p }, sequential: true }];
  }
  if (!tr.isUserEvent("input.paste") && !tr.isUserEvent("input.drop")) return tr;
  const s = scan(docTextOf(tr.startState.doc));
  const changes: { from: number; to: number; insert: string }[] = [];
  let caret = -1;
  tr.changes.iterChanges((from, to, _fromB, _toB, inserted) => {
    let text = inserted.toString();
    if (from === to && text.trim()) {
      const above = aboveTheCall(s.text, from);
      if (above !== null) {
        from = to = above;
        caret = above + text.length;
        text += "\n";
      } else if (!textPos(tr.startState, s, from)) {
        from = to = place(tr.startState, from);
        caret = from + text.length;
      }
    }
    changes.push({ from, to, insert: text });
  });
  if (caret < 0) return tr;
  const time = tr.annotation(Transaction.time);
  return {
    changes: tr.startState.changes(changes),
    selection: { anchor: caret },
    userEvent: tr.annotation(Transaction.userEvent),
    annotations: time === undefined ? [] : [Transaction.time.of(time)],
    scrollIntoView: tr.scrollIntoView,
  };
});

function press(view: EditorView, intent: Intent): boolean {
  if (!view.state.field(proseMode, false) || view.state.readOnly) return false;
  const s = writerEdit(view.state, intent);
  if (s.changes || s.selection) view.dispatch(s);
  return true;
}

export const writerInput: Extension = [
  writerRules.of(true),
  writerFilter,
  // Ahead of bracket pairing and every other input handler: what the writer
  // types is the text, nothing added. A composition is left to the browser.
  Prec.highest(
    EditorView.inputHandler.of((view, from, to, text) => {
      if (view.composing || !text) return false;
      return press(view, { type: "type", text, from, to });
    }),
  ),
  // Above the structure keys, whose list operations wait for the engine and
  // could lose an Enter typed at speed (#167).
  Prec.highest(
    keymap.of([
      { key: "Enter", run: (v) => press(v, { type: "enter" }), shift: (v) => press(v, { type: "lineBreak" }) },
    ]),
  ),
  EditorView.clipboardInputFilter.of((text, state) => pasted(state, text)),
  EditorView.clipboardOutputFilter.of((text) => (copied = text)),
];
