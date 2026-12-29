// The writer view's one input layer (#148).
//
// The source and the drawn page disagree wherever the drawing hides something:
// a command's `#name[`, its `]`, a list's scaffolding, an escaping backslash.
// Every key that edits or moves in the writer goes through here, so that one set
// of rules answers where the caret really is and what a key means:
//
//  - typed and pasted characters are literal text (#162);
//  - Enter starts a paragraph, Shift+Enter a line break the page also has (#161);
//  - bold, italic and underline are switches (#163);
//  - Backspace and Delete remove characters, not formatting (#164);
//  - every arrow press moves on the screen (#165);
//  - "- " and "1. " start a list, and Backspace or Undo gives them back (#166);
//  - a single newline in prose is drawn as the space the page has (#161).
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

import { Annotation, ChangeSet, EditorSelection, EditorState, Facet, findClusterBreak, Prec, StateEffect, StateField, Transaction } from "@codemirror/state";
import type { Extension, TransactionSpec } from "@codemirror/state";
import { Decoration, Direction, EditorView, keymap, ViewPlugin, WidgetType } from "@codemirror/view";
import type { DecorationSet, ViewUpdate } from "@codemirror/view";
import { cellEditing, cellHolding, drawnTableAt, forwardedEdit, isInlineCall, isStyleCall, mend, proseMode, TableWidget } from "./ksav-lang";
import { isolateHistory, undo } from "@codemirror/commands";
import { MARKUP_ESCAPES } from "./engine.gen";
import { docTextOf, inComment, scan } from "./spans";
import type { Node, Scan } from "./spans";
import { writerRules } from "./writerrules";
import { carried, carryAttribute } from "./carried";
import { handOver, prepare, prepared, unprepare } from "./outward";

export { proseMode, writerRules };

export type Intent =
  | { type: "type"; text: string; from?: number; to?: number }
  | { type: "enter" }
  | { type: "lineBreak" }
  | { type: "backspace" }
  | { type: "delete" }
  /** `name` is the command to write: bold, italic or underline, either spelling. */
  | { type: "toggle"; name: string };

// ---------------------------------------------------------------- what is hidden

interface Hidden {
  from: number;
  to: number;
  /** A widget that stands for something (a note, a table): deleted whole. */
  chip: boolean;
  /** A heading or list mark, or an unknown call's opening: Backspace takes it off. */
  unwrap: boolean;
}

/** Whether `pos` is in a cell of the table at `from`, and so is the caret. */
function inEditedCell(state: EditorState, from: number, pos: number): boolean {
  if (!state.facet(cellEditing)) return false;
  const table = drawnTableAt(state, from);
  const main = state.selection.main;
  return !!table && cellHolding(table, main.from, main.to) >= 0 && cellHolding(table, pos, pos) >= 0;
}

