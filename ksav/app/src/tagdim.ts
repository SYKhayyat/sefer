// #85 — dim every line outside the tag the caret is in.
//
// Focus mode (`focus.ts`) dims outside the **paragraph**. This is the same idea one
// size up: it dims outside the **tag**, which answers a question a paragraph cannot —
// *"which `#הערה[` am I inside?"* — without a hover.
//
// # Three decisions, and the two that were mine to pick
//
// **The strength is a setting, not a constant.** Dimming is calibrated for code. In a
// Hebrew sefer a long line is *already* hard — RTL, Latin in the middle, gershayim,
// foreign phrases — and dimming most of the screen adds a second burden to a reader
// who is carrying the first. Focus mode is what you turn on when you want to be
// *elsewhere*; this is for when you are working inside a note and want the rest of
// the apparatus present but quiet. One mechanism, two numbers.
//
// **There are levels, and they come from nesting rather than from a setting.** A caret
// three notes deep sits inside three tags. The lines of the *middle* one are outside
// the caret's tag but inside an enclosing one, and they should not be as faint as the
// lines outside every tag — otherwise the block you are in loses its shape at exactly
// the depth where the shape matters. So the fade is graded by how many enclosing tags
// a line has, relative to how many the caret has.
//
// **With focus mode as well, both are satisfied.** The caret's paragraph is inside the
// caret's tag, so the intersection is the paragraph: focus mode stays the strong rule
// and this is the weak one, and neither needs to know about the other.
//
// # Why it costs nothing while it is off
//
// `strength === 0` returns an empty set, and an empty `DecorationSet` skips the whole
// block.
//
// # What it may cost while it is on
//
// It is on by default and it runs on every keystroke **and every caret move**, so it
// may not do anything that grows with the document on a caret move, and on a
// keystroke it may add one pass over the scan's frame list and nothing else. It
// reads the document's shared scan (`scanDoc`) and never the document's text: a
// string of its own is a copy of the whole sefer per arrow key, and a scan asked
// for by that string is found by comparing it, character by character, with the
// text of every scan already held. `tagdimcost.test.mjs` counts both.

import { Decoration, EditorView, ViewPlugin } from "@codemirror/view";
import type { DecorationSet, ViewUpdate } from "@codemirror/view";
import type { Range } from "@codemirror/state";
import type { EditorState, Extension } from "@codemirror/state";
import { editOfScan, framesBetween, scanDoc, scanMark } from "./spans";
import type { ScanEdit } from "./spans";
import type { Frame, Scan } from "./spans";

/** The nesting, at a line, in `[`, that the caret's tag sits at. */
export interface TagNesting {
  /** The caret's innermost tag, as line numbers. `null` when the caret is in none. */
  caret: { from: number; to: number } | null;
  /** How many `[` enclose the caret. */
  caretDepth: number;
  /** How many enclose a line, by line number. */
  depthAtLine: (line: number) => number;
}

/**
 * What the fade should be for one line, as a fraction of full dimming.
 *
 * `0` is undimmed, `1` is fully dimmed. Pure arithmetic over depths, so it is
 * testable without a `DOM` — which this suite cannot build.
 *
 * The scale is **relative to the caret's depth**, so it behaves the same at one tag
 * deep and at nine: the lines just outside are always a fraction of the way out, and
 * the lines outside everything are always fully out. An absolute step per level would
 * make a single-tag document dim almost nothing at full strength.
 */
export function dimAmount(
  nesting: TagNesting,
  line: number,
  strength: number,
): number {
  if (!nesting.caret) return 0; // nowhere to be "outside of" — dim nothing
  if (line >= nesting.caret.from && line <= nesting.caret.to) return 0;
  // Normalised by the caret's own depth, so the scale is *relative*: a line in an
  // enclosing tag is `1/caretDepth` of the way out, and a line outside every tag is
  // all the way out.
  //
  // The first version had this **inverted** — it multiplied the gap by a step and
  // subtracted it, so the further out a line was the *brighter* it got, and the
  // outermost lines came out at zero. A test caught it, which is the only reason it
  // was caught: "levels are strictly ordered" is an assertion a subtly reversed
  // grader fails, and a screenshot at one nesting depth would not have.
  const gap = nesting.caretDepth - nesting.depthAtLine(line);
  return Math.max(0, Math.min(1, strength * Math.min(1, gap / Math.max(1, nesting.caretDepth))));
}

/**
 * The `[` tags of one scan, with the tag each sits in and how deep it is.
 *
 * Kept per scan and carried across an edit the way the note numbering is: a
 * run of tags from an immutable base array, a slice of it, moved by a constant
 * offset. Typing prose in one paragraph keeps the tags before it and moves the
 * tags after it as pieces (a few interpolations of an offset), rather than
 * materializing every frame of the sefer and rebuilding two arrays over them
 * on every keystroke.
 *
 * Only `[` tags: a parenthesis in a sentence is a parenthesis in a sentence.
 */
