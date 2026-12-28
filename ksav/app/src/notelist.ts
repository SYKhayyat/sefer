// The multi-note view: a virtualized list of single-range editors, one per note.
//
// `decisions/2026-11-23-frontends-are-views-in-boxes.md` §4:
//
//   A multi-note view (a series, a depth) is a virtualized list of single-range
//   editors, one per note, with the note number as a row header. Arrow keys
//   cross from one note to the next at the edges. Only rows near the viewport
//   are live editors.
//
// The module is the model half: it turns a document and a notes scope into rows
// (body range, note number, projected text), computes which rows are near a
// viewport with the spacer heights that keep the scroll honest, and carries a
// row's edits to the primary and the primary's changes back (through
// `subrange.follow`/`forward`). The renderer turns live rows into
// `EditorView`s; nothing here touches the DOM, so all of it can be tested
// without a browser.

import type { ChangeSet, Text } from "@codemirror/state";
import { notesIn } from "./notes";
import { notesInScope, type Scope, type ScopeContext } from "./views";
import { follow, forward, type Range } from "./subrange";

/** One note's row in the list. */
export interface NoteRow {
  /** Stable for the life of the row: the note's series and marker at birth. */
  id: string;
  /** The note's body in primary coordinates. */
  range: Range;
  /** Where the note's marker is, for jump-to-go and the leader's scroll link. */
  marker: number;
  /** One past the note's marker call, when the row was made from a piece. */
  markerTo?: number;
  /** The running number in the note's own series: the row header. */
  label: string;
  series: string;
  depth: number;
  /** The body's text, the projected document of the row's editor. */
  text: string;
}

/**
 * The rows a notes scope takes, in document order.
 *
 * The notes are the engine's index (`notesIn`), filtered by the same scope
 * query the single-editor list uses (`views.notesInScope`). A note inside a
 * note that is also taken is part of its parent's row, not a row of its own —
 * the same rule `narrowing.notesSpan` applies: drawing it twice would be two
 * editable copies of one text. A marker with no body yet has nothing to show.
 *
 * Row ids are the marker offsets at birth; `followPrimary` maps them and the
 * body ranges through every later change, so an id is only ever a name.
 */
export function rowsOf(doc: string, scope: Scope, ctx: ScopeContext = {}): NoteRow[] {
  const spans = notesIn(doc).filter((n) => n.hasBody && n.bodyTo > n.bodyFrom);
  const taken = notesInScope(spans, { ...scope, part: "notes" }, ctx).sort((a, b) => a.bodyFrom - b.bodyFrom);
  const rows: NoteRow[] = [];
  for (const n of taken) {
    // Part of a parent row that is already in the list.
    if (rows.some((r) => n.bodyFrom >= r.range.from && n.bodyTo <= r.range.to)) continue;
    // The running number in its own series, over every note in the document so
    // an ordinal stays the note's number when a scope takes only some of them.
    let ordinal = 0;
    for (const m of spans) {
      if (m.series !== n.series) continue;
      ordinal += 1;
      if (m === n) break;
    }
    rows.push({
      id: `note:${n.series}:${n.from}`,
      range: { from: n.bodyFrom, to: n.bodyTo },
      marker: n.from,
      markerTo: n.to,
      label: String(ordinal),
      series: n.series,
      depth: n.depth,
      text: doc.slice(n.bodyFrom, n.bodyTo),
    });
  }
  return rows;
}

// -------------------------------------------------------------- the viewport

/** Which rows are live for a viewport, with the spacer heights either side. */
export interface RowWindow {
  /** First live row. */
  start: number;
  /** One past the last live row. */
  end: number;
  /** Height of the spacer above the live rows. */
  top: number;
  /** Height of the spacer below them. */
  bottom: number;
}