/** The replaced spans of the drawing that touch `pos`. */
function hiddenAt(state: EditorState, pos: number): Hidden[] {
  const out: Hidden[] = [];
  state.field(proseMode, false)?.deco.between(pos, pos, (from, to, value) => {
    if (!value.point || to <= from) return;
    // The cell being edited in place is words, not part of a drawn chip.
    if (value.spec.widget instanceof TableWidget && inEditedCell(state, from, pos)) return;
    // A widget whose source ends with `[` is an opening (a list bullet, the
    // setup head, the gap between two bodies), not a thing of its own.
    const unwrap = !!value.spec.unwrap;
    const chip = !unwrap && !!value.spec.widget && state.doc.sliceString(to - 1, to) !== "[";
    out.push({ from, to, chip, unwrap });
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

// ---------------------------------------------------------------- soft newlines (#161)

/** A line that opens a block of its own: heading, list marker, raw, label. */
const BLOCK_LINE = /^(=+(\s|$)|[-+/]\s|\d+\.\s|```|<[\p{L}\p{N}_:.-]+>|\/\/)/u;
/** A line that the line after it never continues. */
const CLOSED_LINE = /^(=+\s|[-+/]\s|\d+\.\s|\/\/|#(let|set|show|import|include)\b)/u;

/**
 * The newlines in `from`..`to` that the page prints as a space: both lines are
 * running text of one paragraph. Each span is the newline and the next line's
 * indentation. Where it is not certain, the line stays broken.
 */
export function softBreaks(s: Scan, from = 0, to = s.text.length): { from: number; to: number }[] {
  const doc = s.text;
  const out: { from: number; to: number }[] = [];
  const first = doc.indexOf("\n", from);
  if (first < 0 || first >= to) return out;
  // Where a call that is not running text begins and ends.
  const inline = new Set<number>();
  const blockEnds = new Set<number>();
  for (const n of s.nodes) {
    if (!n.hash) continue;
    if (isInlineCall(n)) inline.add(n.from);
    else blockEnds.add(n.to);
  }
  const quiet = [...s.comments, ...s.raws].sort((a, b) => a.from - b.from);
  const open: Scan["frames"] = [];
  let f = 0;
  let q = 0;
  for (let p = first; p >= 0 && p < to; p = doc.indexOf("\n", p + 1)) {
    while (f < s.frames.length && s.frames[f].open < p) open.push(s.frames[f++]);
    while (open.length && open[open.length - 1].close < p) open.pop();
    if (open.length && doc[open[open.length - 1].open] !== "[") continue;
    while (q < quiet.length && quiet[q].to <= p) q++;
    if (q < quiet.length && quiet[q].from <= p) continue;
    const before = doc.slice(lineStart(doc, p), p).trimEnd();
    const after = doc.slice(p + 1, lineEnd(doc, p + 1));
    const next = after.trimStart();
    const head = before.trimStart();
    if (!head || !next.trim()) continue;
    // An odd run of backslashes is a line break the page has.
    if (escapedAt(before, before.length)) continue;
    if (CLOSED_LINE.test(head) || BLOCK_LINE.test(next)) continue;
    if (/[[(,]$/u.test(head) && !escapedAt(before, before.length - 1)) continue;
    if (/^[\])]/u.test(next) || head.endsWith("```")) continue;
    const start = p + 1 + (after.length - next.length);
    if (next.startsWith("#") && !inline.has(start)) continue;
    const end = lineStart(doc, p) + before.length;
    if (blockEnds.has(end) || (before.endsWith(";") && blockEnds.has(end - 1))) continue;
    out.push({ from: p, to: start });
  }
  return out;
}

const isSoft = (s: Scan, p: number) => s.text[p] === "\n" && softBreaks(s, p, p + 1).length > 0;

class SpaceWidget extends WidgetType {
  eq(): boolean {
    return true;
  }
  toDOM(): HTMLElement {
    const span = document.createElement("span");
    span.textContent = " ";
    return span;
  }
  ignoreEvent(): boolean {
    return false;
  }
}

const softSpace = Decoration.replace({ widget: new SpaceWidget() });

const spacesIn = (state: EditorState, from: number, to: number) =>
  softBreaks(scan(docTextOf(state.doc)), from, to).map((r) => softSpace.range(r.from, r.to));

/**
 * The file keeps its newlines; only the drawing joins them. Kept apart from the
 * prose drawing, so `hiddenAt` still sees these as places the caret can stand.
 */
const softLines = StateField.define<DecorationSet>({
  create: (state) => Decoration.set(spacesIn(state, 0, state.doc.length)),
  update(was, tr) {
    if (!tr.docChanged) return was;
    let lo = Infinity;
    let hi = -1;
    tr.changes.iterChangedRanges((_a, _b, from, to) => {
      lo = Math.min(lo, from);
      hi = Math.max(hi, to);
    });
    const doc = tr.state.doc;
    // The lines the edit is on, and one to each side: a join reads both.
    const from = doc.line(Math.max(1, doc.lineAt(lo).number - 1)).from;
    const to = doc.line(Math.min(doc.lines, doc.lineAt(hi).number + 1)).to;
    return was.map(tr.changes).update({
      filterFrom: from,
      filterTo: to,
      filter: () => false,
      add: spacesIn(tr.state, Math.max(0, from - 1), to + 1),
      sort: true,
    });
  },
  provide: (f) => [
    EditorView.decorations.from(f),
    EditorView.atomicRanges.of((view) => view.state.field(f)),
  ],
});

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

/**
 * One arrow press from `head` (#165): raw moves are taken until the caret is
 * drawn somewhere else, then put where #148 says. `move` is one raw move; the
 * view passes its own, which knows the direction of the text.
 */
export function step(state: EditorState, head: number, forward: boolean, move?: (pos: number) => number): number {
  const s = scan(docTextOf(state.doc));
  const doc = s.text;
  const next =
    move ??
    ((p: number) => {
      const h = hiddenAt(state, p).find((x) => (forward ? x.from === p : x.to === p));
      return h ? (forward ? h.to : h.from) : findClusterBreak(doc, p, forward);
    });
  // One place on the screen, however many positions in the source.
  const spot = (p: number) => left(state, p);
  const start = spot(head);
  let at = head;
  for (let i = 0; i < 200; i++) {
    let to = next(at);
    if (to === at) return head;
    const inside = hiddenAt(state, to).find((h) => h.from < to && to < h.to);
    if (inside) to = to > at ? inside.to : inside.from;
    const ahead = to > at;
    at = to;
    if (spot(at) === start || !stop(state, s, at)) continue;
    return place(state, at, ahead);
  }
  return head;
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

/** An edit these rules worked out themselves: the filter below leaves it be. */
const ownEdit = Annotation.define<boolean>();

function spec(state: EditorState, o: One, userEvent: string): TransactionSpec {
  const mended = mend(scan(docTextOf(state.doc)), o, scan);
  return {
    annotations: ownEdit.of(true),
    changes: { from: mended.from, to: mended.to, insert: mended.insert },
    selection: { anchor: mended.caret },
    scrollIntoView: true,
    userEvent,
  };
}

/** The source edit that types `text` over `from`..`to`. */
function typed(state: EditorState, from: number, to: number, text: string): One {
  const s = scan(docTextOf(state.doc));
  const doc = s.text;
  // Raw text is printed as it is written: nothing in it is escaped.
  if (from === to && s.raws.some((r) => r.from < from && from < r.to)) return { from, to, insert: text, caret: from + text.length };
  if (from !== to) {
    const taken = cutRange(s, from, to);
    const cut = state.changes({ from: taken.from, to: taken.to, insert: taken.insert });
    const after = state.update({ changes: cut, selection: { anchor: taken.caret } }).state;
    const o = typed(after, taken.caret, taken.caret, text);
    const next = after.changes({ from: o.from, to: o.to, insert: o.insert });
    const all = cut.compose(next);
    let lo = from;
    let hi = to;
    let delta = 0;
    all.iterChangedRanges((a, b) => {
      lo = Math.min(lo, a);
      hi = Math.max(hi, b);
    });
    delta = all.newLength - all.length;
    return { from: lo, to: hi, insert: all.apply(state.doc).sliceString(lo, hi + delta), caret: o.caret };
  }
  if (from === to) {
    const above = aboveTheCall(doc, from);
    if (above !== null) {
      // A paragraph of its own above the list.
      const lit = literal(text, "", 0);
      return { from: above, to: above, insert: lit + "\n", caret: above + lit.length };
    }
    if (!textPos(state, s, from)) from = to = place(state, from);
  }
  const lit = literal(text, doc, from);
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

// ---------------------------------------------------------------- composition (#162)

/**
 * IME and mobile keyboards write into the DOM themselves, and an edit made
 * under a composition breaks it. So composed text goes into the source as it
 * comes, its place is remembered here, and it is made literal once the
 * composition is over.
 */
const composedDone = StateEffect.define<null>();

export const composedText = StateField.define<readonly { from: number; to: number }[]>({
  create: () => [],
  update(was, tr) {
    if (tr.effects.some((e) => e.is(composedDone))) return [];
    if (!tr.docChanged) return was;
    const all = was.map((r) => ({ from: tr.changes.mapPos(r.from, 1), to: tr.changes.mapPos(r.to, -1) }));
    if (tr.isUserEvent("input.type.compose")) {
      tr.changes.iterChanges((_a, _b, from, to) => all.push({ from, to }));
    }
    all.sort((a, b) => a.from - b.from);
    const out: { from: number; to: number }[] = [];
    for (const r of all) {
      if (r.to <= r.from) continue;
      const last = out[out.length - 1];
      if (last && r.from <= last.to) last.to = Math.max(last.to, r.to);
      else out.push({ ...r });
    }
    return out;
  },
});

/** What a finished composition leaves to be made literal, or null. */
export function composed(state: EditorState): TransactionSpec | null {
  const ranges = state.field(composedText, false);
  if (!ranges?.length) return null;
  let now = state;
  let changes = state.changes([]);
  // Last first, so the earlier ranges stay where they were.
  for (let i = ranges.length - 1; i >= 0; i--) {
    let { from } = ranges[i];
    const { to } = ranges[i];
    const doc = docTextOf(now.doc);
    // Composed straight after a backslash: that character is escaped already.
    if (escapedAt(doc, from)) from++;
    if (from >= to) continue;
    const base = now.update({ changes: { from, to }, selection: { anchor: from } }).state;
    const o = typed(base, from, from, doc.slice(from, to));
    const want = docTextOf(base.update({ changes: { from: o.from, to: o.to, insert: o.insert } }).state.doc);
    if (want === doc) continue;
    let a = 0;
    while (a < doc.length && doc[a] === want[a]) a++;
    let b = 0;
    while (b < doc.length - a && b < want.length - a && doc[doc.length - 1 - b] === want[want.length - 1 - b]) b++;
    const step = now.changes({ from: a, to: doc.length - b, insert: want.slice(a, want.length - b) });
    const caret = now.selection.main.head === to ? o.caret : undefined;
    now = now.update({ changes: step, selection: caret === undefined ? undefined : { anchor: caret } }).state;
    changes = changes.compose(step);
  }
  return {
    changes,
    selection: changes.empty ? undefined : now.selection,
    effects: composedDone.of(null),
    // Joins the composition's own undo step.
    userEvent: "input.type",
  };
}

/**
 * A selection that crosses formatting, taken out before an input method
 * composes over it (#217): the browser would delete what is drawn and take the
 * hidden markup with it, unevenly. Null when a plain deletion is the same thing.
 */
export function composingOver(state: EditorState): TransactionSpec | null {
  const main = state.selection.main;
  if (main.empty || state.readOnly || !state.field(proseMode, false)) return null;
  const o = cutRange(scan(docTextOf(state.doc)), main.from, main.to);
  if (!o.insert && o.from === main.from && o.to === main.to) return null;
  return spec(state, o, "input.type");
}

/** Long enough for the browser to hand over the composition's last change. */
const COMPOSITION_SETTLE_MS = 80;

const aroundComposition = EditorView.domEventHandlers({
  compositionstart: (_e, view) => {
    const s = composingOver(view.state);
    if (s) view.dispatch(s);
    return false;
  },
  compositionend: (_e, view) => {
    setTimeout(() => {
      // Another word has begun: its own end comes back here for both.
      if (view.composing || view.compositionStarted || view.state.readOnly) return;
      const s = composed(view.state);
      if (!s) return;
      view.dispatch(s);
      if (/ $/u.test(view.state.sliceDoc(0, view.state.selection.main.head))) autoList(view);
    }, COMPOSITION_SETTLE_MS);
    return false;
  },
});

// ---------------------------------------------------------------- lists as you type (#166)

/**
 * "- " or "1. " just typed at the start of a line becomes a list, or null.
 *
 * The source holds them escaped (they were literal text until the space), and
 * the new item takes whatever else the line holds.
 */
export function listStart(state: EditorState): TransactionSpec | null {
  const s = scan(docTextOf(state.doc));
  const doc = s.text;
  const pos = state.selection.main.head;
  const start = lineStart(doc, pos);
  const mark = /^(\\-|1\\\.) $/u.exec(doc.slice(start, pos));
  // A line drawn as the rest of the one above starts no list.
  if (!mark || frameAt(s, start) || (start && isSoft(s, start - 1))) return null;
  const english = !/[\u0590-\u05ff]/u.test(doc);
  const numbered = mark[1] !== "\\-";
  const list = english ? (numbered ? "numbered" : "bullets") : numbered ? "ממוספרת" : "רשימה";
  const open = `#${list}(\n  ${english ? "item" : "פריט"}[`;
  const end = lineEnd(doc, pos);
  return {
    changes: { from: start, to: end, insert: open + doc.slice(pos, end) + "],\n)" },
    selection: { anchor: start + open.length },
    scrollIntoView: true,
    userEvent: "input",
  };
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
  // A note (or any call that is not formatting) inside the item keeps its
  // paragraphs to itself: the list is not split through it.
  if (at >= 0 && chain.slice(at + 1).every((c) => isStyleCall(c.n))) return enteredItem(s, pos, chain.slice(at));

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
  // Beside a newline drawn as a space, that space is what Enter splits at.
  const under = !styles.length && isSoft(s, lineStart(doc, p) - 1) && !doc.slice(lineStart(doc, p), p).trim();
  const a = under ? lineStart(doc, p) - 1 : p;
  const b = !styles.length && isSoft(s, p) ? p + 1 : p;
  return { from: a, to: b, insert: close + "\n\n" + open, caret: a + close.length + 2 + open.length };
}

/** Enter inside a list item: split it, or end the list on an empty one. */
function enteredItem(s: Scan, pos: number, chain: { n: Node; body: { from: number; to: number } }[]): One {
  const doc = s.text;
  const item = chain[0].n;
  const body = chain[0].body;
  const list = item.parent;
  // Nothing between the item's brackets but space and empty wrappers.
  const hollow = (from: number, to: number, kids: Node[]): boolean => {
    let at = from;
    for (const k of kids.filter((k) => k.from >= from && k.to <= to)) {
      if (doc.slice(at, k.from).trim() || !k.bodies.length) return false;
      if (!k.bodies.every((b) => hollow(b.from, b.to, k.children))) return false;
      at = k.to;
    }
    return !doc.slice(at, to).trim();
  };
  if (list && list.role === "list" && list.args && hollow(body.from, body.to, item.children)) {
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
  // Where a newline is already drawn as a space, it becomes the break.
  if (isSoft(s, pos)) return { from: pos, to: pos, insert: "\\", caret: pos + 2 };
  if (pos && isSoft(s, pos - 1)) return { from: pos - 1, to: pos - 1, insert: "\\", caret: pos + 1 };
  return { from: pos, to: pos, insert: "\\\n", caret: pos + 2 };
}

// ---------------------------------------------------------------- deleting (#164)

/** Whether `pos` to `pos + 1` is filler between a list's items. */
function listFiller(s: Scan, pos: number): boolean {
  if (!/[ \t\n,]/u.test(s.text[pos] ?? "")) return false;
  const f = frameAt(s, pos + 1);
  return !!f && s.text[f.open] === "(" && s.nodes.some((n) => n.role === "list" && n.args?.from === f.open + 1);
}

/** Formatting left with nothing in it goes with its last letter. */
function tidy(o: One, doc: string): One {
  let next = doc.slice(0, o.from) + o.insert + doc.slice(o.to);
  let { from, to, caret } = o;
  for (;;) {
    const empty = scan(next).nodes.find(
      (n) => n.bodies.length === 1 && n.bodies[0].from === n.bodies[0].to && isStyleCall(n) && n.from <= caret && caret <= n.to,
    );
    if (!empty) break;
    next = next.slice(0, empty.from) + next.slice(empty.to);
    const delta = next.length - doc.length;
    from = Math.min(from, empty.from);
    to = Math.max(to, empty.to - (delta + empty.to - empty.from));
    caret = empty.from;
  }
  return { from, to, insert: next.slice(from, next.length - (doc.length - to)), caret };
}

const gone = (from: number, to: number, caret = from): One => ({ from, to, insert: "", caret });

/**
 * A selection taken out: its words go, and the half of a call that reaches
 * outside it stays, so no formatting is left open.
 */
function cutRange(s: Scan, from: number, to: number): One {
  const doc = s.text;
  if (escapedAt(doc, from)) from--;
  if (escapedAt(doc, to)) to++;
  const kept: { n: Node; open: boolean; from: number; to: number }[] = [];
  for (const n of s.nodes) {
    const list = n.role === "list" && n.args;
    if (!list && !n.bodies.length) continue;
    const open = { from: n.from, to: list ? n.args!.from : n.bodies[0].from };
    const close = { from: list ? n.args!.to : n.bodies[n.bodies.length - 1].to, to: n.to };
    if (open.from >= from && open.to <= to && close.from >= to) kept.push({ n, open: true, ...open });
    if (close.from >= from && close.to <= to && open.to <= from) kept.push({ n, open: false, ...close });
  }
  kept.sort((a, b) => a.from - b.from);
  // An item closed and another of the same list opened: the two become one.
  for (let i = 0; i < kept.length; i++) {
    const a = kept[i];
    if (a.open || a.n.role !== "item") continue;
    const j = kept.findIndex((b) => b.open && b.n.role === "item" && b.n.parent === a.n.parent && b.from >= a.to);
    if (j < 0) continue;
    kept.splice(j, 1);
    kept.splice(i--, 1);
  }
  let lead = 0;
  while (lead < kept.length && kept[lead].open) lead += 1;
  const text = (some: typeof kept) => some.map((k) => doc.slice(k.from, k.to)).join("");
  return { from, to, insert: text(kept), caret: from + text(kept.slice(0, lead)).length };
}

/**
 * `from`..`to` replaced by `text` as a find and replace of the writer's words
 * means it (#233): literal text, the formatting reaching outside kept, and a
 * note or table standing inside the phrase kept after the new words.
 */
export function replaceWords(state: EditorState, from: number, to: number, text: string): One {
  const s = scan(docTextOf(state.doc));
  const doc = s.text;
  const o = cutRange(s, from, to);
  let chips = "";
  state.field(proseMode, false)?.deco.between(from, to, (a, b, value) => {
    if (value.point && value.spec.widget && a >= from && b <= to && b > a && doc[b - 1] !== "[") chips += doc.slice(a, b);
  });
  const next = doc.slice(0, o.from) + o.insert + doc.slice(o.to);
  const lit = literal(text, next, o.caret);
  const words = glue(scan(next), o.caret, lit) + lit;
  const c = o.caret - o.from;
  const made = { from: o.from, to: o.to, insert: o.insert.slice(0, c) + words + chips + o.insert.slice(c), caret: o.caret + words.length };
  return text ? made : tidy(made, doc);
}

/**
 * Backspace at the start of an item: only its bullet or number goes, as in
 * Word. The words stay where they are as a paragraph, and the items on either
 * side stay lists. The next Backspace joins the paragraph to what is above.
 */
function unbullet(s: Scan, item: Node): One | null {
  const doc = s.text;
  const list = item.parent;
  if (!list || list.role !== "list") return null;
  const items = list.children.filter((c) => c.role === "item" && c.bodies[0]);
  const i = items.indexOf(item);
  const head = doc.slice(list.from, items[0].from);
  const kept = (some: Node[]) => (some.length ? head + some.map((c) => doc.slice(c.from, c.to)).join(",\n  ") + ",\n)" : "");
  const before = kept(items.slice(0, i));
  const after = kept(items.slice(i + 1));
  const words = doc.slice(item.bodies[0].from, item.bodies[0].to);
  // A blank line wherever the words would otherwise run into prose beside them.
  let lead = before ? before + "\n\n" : "";
  if (!before) {
    const start = lineStart(doc, list.from);
    if (doc.slice(start, list.from).trim()) lead = "\n\n";
    else if (start > 0 && isProse(doc.slice(lineStart(doc, start - 1), start - 1))) lead = "\n";
  }
  let tail = after ? "\n\n" + after : "";
  if (!after && words.trim()) {
    const end = lineEnd(doc, list.to);
    if (doc.slice(list.to, end).trim()) tail = "\n\n";
    else if (doc.slice(end + 1, lineEnd(doc, end + 1)).trim()) tail = "\n";
  }
  return { from: list.from, to: list.to, insert: lead + words + tail, caret: list.from + lead.length };
}

/**
 * The paragraph starting at `p`, joined to the end of the list item above it
 * (`q` is where the list ends). Null when what starts at `p` is not running
 * text, or no list ends there.
 */
function intoList(s: Scan, q: number, p: number): One | null {
  const doc = s.text;
  let list = s.nodes.find((n) => n.role === "list" && !!n.args && n.to === q);
  if (!list) return null;
  let end = lineEnd(doc, p);
  const first = doc.slice(p, end).trimStart();
  if (BLOCK_LINE.test(first)) return null;
  if (first.startsWith("#") && !s.nodes.some((n) => n.from === end - first.length && isInlineCall(n))) return null;
  // The whole paragraph goes, however many lines of the file it is written on.
  while (end < doc.length && (isSoft(s, end) || escapedAt(doc, end))) end = lineEnd(doc, end + 1);
  const top = list;
  let body: { from: number; to: number } | undefined;
  while (list) {
    const item: Node | undefined = list.children.filter((c) => c.role === "item" && c.bodies[0]).pop();
    if (!item) break;
    body = item.bodies[0];
    const last: number = body.from + doc.slice(body.from, body.to).trimEnd().length;
    const from: number = body.from;
    list = s.nodes.find((n) => n.role === "list" && !!n.args && n.from >= from && n.to === last);
  }
  if (!body) return null;
  let rest = doc.slice(p, end);
  // A line comment or a last backslash would take the closing bracket with it.
  if (s.comments.some((c) => c.from >= p && c.from < end) || escapedAt(doc, end)) rest += "\n";
  // The same list carrying on below (one an unbulleted item split) is one
  // list again, so its numbers carry on.
  const items = (n: Node) => n.children.filter((c) => c.role === "item" && c.bodies[0]);
  const head = (n: Node) => doc.slice(n.from, items(n)[0]?.from);
  const at = end + /^\s*/u.exec(doc.slice(end, end + 200))![0].length;
  const next = s.nodes.find((n) => n.role === "list" && !!n.args && n.from === at);
  if (next && items(next).length && head(next) === head(top)) {
    const insert = rest + doc.slice(body.to, items(top).pop()!.to) + ",\n  ";
    return { from: body.to, to: items(next)[0].from, insert, caret: body.to };
  }
  const insert = rest + doc.slice(body.to, q) + (end === doc.length ? "\n" : "");
  return { from: body.to, to: end, insert, caret: body.to };
}

/** Whether a `//` comment runs up to `pos`, the end of its line. */
const inLineComment = (s: Scan, pos: number) => s.comments.some((c) => c.from < pos && pos <= c.to && s.text.startsWith("//", c.from));

/** A heading or list mark, or a call around words, taken off them. */
function unwrapped(s: Scan, h: Hidden): One {
  const call = s.nodes.find((n) => n.from === h.from && n.bodies.length);
  if (!call) return { from: h.from, to: h.to, insert: "", caret: h.from };
  const words = call.bodies.map((b) => s.text.slice(b.from, b.to)).join(" ");
  return { from: h.from, to: call.bodies[call.bodies.length - 1].to + 1, insert: words, caret: h.from };
}

/** Backspace at `pos`. Null leaves the key to the note and table handlers. */
function backspaced(state: EditorState, s: Scan, pos: number): One | null | "nothing" {
  const doc = s.text;
  let p = pos;
  for (;;) {
    const h = hiddenAt(state, p).find((x) => x.from < p && p <= x.to && !x.chip);
    if (h) {
      if (h.unwrap) return unwrapped(s, h);
      const item = s.nodes.find((n) => n.role === "item" && n.from === h.from && n.bodies[0]?.from === h.to);
      if (item) return unbullet(s, item);
      p = h.from;
    } else if (p > 0 && listFiller(s, p - 1)) p--;
    else break;
  }
  if (p === 0) return "nothing";
  if (hiddenAt(state, p).some((h) => h.chip && h.to === p)) return null;
  if (doc[p - 1] !== "\n") {
    let q = findClusterBreak(doc, p, false);
    if (escapedAt(doc, q)) q--;
    return tidy(gone(q, p), doc);
  }
  if (escapedAt(doc, p - 1)) return gone(p - 2, p);
  // The empty line under a table that ends the document: the table is selected
  // first (`selectBlockAbove`), not the line taken from under it.
  if (p === doc.length && hiddenAt(state, p - 1).some((h) => h.chip && h.to === p - 1)) return null;
  let q = p;
  while (q > 0 && /\s/u.test(doc[q - 1])) q--;
  const breaks = doc.slice(q, p).split("\n").length - 1;
  // An empty paragraph between two others goes alone.
  if (breaks >= 4) return gone(p - 2, p);
  // Under a list, a paragraph joins the last item.
  const joined = breaks <= 2 ? intoList(s, q, p) : null;
  if (joined) return joined;
  const end = lineEnd(doc, p);
  const rest = doc.slice(p, end);
  const prev = doc.slice(lineStart(doc, q), q);
  // Nothing is joined to the end of a line comment: it would not be printed.
  if (rest.trim() && inLineComment(s, q)) return breaks > 1 ? gone(p - 1, p) : gone(p, p, place(state, q, false));
  if (!rest.trim() || isProse(prev) || !prev.trim()) return gone(q, p);
  // Under a heading the words join it; under a table they stay a paragraph,
  // and only the extra space goes.
  if (/^#(כותרת|h[1-6])/u.test(prev.trim()) && prev.trim().endsWith("]")) {
    // A heading gives the one above its words, not itself.
    const whole = s.nodes.find((n) => n.from === p && n.to === end && n.bodies.length === 1);
    const own = whole && /^#(כותרת|h[1-6])/u.test(rest);
    let words = own ? doc.slice(whole.bodies[0].from, whole.bodies[0].to) : rest;
    // A line comment or a last backslash would take the closing bracket with it.
    if (s.comments.some((c) => c.from >= p && c.from < end) || escapedAt(words, words.length)) words += "\n";
    return { from: q - 1, to: end, insert: words + "]", caret: q - 1 };
  }
  return breaks > 1 ? gone(p - 1, p) : gone(p, p, place(state, q, false));
}

/** Delete at `pos`, Backspace's mirror. */
function deleted(state: EditorState, s: Scan, pos: number): One | null | "nothing" {
  const doc = s.text;
  let p = pos;
  for (;;) {
    const h = hiddenAt(state, p).find((x) => x.from <= p && p < x.to && !x.chip);
    if (h) {
      const item = s.nodes.find((n) => n.role === "item" && n.bodies[0]?.to === h.from);
      if (item) {
        const items = item.parent?.children.filter((c) => c.role === "item" && c.bodies[0]) ?? [];
        const next = items[items.indexOf(item) + 1];
        return next ? gone(h.from, next.bodies[0].from, pos) : "nothing";
      }
      p = h.to;
    } else if (listFiller(s, p)) p++;
    else break;
  }
  if (p >= doc.length) return "nothing";
  if (hiddenAt(state, p).some((h) => h.chip && h.from === p)) return null;
  if (doc[p] !== "\n") {
    const from = escapedAt(doc, p) ? p - 1 : p;
    return tidy(gone(from, findClusterBreak(doc, p, true)), doc);
  }
  if (escapedAt(doc, p)) return gone(p - 1, p + 1);
  let e = p;
  while (e < doc.length && /\s/u.test(doc[e])) e++;
  const breaks = doc.slice(p, e).split("\n").length - 1;
  if (breaks >= 4) return gone(p, p + 2);
  if (e < doc.length && inLineComment(s, p)) return breaks > 1 ? gone(p, p + 1) : "nothing";
  const here = doc.slice(lineStart(doc, p), p).trim();
  const next = doc.slice(e, lineEnd(doc, e)).trim();
  // A list, a table or a heading is not pulled up into a paragraph.
  if (here && next && !isProse(next)) return breaks > 1 ? gone(p, p + 1) : "nothing";
  return gone(p, e);
}

/**
 * What the key `intent` does to the document: `{}` when the key is the writer's
 * and changes nothing, null when it belongs to whatever handles the key next.
 */
export function writerEdit(state: EditorState, intent: Intent): TransactionSpec | null {
  const main = state.selection.main;
  if (intent.type === "backspace" || intent.type === "delete") {
    const s = scan(docTextOf(state.doc));
    const o = !main.empty
      ? tidy(cutRange(s, main.from, main.to), s.text)
      : (intent.type === "backspace" ? backspaced : deleted)(state, s, main.head);
    if (o === null) return null;
    if (o === "nothing") return {};
    return spec(state, o, intent.type === "backspace" ? "delete.backward" : "delete.forward");
  }
  if (intent.type === "type") {
    return spec(state, typed(state, intent.from ?? main.from, intent.to ?? main.to, intent.text), "input.type");
  }
  if (intent.type === "toggle") return toggled(state, intent.name);
  // A selection is deleted first, and the key then acts on what is left.
  const taken = main.empty ? null : cutRange(scan(docTextOf(state.doc)), main.from, main.to);
  const cut: ChangeSet = state.changes(taken ? { from: taken.from, to: taken.to, insert: taken.insert } : []);
  const after = main.empty
    ? state
    : state.update({ changes: cut, selection: { anchor: taken!.caret } }).state;
  const pos = after.selection.main.head;
  const o = intent.type === "enter" ? entered(after, pos) : broken(after, pos);
  if (!o) return main.empty ? {} : { changes: cut, selection: { anchor: pos }, userEvent: "delete.selection", annotations: ownEdit.of(true) };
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
  const done = (o: One) => spec(state, o, "input");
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
    if (n.to <= from || n.from >= to) continue;
    // A call taken whole is wrapped whole, unless it runs over several lines.
    // A list's item or a table's cell is not a call of its own to wrap.
    const part = n.role === "item" || n.role === "cell";
    if (!part && n.from >= from && n.to <= to && !doc.slice(n.from, n.to).includes("\n")) continue;
    const list = n.role === "list" && n.args;
    if (!list && !n.bodies.length) continue;
    cuts.push({ from: n.from, to: list ? n.args!.from : n.bodies[0].from });
    cuts.push({ from: list ? n.args!.to : n.bodies[n.bodies.length - 1].to, to: n.to });
  }
  for (const m of doc.slice(from, to).matchAll(/(?:\\?\n[ \t,]*)+/gu)) {
    cuts.push({ from: from + m.index, to: from + m.index + m[0].length });
  }
  // Nor is a comment text, nor the commas and space between a list's items.
  for (const c of s.comments) if (c.from < to && c.to > from) cuts.push(c);
  for (let i = from; i < to; i++) if (listFiller(s, i)) cuts.push({ from: i, to: i + 1 });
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

/** Where the opening and closing source of a call with a body or a list end and begin. */
function edges(n: Node): { open: number; close: number } | null {
  if (n.role === "list" && n.args) return { open: n.args.from, close: n.args.to };
  if (!n.bodies.length) return null;
  return { open: n.bodies[0].from, close: n.bodies[n.bodies.length - 1].to };
}

/**
 * `from`..`to` as source that stands by itself: a call the selection only half
 * covers is opened or closed again around it.
 */
function balanced(s: Scan, from: number, to: number): string {
  const doc = s.text;
  let a = escapedAt(doc, from) ? from - 1 : from;
  let b = escapedAt(doc, to) ? to + 1 : to;
  // An end inside a call's own scaffolding moves to where its words are.
  for (const n of s.nodes) {
    const e = edges(n);
    if (!e) continue;
    if (n.from < a && a < e.open) a = e.open;
    else if (e.close <= a && a < n.to && n.to < b) a = n.to;
  }
  for (let i = s.nodes.length - 1; i >= 0; i--) {
    const n = s.nodes[i];
    const e = edges(n);
    if (!e) continue;
    if (e.close < b && b < n.to) b = e.close;
    else if (n.from < b && b <= e.open && a < n.from) b = n.from;
  }
  if (a >= b) return "";
  const wrap = new Set<Node>();
  for (const n of s.nodes) {
    const e = edges(n);
    if (!e) continue;
    const hasA = e.open <= a && a <= e.close;
    const hasB = e.open <= b && b <= e.close;
    if (hasA === hasB) continue;
    wrap.add(n);
    // An item is nothing without its list.
    if (n.role === "item" && n.parent?.role === "list") wrap.add(n.parent);
  }
  let head = "";
  let tail = "";
  for (const n of [...wrap].sort((x, y) => x.from - y.from)) {
    const e = edges(n)!;
    if (n.from < a) head += doc.slice(n.from, e.open);
    if (b < n.to) tail = doc.slice(e.close, n.to) + tail;
  }
  return head + doc.slice(a, b) + tail;
}

/**
 * What a copy or a drag puts on the clipboard: `text`, with the formatting of
 * the selection's edges made whole. Text that is not the selection (or, with
 * nothing selected, its line) is left alone.
 */
export function copyText(state: EditorState, text: string): string {
  const ranges = state.selection.ranges.filter((r) => !r.empty);
  if (!ranges.length || ranges.map((r) => state.sliceDoc(r.from, r.to)).join(state.lineBreak) !== text) return text;
  const s = scan(docTextOf(state.doc));
  return ranges.map((r) => balanced(s, r.from, r.to)).join(state.lineBreak);
}

let copied = "";

/** Set on the editor of a table cell, whose words hold no paragraphs. */
export const cellWords = Facet.define<boolean, boolean>({ combine: (v) => v.some(Boolean) });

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
  // A drag within the writer moves the source, not the words handed out.
  if (dragged.text && plain === dragged.text.replace(/\r\n?/gu, "\n")) return dragged.source;
  if (plain === copied && whole(plain)) return plain;
  const at = state.selection.main.from;
  const doc = docTextOf(state.doc);
  if (!state.facet(cellWords)) return literal(plain, doc, at);
  // In a cell each line is a line break, as Enter is there.
  return literal(plain.replace(/\n+$/u, ""), doc, at).replace(/\n\n/gu, "\\\n");
}

// ---------------------------------------------------------------- the clipboard

/** The selection, or with nothing selected the caret's line, as source that stands by itself. */
export function selected(state: EditorState): { source: string; line: boolean } {
  let ranges: { from: number; to: number }[] = state.selection.ranges.filter((r) => !r.empty);
  const line = !ranges.length;
  if (line) ranges = [...new Set(state.selection.ranges.map((r) => state.doc.lineAt(r.head)))];
  const s = scan(docTextOf(state.doc));
  return { source: ranges.map((r) => balanced(s, r.from, r.to)).join(state.lineBreak), line };
}

/** Delete what was cut: the selection, or with nothing selected the caret's line. */
function cutSelection(view: EditorView, line: boolean): void {
  if (view.state.readOnly) return;
  const { state } = view;
  const changes = line
    ? [...new Set(state.selection.ranges.map((r) => state.doc.lineAt(r.head)))].map((l) => ({
        from: l.from,
        to: Math.min(state.doc.length, l.to + 1),
      }))
    : state.selection.ranges.filter((r) => !r.empty).map((r) => ({ from: r.from, to: r.to }));
  view.dispatch({ changes, userEvent: "delete.cut", scrollIntoView: true });
}

const shapeOf = (view: EditorView, line: boolean) => ({
  dir: view.textDirection === Direction.RTL ? ("rtl" as const) : ("ltr" as const),
  line,
});

/**
 * Copy and cut from the writer: formatted and clean text for every other
 * application, and the source beside them for Ksav. CodeMirror's own handler
 * would put the markup in the text.
 */
function toClipboard(e: ClipboardEvent, view: EditorView, cut: boolean): boolean {
  if (!e.clipboardData) return false;
  const { source, line } = selected(view.state);
  if (!source) return false;
  e.preventDefault();
  void handOver(source, shapeOf(view, line), e.clipboardData);
  if (cut) cutSelection(view, line);
  return true;
}

/** Set on the editors that show words and not their markup. */
const writes = Facet.define<boolean, boolean>({ combine: (v) => v.some(Boolean) });

/**
 * Cut or Copy from a button where the browser raises no clipboard event. False
 * when this editor shows its source, or nothing could be handed over. A cut
 * deletes only once the clipboard write is under way.
 */
export function buttonClipboard(view: EditorView, cut: boolean): boolean {
  if (!view.state.facet(writes)) return false;
  const { source, line } = selected(view.state);
  if (!source || line) return false;
  const wrote = handOver(source, shapeOf(view, line), null);
  if (!wrote) return false;
  const before = view.state.doc;
  if (cut) cutSelection(view, line);
  const after = view.state.doc;
  void wrote.then(async (ok) => {
    if (ok) return;
    try {
      await navigator.clipboard.writeText(source);
    } catch {
      // Nothing reached the clipboard, so nothing may be lost.
      if (cut && view.state.doc === after && after !== before) undo(view);
    }
  });
  return true;
}

// ---------------------------------------------------------------- dragging out

/** The text of the drag in progress, and the source it stands for. */
let dragged = { text: "", source: "" };

/**
 * The words a drag hands another application. The engine's, if it has answered;
 * else the words as drawn; else, when part of the selection is not drawn, the
 * source, so that nothing is left out.
 */
function dragText(view: EditorView, source: string): string {
  const ready = prepared(source);
  if (ready) return ready.plain;
  const { from, to } = view.state.selection.main;
  const drawn = window.getSelection()?.toString() ?? "";
  return drawn && view.viewport.from <= from && to <= view.viewport.to ? drawn : source;
}

const dragOut: Extension = [
  EditorView.domEventHandlers({
    mousedown(_e, view) {
      if (view.state.selection.ranges.some((r) => !r.empty)) prepare(selected(view.state).source);
      return false;
    },
    // CodeMirror sets the plain text after this, through the filter below.
    dragstart(e, view) {
      if (!e.dataTransfer || view.state.selection.main.empty) return false;
      const { source } = selected(view.state);
      dragged = { text: dragText(view, source), source };
      const ready = prepared(source);
      const html = ready ? ready.html : "";
      e.dataTransfer.setData("text/html", `<div ${carryAttribute(source)}>${html || escapeText(dragged.text)}</div>`);
      return false;
    },
    dragend() {
      dragged = { text: "", source: "" };
      return false;
    },
  }),
  ViewPlugin.fromClass(
    class {
      private timer: ReturnType<typeof setTimeout> | undefined;
      update(u: ViewUpdate) {
        if (u.docChanged) unprepare();
        if (!u.selectionSet && !u.docChanged) return;
        clearTimeout(this.timer);
        const length = u.state.selection.ranges.reduce((n, r) => n + r.to - r.from, 0);
        // A very large one is asked for only as the button goes down on it:
        // the engine would be busy with it at every Ctrl+A.
        if (!length || length > 20_000) return;
        this.timer = setTimeout(() => prepare(selected(u.view.state).source), 300);
      }
      destroy() {
        clearTimeout(this.timer);
      }
    },
  ),
];

const escapeText = (s: string) => s.replace(/&/gu, "&amp;").replace(/</gu, "&lt;").replace(/>/gu, "&gt;");

/** A paste of what Ksav copied writes the source that was copied, in either view. */
export const pasteSource: Extension = Prec.highest(
  EditorView.domEventHandlers({
    paste(e, view) {
      const got = e.clipboardData && carried(e.clipboardData);
      if (!got || view.state.readOnly) return false;
      e.preventDefault();
      // A cell holds lines, not paragraphs.
      const text = view.state.facet(cellWords) ? got.source.replace(/\n+$/u, "").replace(/\n\n/gu, "\\\n") : got.source;
      const main = view.state.selection.main;
      const spec =
        got.line && main.empty
          ? {
              changes: { from: view.state.doc.lineAt(main.head).from, insert: `${text}\n` },
              selection: { anchor: main.head + text.length + 1 },
            }
          : view.state.replaceSelection(text);
      view.dispatch({ ...spec, userEvent: "input.paste", scrollIntoView: true });
      return true;
    },
  }),
);

// ---------------------------------------------------------------- the view

const autoListed = StateEffect.define<null>();

/** True right after a list was made as the writer typed: Backspace takes it back. */
const justListed = StateField.define<boolean>({
  create: () => false,
  update: (on, tr) => (tr.effects.some((e) => e.is(autoListed)) ? true : on && !tr.docChanged && !tr.selection),
});

/** `cutRange` for a raw span, which may name part of a call's scaffolding. */
function cutSpan(s: Scan, from: number, to: number): One {
  // Part of a call's scaffolding is all of it, which `cutRange` then keeps.
  let a = from;
  let b = to;
  for (const n of s.nodes) {
    const e = edges(n);
    if (!e) continue;
    for (const [x, y] of [[n.from, e.open], [e.close, n.to]]) {
      if (a < y && b > x) [a, b] = [Math.min(a, x), Math.max(b, y)];
    }
  }
  return cutRange(s, a, b);
}

/** `tr` with each span it removes taken out the way Delete takes a selection. */
function cutWhole(tr: Transaction): Transaction | TransactionSpec {
  const s = scan(docTextOf(tr.startState.doc));
  const changes: { from: number; to: number; insert: string }[] = [];
  let kept = false;
  let caret = -1;
  // Where the dropped text lands moves along by what is kept in front of it.
  let { anchor, head } = tr.newSelection.main;
  tr.changes.iterChanges((from, to, fromB, _toB, inserted) => {
    let o = { from, to, insert: inserted.toString() };
    if (from < to && !o.insert) {
      const cut = tidy(cutSpan(s, from, to), s.text);
      kept ||= cut.from !== from || cut.to !== to || !!cut.insert;
      o = cut;
      if (caret < 0) caret = cut.caret;
      if (fromB <= anchor) anchor += cut.insert.length;
      if (fromB <= head) head += cut.insert.length;
    }
    changes.push({ from: o.from, to: o.to, insert: o.insert });
  });
  if (!kept) return tr;
  const drop = tr.isUserEvent("move.drop");
  return {
    changes,
    selection: drop ? { anchor, head } : { anchor: caret },
    userEvent: tr.annotation(Transaction.userEvent),
    scrollIntoView: tr.scrollIntoView,
  };
}

/** Caret moves and drops from elsewhere obey the same rule as the keys. */
export const writerFilter = EditorState.transactionFilter.of((tr) => {
  if (!tr.startState.field(proseMode, false)) return tr;
  if (!tr.docChanged) {
    const sel = tr.newSelection.main;
    if (!tr.selection || !sel.empty || !tr.isUserEvent("select")) return tr;
    const p = place(tr.startState, sel.head, sel.head >= tr.startState.selection.main.head);
    return p === sel.head ? tr : [tr, { selection: { anchor: p }, sequential: true }];
  }
  // An edit forwarded from the notes box already names its exact place, which is
  // inside the note; moving it would put the text outside.
  if (tr.annotation(forwardedEdit)) return tr;
  // A cut, the source half of a drag, and CodeMirror's word and line deletes
  // name a raw span. The formatting that reaches outside it stays.
  if (tr.isUserEvent("move.drop") || (tr.isUserEvent("delete") && !tr.annotation(ownEdit))) return cutWhole(tr);
  if (!tr.isUserEvent("input.paste") && !tr.isUserEvent("input.drop")) return tr;
  const s = scan(docTextOf(tr.startState.doc));
  const changes: { from: number; to: number; insert: string }[] = [];
  let caret = -1;
  tr.changes.iterChanges((from, to, _fromB, _toB, inserted) => {
    let text = inserted.toString();
    if (from < to) {
      // Over a selection: it is taken out as Delete takes it, and the text
      // goes where the caret is left.
      const cut = cutSpan(s, from, to);
      if (cut.from !== from || cut.to !== to || cut.insert) {
        const at = cut.caret - cut.from;
        caret = cut.caret + text.length;
        text = cut.insert.slice(0, at) + text + cut.insert.slice(at);
        ({ from, to } = cut);
      }
    } else if (text.trim()) {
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
  if (intent.type === "backspace" && view.state.field(justListed, false)) return undo(view);
  const s = writerEdit(view.state, intent);
  if (!s) return false;
  if (s.changes || s.selection) view.dispatch(s);
  return true;
}

function arrow(view: EditorView, toRight: boolean, extend: boolean): boolean {
  if (!view.state.field(proseMode, false)) return false;
  const main = view.state.selection.main;
  // A plain arrow over a selection collapses it, as it always did.
  if (!extend && !main.empty) return false;
  const forward = toRight !== (view.textDirectionAt(main.head) === Direction.RTL);
  const head = step(view.state, main.head, forward, (p) => view.moveByChar(EditorSelection.cursor(p), forward).head);
  view.dispatch({
    selection: extend ? EditorSelection.range(main.anchor, head) : EditorSelection.cursor(head),
    scrollIntoView: true,
    userEvent: "select",
  });
  return true;
}

/** A step of its own, so one Undo gives back the characters as typed. */
function autoList(view: EditorView): void {
  const list = listStart(view.state);
  if (list) view.dispatch(list, { annotations: isolateHistory.of("full"), effects: autoListed.of(null) });
}

export const writerInput: Extension = [
  pasteSource,
  Prec.highest(
    EditorView.domEventHandlers({
      copy: (e, view) => toClipboard(e, view, false),
      cut: (e, view) => toClipboard(e, view, true),
    }),
  ),
  writerRules.of({ switchOf, toggle: (state, name) => writerEdit(state, { type: "toggle", name }) }),
  justListed,
  softLines,
  composedText,
  aroundComposition,
  writerFilter,
  // Ahead of bracket pairing and every other input handler: what the writer
  // types is the text, nothing added. A composition is left to the browser,
  // and made literal when it ends.
  Prec.highest(
    EditorView.inputHandler.of((view, from, to, text) => {
      if (view.composing || !text) return false;
      // A comment is source already: nothing typed in it needs protecting, and
      // the handlers behind this one (the `//{` fold closer) must see the key.
      const source = docTextOf(view.state.doc);
      const scanned = scan(source);
      // A line comment's range stops before its newline, where the caret still is.
      const atLineEnd = scanned.comments.some((c) => c.to === from && source.startsWith("//", c.from));
      if (atLineEnd || inComment(scanned, from)) return false;
      const took = press(view, { type: "type", text, from, to });
      if (took && text === " ") autoList(view);
      return took;
    }),
  ),
  // Above the structure keys, whose list operations wait for the engine and
  // could lose an Enter typed at speed (#167).
  Prec.highest(
    keymap.of([
      { key: "Enter", run: (v) => press(v, { type: "enter" }), shift: (v) => press(v, { type: "lineBreak" }) },
      { key: "Backspace", run: (v) => press(v, { type: "backspace" }), shift: (v) => press(v, { type: "backspace" }) },
      { key: "Delete", run: (v) => press(v, { type: "delete" }) },
      { key: "ArrowLeft", run: (v) => arrow(v, false, false), shift: (v) => arrow(v, false, true) },
      { key: "ArrowRight", run: (v) => arrow(v, true, false), shift: (v) => arrow(v, true, true) },
    ]),
  ),
  EditorView.clipboardInputFilter.of((text, state) => pasted(state, text)),
  // Only a drag reaches this: copy and cut are handled above.
  EditorView.clipboardOutputFilter.of((text, state) => (copied = dragged.text || copyText(state, text))),
  writes.of(true),
  dragOut,
];
