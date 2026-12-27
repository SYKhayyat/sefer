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
    return { id: r.id, range: f.range };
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