/** The rows a viewport should keep live: those in view, plus `overscan` either side. */
export function windowOf(heights: readonly number[], scrollTop: number, viewHeight: number, overscan = 1): RowWindow {
  const count = heights.length;
  if (count === 0) return { start: 0, end: 0, top: 0, bottom: 0 };
  const prefix = new Array<number>(count + 1);
  prefix[0] = 0;
  for (let i = 0; i < count; i++) prefix[i + 1] = prefix[i] + Math.max(0, heights[i]);
  const total = prefix[count];
  const topAt = Math.max(0, Math.min(scrollTop, total));
  const bottomAt = Math.max(topAt, Math.min(topAt + Math.max(0, viewHeight), total));
  // First row whose bottom is past the viewport top.
  let start = 0;
  let hi = count;
  while (start < hi) {
    const mid = (start + hi) >> 1;
    if (prefix[mid + 1] <= topAt) start = mid + 1;
    else hi = mid;
  }
  // One past the last row whose top is before the viewport bottom.
  let end = start;
  hi = count;
  while (end < hi) {
    const mid = (end + hi) >> 1;
    if (prefix[mid] < bottomAt) end = mid + 1;
    else hi = mid;
  }
  start = Math.max(0, start - overscan);
  end = Math.min(count, Math.max(end, start) + overscan);
  return { start, end, top: prefix[start], bottom: total - prefix[end] };
}

// ------------------------------------------------------- edits both ways

/** A row's answer to a primary change: its new range and text, or gone. */
export interface RowFollow {
  id: string;
  range?: Range;
  text?: string;
  /** The row's own text changed inside its range, without a reset. */
  local?: true;
  gone?: true;
}

/**
 * Carry every row through a primary change set.
 *
 * `follow` is the single-range rule (`subrange.follow`): outside moves it,
 * inside is the row's own change shifted by its start, a straddling change
 * resets the row's text, and a change that swallows the row says `gone`.
 */
export function followPrimary(rows: readonly NoteRow[], changes: ChangeSet, after: Text): RowFollow[] {
  return rows.map((r) => {
    const f = follow(r.range, changes, after);
    if (f.kind === "gone") return { id: r.id, gone: true as const };
    if (f.kind === "reset") return { id: r.id, range: f.range, text: f.text };
    // A pure move (the common case: an edit in another row, or before this
    // one) leaves the row's text exactly as it was. Only a change inside its
    // own range rewrites it; re-slicing every row from the document each
    // keystroke copied the whole sefer once per letter.
    return f.changes.empty ? { id: r.id, range: f.range } : { id: r.id, range: f.range, local: true as const };
  });
}

/** One row's own change, as changes to the primary. */
export function forwardRow(row: Pick<NoteRow, "range">, changes: ChangeSet) {
  return forward(row.range, changes);
}

// ----------------------------------------------------------- arrow edges

/** Where an arrow at a row's edge goes: the row before or after, or null at the ends. */
export function crossed(index: number, direction: 1 | -1, count: number): number | null {
  const next = index + direction;
  return next >= 0 && next < count ? next : null;
}

// --------------------------------------------------------- the live list

/** What a row's editor is to the list: enough to make, feed and destroy it. */
export interface RowEditor {
  /** Replace the shown text wholesale (a reset, or a re-projection). */
  setText(text: string): void;
  /** Take the keyboard, at the start or the end of the row. */
  focus(edge: "start" | "end"): void;
  destroy(): void;
}

/** The factory a renderer supplies: one single-range editor for one row. */
export type RowEditorFactory = (row: NoteRow, text: string) => RowEditor;

/** What happened to the list when the primary changed. */
export interface PrimaryResult {
  /** Rows whose note was deleted outside the list. */
  gone: string[];
  /** Rows whose range or text moved. */
  changed: NoteRow[];
}

/**
 * The live list: rows, the window, and the editors for the rows in it.
 *
 * The list owns no document. A row's editor is created when the row enters the
 * window and destroyed when it leaves, so what exists is the viewport plus the
 * overscan (`windowOf`) and never the whole sefer. Edits go one way through
 * `forwardRow`; the primary's changes come back through `followPrimary` and
 * reset or drop the affected rows. A state of no editors at all is valid (an
 * empty scope, an unmeasured viewport).
 */
export class NoteList {
  rows: NoteRow[];
  heights: number[];
  readonly live = new Map<string, RowEditor>();
  window: RowWindow = { start: 0, end: 0, top: 0, bottom: 0 };