interface TagBase {
  frames: Frame[];
  /** The index of the tag each one sits directly inside, or -1. */
  parent: Int32Array;
  /** How many tags enclose each one, itself included. */
  depth: Int32Array;
}

interface TagPiece {
  base: TagBase;
  lo: number;
  hi: number;
  delta: number;
}

interface Tags {
  pieces: TagPiece[];
}

const TAGS = new WeakMap<Scan, Tags>();
const TAGS_BY_MARK = new WeakMap<object, Tags>();
const MAX_TAG_PIECES = 96;

let WHOLE_TAGS = 0;

/** How many times the tag index was built from every frame of a scan. */
export function wholeTagCount(): number {
  return WHOLE_TAGS;
}

function makeTagBase(frames: Frame[]): TagBase {
  const parent = new Int32Array(frames.length);
  const depth = new Int32Array(frames.length);
  // Frames arrive in the order they open, and two of them either nest or stand
  // apart, so the tag a new one sits in is the nearest earlier one that has not
  // closed yet. `around` is that one, and its `parent` chain is the rest of the
  // stack.
  let around = -1;
  for (let i = 0; i < frames.length; i++) {
    while (around >= 0 && frames[around].close < frames[i].open) around = parent[around];
    parent[i] = around;
    depth[i] = around < 0 ? 1 : depth[around] + 1;
    around = i;
  }
  return { frames, parent, depth };
}

function onlyTags(frames: readonly Frame[], text: string): Frame[] {
  return frames.filter((f) => text.charCodeAt(f.open) === 0x5b /* [ */);
}

function wholeTags(s: Scan): Tags {
  WHOLE_TAGS += 1;
  const frames = onlyTags(s.frames, s.text);
  return { pieces: frames.length ? [{ base: makeTagBase(frames), lo: 0, hi: frames.length, delta: 0 }] : [] };
}

/** First index in `[lo, hi)` whose frame opens at or after `at` in base coordinates. */
function firstOpenAt(base: TagBase, lo: number, hi: number, at: number): number {
  let a = lo;
  let b = hi;
  while (a < b) {
    const mid = (a + b) >>> 1;
    if (base.frames[mid].open < at) a = mid + 1;
    else b = mid;
  }
  return a;
}

function pushPiece(out: TagPiece[], p: TagPiece): void {
  if (p.hi <= p.lo) return;
  const last = out[out.length - 1];
  if (last && last.base === p.base && last.hi === p.lo && last.delta === p.delta) {
    out[out.length - 1] = { base: p.base, lo: last.lo, hi: p.hi, delta: last.delta };
  } else out.push(p);
}

/** The tags after an edit: the stretch's tags re-read, the rest kept and moved. */
function carriedTags(s: Scan, edit: ScanEdit, old: Tags): Tags | null {
  const head = edit.head;
  const newTail = edit.tail + edit.delta;
  const left: TagPiece[] = [];
  const right: TagPiece[] = [];
  for (const p of old.pieces) {
    const cutHead = firstOpenAt(p.base, p.lo, p.hi, head - p.delta);
    const cutTail = firstOpenAt(p.base, cutHead, p.hi, edit.tail - p.delta);
    if (cutHead > p.lo) left.push({ base: p.base, lo: p.lo, hi: cutHead, delta: p.delta });
    if (cutTail < p.hi) right.push({ base: p.base, lo: cutTail, hi: p.hi, delta: p.delta + edit.delta });
  }
  const made: TagPiece[] = [];
  for (const p of left) pushPiece(made, p);
  // Only the stretch is read from the new scan; a prose keystroke holds no tag
  // there and reads none of the frame list at all.
  const fresh = onlyTags(framesBetween(s, head, newTail), s.text);
  if (fresh.length) {
    const base = makeTagBase(fresh);
    pushPiece(made, { base, lo: 0, hi: fresh.length, delta: 0 });
  }
  for (const p of right) pushPiece(made, p);
  if (made.length > MAX_TAG_PIECES) return null;
  return { pieces: made };
}

function tagsOf(s: Scan): Tags {
  const hit = TAGS.get(s);
  if (hit) return hit;
  const edit = editOfScan(s);
  const old = edit ? TAGS_BY_MARK.get(edit.was) : undefined;
  const made = (old && edit && carriedTags(s, edit, old)) || wholeTags(s);
  TAGS.set(s, made);
  TAGS_BY_MARK.set(scanMark(s), made);
  return made;
}