  constructor(
    rows: NoteRow[],
    private readonly makeEditor: RowEditorFactory,
    estimate: (row: NoteRow) => number = () => 48,
    private readonly overscan = 1,
  ) {
    this.rows = rows;
    this.heights = rows.map(estimate);
  }

  /**
   * Make the live editors the rows in this viewport, and drop the rest.
   * Returns the window so the renderer can place its spacers.
   */
  setViewport(scrollTop: number, viewHeight: number): RowWindow {
    const w = windowOf(this.heights, scrollTop, viewHeight, this.overscan);
    const keep = new Set(this.rows.slice(w.start, w.end).map((r) => r.id));
    for (const [id, ed] of [...this.live]) {
      if (!keep.has(id)) {
        ed.destroy();
        this.live.delete(id);
      }
    }
    for (const row of this.rows.slice(w.start, w.end)) {
      if (!this.live.has(row.id)) this.live.set(row.id, this.makeEditor(row, row.text));
    }
    this.window = w;
    return w;
  }

  /**
   * The height a row's editor takes, once it has been measured on screen.
   * Answers whether that taught the list something: a row measured again at
   * the height the list already holds changes nothing, and its caller need
   * not work the window out again.
   */
  measure(id: string, height: number): boolean {
    const at = this.rows.findIndex((r) => r.id === id);
    if (at < 0) return false;
    const h = Math.max(1, height);
    if (this.heights[at] === h) return false;
    this.heights[at] = h;
    return true;
  }

  /** A row's own change, as primary changes (the caller dispatches them). */
  edit(id: string, changes: ChangeSet) {
    const row = this.rows.find((r) => r.id === id);
    return row ? forwardRow(row, changes) : [];
  }

  /**
   * Carry the list through a change made to the primary (by any box).
   *
   * A row whose range survives keeps its editor and only its range moves; one
   * whose text was reset gets the new text pushed into the editor; one whose
   * note was deleted is removed along with its editor. Never throws for a
   * change of the wrong length: the range rule answers `gone` before any text
   * is moved.
   */
  primaryChanged(changes: ChangeSet, after: Text): PrimaryResult {
    const follows = followPrimary(this.rows, changes, after);
    const gone: string[] = [];
    const changed: NoteRow[] = [];
    const next: NoteRow[] = [];
    const nextHeights: number[] = [];
    for (let i = 0; i < this.rows.length; i++) {
      const row = this.rows[i];
      const f = follows[i];
      if (f.gone || !f.range) {
        gone.push(row.id);
        this.live.get(row.id)?.destroy();
        this.live.delete(row.id);
        continue;
      }
      // Mutate the row in place: a renderer holds the same row object in its
      // per-row handle, and replacing it here would leave that handle pointing
      // at a stale range after the first edit.
      row.range = f.range;
      // The marker is a position in the same document: an edit before it
      // moves it, so a reader asking for the note at the caret (the leader
      // link) still finds the right one without re-asking the engine.
      row.marker = changes.mapPos(row.marker, 1);
      if (row.markerTo !== undefined) row.markerTo = changes.mapPos(row.markerTo, 1);
      if (f.text !== undefined) row.text = f.text;
      else if (f.local) row.text = after.sliceString(f.range.from, f.range.to);
      next.push(row);
      nextHeights.push(this.heights[i]);
      changed.push(row);
      if (f.text !== undefined) this.live.get(row.id)?.setText(f.text);
    }
    this.rows = next;
    this.heights = nextHeights;
    return { gone, changed };
  }

  /** Move the keyboard from a row at its edge to the row before or after it. */
  cross(id: string, direction: 1 | -1): boolean {
    const at = this.rows.findIndex((r) => r.id === id);
    if (at < 0) return false;
    const to = crossed(at, direction, this.rows.length);
    if (to === null) return false;
    const target = this.rows[to];
    // The target row may be out of the window: bring it in and focus it.
    if (!this.live.has(target.id)) {
      this.live.set(target.id, this.makeEditor(target, target.text));
    }
    this.live.get(target.id)!.focus(direction > 0 ? "start" : "end");
    return true;
  }

  /** Destroy every live editor (the box closed or was rebuilt). */
  destroy(): void {
    for (const ed of this.live.values()) ed.destroy();
    this.live.clear();
  }
}