/** Where a frame of a base array lives now, after the cuts the edits made. */
function pieceHolding(tags: Tags, base: TagBase, index: number): TagPiece | null {
  for (const p of tags.pieces) if (p.base === base && index >= p.lo && index < p.hi) return p;
  return null;
}

interface TagHit {
  open: number;
  close: number;
  depth: number;
}

/**
 * The innermost tag around `pos`, or null.
 *
 * Half-open the way `framesAt` is: a caret *at* a closer is still inside, and a
 * caret at the opener is not. The last tag to open before `pos` is found by
 * bisection over the pieces; if it has closed already, whatever holds `pos`
 * holds it too, so the answer is the first of its ancestors that has not.
 */
function tagAround(tags: Tags, pos: number): TagHit | null {
  let base: TagBase | null = null;
  let idx = -1;
  let delta = 0;
  let bestOpen = -Infinity;
  for (const p of tags.pieces) {
    const i = firstOpenAt(p.base, p.lo, p.hi, pos - p.delta) - 1;
    if (i < p.lo) continue;
    const open = p.base.frames[i].open + p.delta;
    if (open > bestOpen) {
      bestOpen = open;
      base = p.base;
      idx = i;
      delta = p.delta;
    }
  }
  if (!base) return null;
  while (idx >= 0 && base.frames[idx].close + delta < pos) {
    const par = base.parent[idx];
    if (par < 0) {
      idx = -1;
      break;
    }
    const holder = pieceHolding(tags, base, par);
    if (!holder) {
      idx = -1;
      break;
    }
    delta = holder.delta;
    idx = par;
  }
  if (idx < 0) return null;
  const frame = base.frames[idx];
  return { open: frame.open + delta, close: frame.close + delta, depth: base.depth[idx] };
}

/** The tag nesting the caret is in, for the whole document. */
export function nestingAt(state: EditorState, pos: number): TagNesting {
  const doc = state.doc;
  const tags = tagsOf(scanDoc(doc));
  const lineOf = (at: number) => doc.lineAt(Math.max(0, Math.min(at, doc.length))).number;
  const depthAt = (at: number) => tagAround(tags, at)?.depth ?? 0;
  const caret = tagAround(tags, pos);
  return {
    caret: caret ? { from: lineOf(caret.open), to: lineOf(caret.close) } : null,
    caretDepth: caret ? caret.depth : 0,
    depthAtLine: (line: number) => depthAt(doc.line(line).from),
  };
}

/**
 * Dimmed lines over the **viewport**, never the document.
 *
 * The same argument as `focus.ts` makes: a decoration for a line nobody can see costs
 * the same as one they can, and a 4000-line sefer would pay for 3960 of them on every
 * caret movement.
 */
export function tagDimDecorations(view: EditorView, strength: number): DecorationSet {
  if (!strength) return Decoration.none;
  const { state } = view;
  const nesting = nestingAt(state, state.selection.main.head);
  if (!nesting.caret) return Decoration.none;
  const ranges: Range<Decoration>[] = [];
  for (const range of view.visibleRanges) {
    let line = state.doc.lineAt(range.from);
    while (line.from <= range.to) {
      const amount = dimAmount(nesting, line.number, strength);
      if (amount > 0) ranges.push(dimLine(amount).range(line.from));
      if (line.to + 1 > state.doc.length) break;
      line = state.doc.lineAt(line.to + 1);
    }
  }
  return ranges.length ? Decoration.set(ranges, true) : Decoration.none;
}

/** One step's worth of fade, as an inline opacity so `strength` is a real dial. */
const dimLine = (amount: number) =>
  Decoration.line({ attributes: { style: `opacity:${(1 - amount).toFixed(3)}` } });

/**
 * The dimming itself.
 *
 * `strength` is read per rebuild rather than captured, so the setting reconfigures
 * instead of needing the view to be thrown away and made again.
 */
export function tagDim(read: () => number): Extension {
  return ViewPlugin.fromClass(
    class {
      decorations: DecorationSet;
      constructor(view: EditorView) {
        // An unfocused pane does not fade its text (#348): the writer is
        // reading the body while typing a note in the box beside it.
        this.decorations = view.hasFocus ? tagDimDecorations(view, read()) : Decoration.none;
      }
      update(u: ViewUpdate) {
        // An unfocused pane stays undimmed on every later transaction too: the
        // body still receives selection/viewport updates while the writer types
        // in the notes box, and recomputing there used to fade it again (#348).
        if (!u.view.hasFocus) {
          this.decorations = Decoration.none;
          return;
        }
        if (u.docChanged || u.selectionSet || u.viewportChanged || u.focusChanged) {
          this.decorations = tagDimDecorations(u.view, read());
        }
      }
    },
    { decorations: (v) => v.decorations },
  );
}