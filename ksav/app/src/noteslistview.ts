// The visible half of a multi-note view.
//
// `notelist.ts` is the model: the rows a notes scope takes, the virtual window
// and the follow of the primary's changes. This module draws it. Each row in the
// viewport is a real single-range editor of its own: a CodeMirror `EditorView`
// whose document is that note's body text, under the row header the note's
// number prints in. Edits are forwarded to the primary by `subrange.forward`;
// the primary's changes reach the rows through `NoteList.primaryChanged`, so a
// row's editor is never fed a change of the wrong length.
//
// The pane's own `EditorView` stays where it was (the pane state, the undo
// history, `runtime.view`): it is the box's state, hidden behind the list
// (`head`), and every existing reader of a source pane's view keeps working. It
// is no longer what draws the notes: the list is. The adapters that used to
// measure the head's geometry (panescroll's highlight, click-to-go and aligned
// pads) are rewritten for this module's rows in panescroll.

import { carry, fragment, rendered } from "./cliptext";
import { Decoration, EditorView, keymap } from "@codemirror/view";
import { isolateHistory } from "@codemirror/commands";
import { EditorState, Prec, StateEffect, StateField, Transaction, type Transaction as Tr } from "@codemirror/state";
import { NoteList, forwardRow, type NoteRow, type RowEditor } from "./notelist";
import type { Scope } from "./views";
import { canonicalName } from "./mode";
import { opensNoteBody } from "./note-commands";
import { seriesOf } from "./channels";
import { alignPads, leaderCaret, narrowedTo, narrowAnswered, ownPick, type Piece, type Span } from "./narrowing";
import { noteIndexLanded } from "./notes";
import { forwardedEdit, noteRowField } from "./ksav-lang";
import { minimalChange } from "./diff";
import { docTextOf, scan as scanSpans } from "./spans";
import { errorLines, setErrorLines } from "./errorlines";
import * as panestate from "./panestate";
import { allNotesSelected, isWrapped, setAllNotes, wrapParts, type AllNotes } from "./allnotes";
import { noteRemovalRanges } from "./deferred";

/**
 * The notes a scope takes, read straight from the live text while the engine's
 * note index is still answering for that text. A just-inserted `#הערה[]` must
 * be a row at once: the writer's next letter is already on its way.
 */
function provisionalPieces(doc: string, scope: Scope): Piece[] {
  if (scope.part !== "notes" || (scope.under ?? "all") !== "all") return [];
  const nodes = scanSpans(doc).nodes
    .filter((n) => n.hash && n.bodies.length > 0 && opensNoteBody(canonicalName(n.name)))
    .map((n) => ({ n, body: n.bodies[n.bodies.length - 1] }))
    .sort((a, b) => a.n.from - b.n.from);
  const [lo, hi] =
    scope.depth === undefined ? [1, Infinity] : typeof scope.depth === "number" ? [scope.depth, scope.depth] : scope.depth;
  const seriesOfNode = (n: (typeof nodes)[number]["n"]) => seriesOf(canonicalName(n.name), n.args ? doc.slice(n.args.from, n.args.to) : "");
  const taken = nodes.filter(({ n }) => {
    const level = nodes.filter(({ n: m, body }) => m !== n && body.from <= n.from && n.to <= body.to).length + 1;
    if (level < lo || level > hi) return false;
    const series = seriesOfNode(n);
    return !scope.series || scope.series.includes(series);
  });
  const outer = taken.filter(
    ({ n }, i) => !taken.slice(0, i).some(({ body }) => n.from >= body.from && n.to <= body.to),
  );
  const counts = new Map<string, number>();
  return outer.map(({ n, body }) => {
    const series = seriesOfNode(n);
    const ordinal = (counts.get(series) ?? 0) + 1;
    counts.set(series, ordinal);
    return { from: body.from, to: body.to, label: `${series} ${ordinal}`, marker: n.from, markerTo: n.to };
  });
}

/** What the list needs of the box it draws for. */
export interface NotesListOptions {
  paneId: string;
  host: HTMLElement;
  /** The pane's own editor (the state of the box; hidden behind the list). */
  head: EditorView;
  writer: boolean;
  /** The pane's scope, for the provisional rows made before the engine answers. */
  scope: Scope;
}

/** The row highlight, in the row's own coordinates. */
const setRowHighlight = StateEffect.define<{ from: number; to: number } | null>();

const rowHighlight = StateField.define<{ from: number; to: number } | null>({
  create: () => null,
  update(value, tr) {
    for (const e of tr.effects) if (e.is(setRowHighlight)) return e.value;
    if (value === null) return null;
    if (!tr.docChanged) return value;
    const from = tr.changes.mapPos(value.from, -1);
    const to = tr.changes.mapPos(value.to, 1);
    return to > from ? { from, to } : null;
  },
  provide: (f) =>
    EditorView.decorations.from(f, (v) =>
      v ? Decoration.set([Decoration.mark({ class: "notes-box-caret" }).range(v.from, v.to)]) : Decoration.none,
    ),
});

/** How many measurement-driven window recomputes run in a row before one waits for the next frame. */
const MEASURE_FOLLOW_ROUNDS = 4;

/** Do two note ranges describe the same (or a growing) note? */
function overlaps(a: { from: number; to: number }, b: { from: number; to: number }): boolean {
  return a.from <= b.to && b.from <= a.to;
}

/** One visible row: its header, its element and its single-range editor. */
interface RowHandle {
  row: NoteRow;
  wrap: HTMLElement;
  headEl: HTMLElement;
  editorHost: HTMLElement;
  view: EditorView;
  editor: RowEditor;
  /** The row's place in `list.rows`, so the DOM keeps document order. */
  index: number;
  /** Set while a primary-originated text replacement is being applied. */
  applying: { now: boolean };
}

/** The visible list of a notes-list pane. */
export class NotesListView {
  readonly scrollDOM: HTMLElement;
  readonly list: NoteList;
  private readonly rowsEl: HTMLElement;
  private readonly topSpacer: HTMLElement;
  private readonly bottomSpacer: HTMLElement;
  private handles = new Map<string, RowHandle>();
  private pads: readonly number[] = [];
  private spanSig = "";
  private readonly ro: ResizeObserver | undefined;
  private followFrame = 0;
  private destroyed = false;
  /** A window recompute booked by measurements, and the rounds run since a real follow. */
  private measureFollowQueued = false;
  private measureRounds = 0;
  /** The row whose own edit is on its way to the primary right now. */
  private forwardingRow: string | null = null;
  /** Set while every note is selected: a second Ctrl+A (#152). */
  private allSelected: AllNotes | null = null;
  /** The change on its way is one made to all notes, which stay selected. */
  private keepAll = false;

  constructor(private readonly opts: NotesListOptions) {
    const { host, head, writer } = opts;
    this.scrollDOM = document.createElement("div");
    this.scrollDOM.className = "cm-notes-list nl-scroller";
    this.rowsEl = document.createElement("div");
    this.rowsEl.className = "nl-rows";
    this.topSpacer = document.createElement("div");
    this.topSpacer.className = "nl-spacer";
    this.bottomSpacer = document.createElement("div");
    this.bottomSpacer.className = "nl-spacer";
    this.rowsEl.append(this.topSpacer, this.bottomSpacer);
    this.scrollDOM.append(this.rowsEl);
    host.append(this.scrollDOM);

    const doc = docTextOf(head.state.doc);
    const span = narrowedTo(head.state);
    const effective = this.effectiveSpan(span, doc);
    const rows = NotesListView.rowsOfSpan(doc, effective);
    this.spanSig = NotesListView.sigFor(span, effective);
    this.list = new NoteList(rows, (row) => this.makeRow(row, writer), () => 48, 1);
    this.scrollDOM.addEventListener("scroll", () => this.follow(), { passive: true });
    window.addEventListener("resize", this.onResize);
    if (typeof ResizeObserver !== "undefined") {
      // Coalesce into the next frame: `follow` makes row editors and rewrites
      // both spacers, and changing the list's layout *inside* the observer's
      // own callback makes the browser re-observe the box in the same frame
      // ("ResizeObserver loop completed with undelivered notifications"),
      // which the crash handler catches as an uncaught error and shows the
      // crash panel over a window that is perfectly fine.
      this.ro = new ResizeObserver(() => this.bookFollow());
      this.ro.observe(this.scrollDOM);
    }
    // The first window is laid out once the box has a height.
    this.bookFollow();
    // `view.focus()` on the box (the notes chooser does it after writing the
    // first note, for one) must land in a visible row, not on the hidden head
    // editor: a display:none element cannot take focus, and the writer's next
    // keystroke would go nowhere.
    const headFocus = head.focus.bind(head);
    head.focus = () => {
      // Already typing in a row: its own caret is the live one, not the head's
      // (which an asynchronous follow-up may still be holding at the note's
      // start). Do not pull the caret back to that stale position.
      if (this.rowFocused()) return;
      if (!this.focusPosition(head.state.selection.main.head)) headFocus();
    };
  }

  /**
   * Focus the live row holding primary position `pos`, at the same place in it.
   * Answers false when there is no row to take the focus yet.
   */
  private focusPosition(pos: number): boolean {
    const rows = this.list.rows;
    if (!rows.length) return false;
    let index = rows.findIndex((r) => pos >= r.range.from && pos <= r.range.to);
    if (index < 0) index = this.pieceIndexOf(pos);
    const row = rows[index];
    if (!row) return false;
    const local = Math.max(0, Math.min(row.range.to, pos)) - row.range.from;
    // On screen first: a row off screen is dropped by the next window, and the
    // caret goes with it.
    this.revealRow(index);
    let handle = this.handles.get(row.id);
    if (!handle) {
      this.follow();
      handle = this.handles.get(row.id);
    }
    if (!handle) return false;
    handle.view.focus();
    handle.view.dispatch({ selection: { anchor: local, head: local } });
    return true;
  }


  /**
   * After an undo or redo asked for in a row: the caret goes where the change
   * was, when that is in a note this list holds.
   */
  followHistory(pos: number): void {
    if (this.list.rows.some((r) => pos >= r.range.from && pos <= r.range.to)) this.focusPosition(pos);
  }

  /**
   * What the list should draw right now.
   *
   * While the engine's note index has not answered for this text yet (a note
   * has just been inserted), the live document already says where the note's
   * body is: the pure parser reads it synchronously. Without those provisional
   * row positions the list keeps the old rows and the focus has nowhere to go
   * for the new note, so the writer's next letters land in the old note or at
   * the end of the document.
   */
  private effectiveSpan(span: Span | null, doc: string): Span | null {
    if (!span?.pending) return span;
    const pieces = provisionalPieces(doc, this.opts.scope);
    if (!pieces.length) return span;
    // Not `empty`: the engine's last answer was for a text without these notes,
    // and the provisional pieces are what the list draws until it answers again.
    const { empty: _empty, ...rest } = span;
    return { ...rest, pieces };
  }

  /**
   * A signature that changes when the list's membership changes, not when a
   * body merely grows by a keystroke. The primary's changes already move the
   * rows through a growing body; a rebuild on every letter would push the new
   * text into the live row editor mid-dispatch.
   */
  private static sigFor(span: Span | null, effective: Span | null): string {
    if (span?.gone) return "gone";
    if (span?.away) return "away";
    if (span?.empty && !effective?.pieces?.length) return "empty";
    const pieces = effective?.pieces;
    if (pieces?.length) return pieces.map((p) => `${p.marker}:${p.from}:${p.label}`).join(",");
    return NotesListView.sigOf(span);
  }

  /** The rows a `Span` (the engine's or a provisional one) describes. */
  static rowsOfSpan(doc: string, span: Span | null): NoteRow[] {
    if (!span || span.gone || span.empty || span.away) return [];
    const pieces = span.pieces ?? [];
    return pieces.map((p, i): NoteRow => ({
      id: `note:${p.marker}:${p.from}`,
      range: { from: p.from, to: p.to },
      marker: p.marker,
      markerTo: p.markerTo,
      label: p.label || String(i + 1),
      series: "",
      depth: 0,
      text: doc.slice(p.from, p.to),
    }));
  }

  private static sigOf(span: Span | null): string {
    if (!span) return "";
    if (span.gone) return "gone";
    if (span.away) return "away";
    if (span.empty) return "empty";
    return (span.pieces ?? []).map((p) => `${p.from}:${p.to}:${p.label}`).join(",") + (span.pending ? "|p" : "");
  }

  // ------------------------------------------------------------- row factory

  private makeRow(row: NoteRow, writer: boolean): RowEditor {
    const { head } = this.opts;
    const index = this.list.rows.findIndex((r) => r.id === row.id);
    const wrap = document.createElement("div");
    wrap.className = "nl-row";
    wrap.dataset.row = row.id;
    wrap.dataset.index = String(index);
    const headEl = document.createElement("div");
    headEl.className = "notes-box-head";
    headEl.textContent = row.label;
    const editorHost = document.createElement("div");
    editorHost.className = "nl-editor";
    wrap.append(headEl, editorHost);
    // Keep document order among the rows already in the DOM.
    const next = [...this.rowsEl.children].find(
      (c) => c !== this.topSpacer && Number((c as HTMLElement).dataset.index) > index,
    );
    this.rowsEl.insertBefore(wrap, next ?? this.bottomSpacer);

    const state = EditorState.create({
      doc: row.text,
      extensions: [
        Prec.high(
          keymap.of([
            // The first Ctrl+A is the editor's own (this note); with the note
            // already wholly selected, the next one takes all of them.
            { key: "Mod-a", run: (v) => this.selectAllNotes(v) },
            { key: "ArrowDown", run: (v) => this.arrowAt(row.id, 1, v) },
            { key: "ArrowUp", run: (v) => this.arrowAt(row.id, -1, v) },
          ]),
        ),
        ...panestate.paneWiring().rowExtensions(writer),
        // The row's whole document is one note's body (ksav-lang.noteRowField):
        // nested notes draw as prose and a heading in the note gets its
        // `pm-in-note` mark, as they did in the single-editor box.
        noteRowField.init(() => true),
        rowHighlight,
        // The row carries no history of its own: every edit is the primary's
        // (decisions/2026-11-23-frontends-are-views-in-boxes.md section 2, one
        // history), and a row-local stack would diverge from it.
        EditorState.transactionExtender.of(() => ({ annotations: Transaction.addToHistory.of(false) })),
        EditorView.editorAttributes.of({ class: "nl-row-editor" }),
      ],
    });

    const applying = { now: false };
    const held: { view?: EditorView; dead?: boolean } = {};
    const dispatchRow = (tr: Tr) => {
      const view = held.view;
      if (!view) return;
      if (applying.now || !tr.docChanged) {
        view.update([tr]);
        if (tr.selection && !tr.docChanged) this.reportSelection(row, tr);
        return;
      }
      // A row's own edit goes to the primary, in primary coordinates. Apply it
      // to the row first: the primary's mirrored change runs `onHeadTransaction`
      // on this list and refreshes the row's highlight, which may leave the
      // row's state no longer equal to the one this transaction started from.
      const primary = panestate.primaryView();
      const target = primary ?? head;
      const specs = forwardRow(row, tr.changes);
      const main = tr.state.selection.main;
      view.update([tr]);
      panestate.setForwarding(true);
      const wasForwardingRow = this.forwardingRow;
      this.forwardingRow = row.id;
      try {
        if (specs.length) {
          target.dispatch({
            changes: specs,
            selection: { anchor: row.range.from + main.anchor, head: row.range.from + main.head },
            annotations: forwardedEdit.of(true),
            userEvent: tr.annotation(Transaction.userEvent),
          });
        }
      } finally {
        this.forwardingRow = wasForwardingRow;
        panestate.setForwarding(false);
      }
      // The primary's change came back through the list and may have replaced
      // this row's text (or dropped the row altogether).
      if (held.dead) return;
      if (tr.selection) this.reportSelection(row, tr);
    };
    const view: EditorView = new EditorView({ state, parent: editorHost, dispatch: dispatchRow });
    held.view = view;
    rowViews.add(view);
    rowPanes.set(view, this.opts.paneId);
    const handle: RowHandle = {
      row,
      wrap,
      headEl,
      editorHost,
      view,
      index,
      applying,
      editor: {
        setText: (text: string) => this.setRowText(handle, text),
        focus: (edge) => {
          view.focus();
          view.dispatch({ selection: { anchor: edge === "start" ? 0 : view.state.doc.length } });
        },
        destroy: () => {
          held.dead = true;
          view.destroy();
          wrap.remove();
        },
      },
    };
    this.handles.set(row.id, handle);
    this.syncRowErrorLines(handle);
    if (this.pads[index]) headEl.style.paddingTop = `${this.pads[index]}px`;
    queueMicrotask(() => {
      if (this.destroyed || !wrap.isConnected) return;
      // The measured height can be far from the 48px estimate the virtual
      // window was widened with (a long note is hundreds of pixels tall).
      // Work the window out again from the heights that are now known, or the
      // rows it let in believing they fit stay live off screen.
      //
      // Only when the measurement is news: a row that comes back into the
      // window has the height the list already holds for it, and recomputing
      // the window then would only drop rows the next window wants back —
      // destroy the editors, make them again, measure them again — without
      // ever settling.
      if (this.list.measure(row.id, wrap.offsetHeight)) this.bookMeasureFollow();
    });
    return handle.editor;
  }

  private setRowText(handle: RowHandle, text: string): void {
    const view = handle.view;
    const was = docTextOf(view.state.doc);
    if (was === text) return;
    // Replace only what differs, so the row's caret stays where it was in the
    // note: a whole-document replacement maps a caret in the middle to the
    // start (or end) of the row whenever another pane edits the same note.
    handle.applying.now = true;
    try {
      view.dispatch({ changes: minimalChange(was, text) });
    } finally {
      handle.applying.now = false;
    }
  }

  // ---------------------------------------------------------- arrow edges

  private arrowAt(rowId: string, dir: 1 | -1, v: EditorView): boolean {
    const sel = v.state.selection.main;
    if (!sel.empty) return false;
    if (dir > 0 && sel.head < v.state.doc.length) return false;
    if (dir < 0 && sel.head > 0) return false;
    const at = this.list.rows.findIndex((r) => r.id === rowId);
    const to = at + dir;
    if (!this.list.cross(rowId, dir)) return false;
    // The row the arrows crossed into may be just outside the window; its
    // editor is live now, so bring it on screen as well as into focus.
    this.revealRow(to);
    return true;
  }

  private revealRow(index: number): void {
    if (index < 0 || index >= this.list.rows.length) return;
    const top = this.pieceTop(index);
    const bottom = top + (this.list.heights[index] ?? 48);
    const view = this.scrollDOM;
    // Already wholly in view: nothing to scroll and nothing to recompute. A
    // row reports its caret on every keystroke, and laying the window out
    // again for a row that is already on screen forced a layout per letter.
    if (top >= view.scrollTop && bottom <= view.scrollTop + view.clientHeight) return;
    if (top < view.scrollTop) view.scrollTop = top;
    else view.scrollTop = bottom - view.clientHeight;
    this.follow();
  }

  // ------------------------------------------------------------ all notes

  private selectAllNotes(v: EditorView): boolean {
    const sel = v.state.selection.main;
    if (sel.from !== 0 || sel.to !== v.state.doc.length) return false;
    this.allSelected = {
      format: (spelled) => this.formatAll(spelled),
      clear: () => this.clearAll(),
    };
    setAllNotes(this.allSelected);
    this.rowsEl.classList.add("nl-all");
    // On the window and ahead of the editors: the focused row may scroll out of
    // the virtual window and be destroyed while all notes stay selected.
    window.addEventListener("keydown", this.onAllKey, true);
    window.addEventListener("copy", this.onAllCopy, true);
    window.addEventListener("cut", this.onAllCopy, true);
    window.addEventListener("paste", this.onAllPaste, true);
    document.addEventListener("focusin", this.onAllLeave, true);
    this.scrollDOM.addEventListener("pointerdown", this.onAllPointer, true);
    return true;
  }

  private clearAll(): void {
    if (!this.allSelected) return;
    if (allNotesSelected() === this.allSelected) setAllNotes(null);
    this.allSelected = null;
    this.rowsEl.classList.remove("nl-all");
    window.removeEventListener("keydown", this.onAllKey, true);
    window.removeEventListener("copy", this.onAllCopy, true);
    window.removeEventListener("cut", this.onAllCopy, true);
    window.removeEventListener("paste", this.onAllPaste, true);
    document.removeEventListener("focusin", this.onAllLeave, true);
    this.scrollDOM.removeEventListener("pointerdown", this.onAllPointer, true);
  }

  /** Is this event the list's: in one of its rows, or with nothing focused? */
  private ofList(e: Event): boolean {
    const at = e.target as Node;
    return at === document.body || this.scrollDOM.contains(at);
  }

  private readonly onAllKey = (e: KeyboardEvent): void => {
    if (!this.ofList(e) || ["Control", "Shift", "Alt", "Meta", "CapsLock"].includes(e.key)) return;
    const mod = e.ctrlKey || e.metaKey;
    const claim = () => {
      e.preventDefault();
      e.stopPropagation();
    };
    if (e.key === "Delete" || e.key === "Backspace") {
      claim();
      this.deleteAll();
    } else if (mod && !e.altKey && e.keyCode === 65) {
      claim();
    } else if (e.key === "Escape") {
      claim();
      this.clearAll();
    } else if (!mod && !e.altKey && !/^F\d+$/.test(e.key)) {
      // Typing or moving ends the selection. A letter must not replace the one
      // note whose text happens to be selected underneath.
      this.clearAll();
      this.collapseRows();
      if (e.key.length === 1 || e.key === "Enter" || e.key === "Tab") claim();
    }
  };

  private readonly onAllCopy = (e: ClipboardEvent): void => {
    if (!this.ofList(e) || !e.clipboardData) return;
    e.preventDefault();
    e.stopPropagation();
    const doc = docTextOf(this.opts.head.state.doc);
    const source = this.list.rows.map((r) => doc.slice(r.range.from, r.range.to)).join("\n");
    if (this.opts.writer) {
      // As the writer's own copy does: no markup for anyone but Ksav.
      const made = carry(source, rendered(fragment(doc, source)));
      e.clipboardData.setData("text/plain", made.plain);
      e.clipboardData.setData("text/html", made.html);
      e.clipboardData.setData(made.type, made.data);
    } else e.clipboardData.setData("text/plain", source);
    if (e.type === "cut") this.deleteAll();
  };

  private readonly onAllPaste = (e: ClipboardEvent): void => {
    if (!this.ofList(e)) return;
    // Pasting "over all the notes" has no one meaning: drop the selection
    // instead of replacing whichever note the keyboard is in.
    e.preventDefault();
    e.stopPropagation();
    this.clearAll();
    this.collapseRows();
  };

  private readonly onAllLeave = (e: Event): void => {
    const at = e.target as Element;
    if (at.closest?.(".cm-content") && !this.scrollDOM.contains(at)) this.clearAll();
  };

  private readonly onAllPointer = (e: Event): void => {
    // The list's own scrollbar is not a click on a note.
    if (e.target !== this.scrollDOM) this.clearAll();
  };

  /** Put each row's caret at the end of what it had selected. */
  private collapseRows(): void {
    for (const h of this.handles.values()) {
      const sel = h.view.state.selection.main;
      if (!sel.empty) h.view.dispatch({ selection: { anchor: sel.to } });
    }
  }

  /** One change to the primary, and one undo step of its own. */
  private dispatchAll(changes: { from: number; to?: number; insert?: string }[], userEvent: string): void {
    const target = panestate.primaryView() ?? this.opts.head;
    const was = panestate.forwarding;
    panestate.setForwarding(true);
    try {
      target.dispatch({
        changes,
        annotations: [forwardedEdit.of(true), isolateHistory.of("full")],
        userEvent,
      });
    } finally {
      panestate.setForwarding(was);
    }
  }

  private deleteAll(): void {
    const doc = docTextOf(this.opts.head.state.doc);
    const cuts = noteRemovalRanges(doc, this.list.rows.map((r) => r.marker));
    this.clearAll();
    if (cuts.length) this.dispatchAll(cuts, "delete.selection");
  }

  private formatAll(spelled: string): boolean {
    const parts = wrapParts(spelled);
    if (!parts) return false;
    const { open, close } = parts;
    const doc = docTextOf(this.opts.head.state.doc);
    const ranges = this.list.rows.map((r) => r.range).filter((r) => r.to > r.from);
    if (!ranges.length) return false;
    const off = ranges.every((r) => isWrapped(doc.slice(r.from, r.to), open, close));
    const changes = ranges.flatMap((r): { from: number; to?: number; insert?: string }[] =>
      off
        ? [
            { from: r.from, to: r.from + open.length },
            { from: r.to - close.length, to: r.to },
          ]
        : [
            { from: r.from, insert: open },
            { from: r.to, insert: close },
          ],
    );
    this.keepAll = true;
    try {
      this.dispatchAll(changes, "input.format");
    } finally {
      this.keepAll = false;
    }
    return true;
  }

  // ----------------------------------------------------- primary <-> rows

  /** Called for every transaction of the head view (the box's own state). */
  onHeadTransaction(tr: Tr): void {
    if (this.destroyed) return;
    let removed = false;
    if (tr.docChanged) {
      if (!this.keepAll) this.clearAll();
      const result = this.list.primaryChanged(tr.changes, tr.newDoc);
      removed = result.gone.length > 0;
      this.applySpacers();
      this.syncRows();
    }
    // The aligned pads are the box's own state; the list is what draws them.
    const pads = this.opts.head.state.field(alignPads, false) ?? [];
    if (pads.length !== this.pads.length || pads.some((v, i) => v !== this.pads[i])) this.applyPads(pads);

    // The span -- which notes the list holds -- only changes when the text
    // does, or when the engine answers the note index or a narrowing question.
    // A plain caret transaction (a row reporting where its selection is) or a
    // decoration effect leaves it exactly as it was, and recomputing it on a
    // 600 KB document cost most of a keystroke.
    const answered = tr.effects.some((e) => e.is(narrowAnswered) || e.is(noteIndexLanded));
    // A change that came from one of this list's own rows is already in that
    // row's editor, in its own coordinates, and the rows have just followed it
    // through `primaryChanged`. The engine's answer for the new text rebuilds
    // the list if the membership really changed; asking for the whole
    // document's provisional notes and rebuilding here would undo the work of
    // every keystroke.
    const rowEdit = tr.docChanged && this.forwardingRow !== null;
    if ((tr.docChanged && !rowEdit) || answered || removed) {
      const span = narrowedTo(this.opts.head.state);
      const effective = this.effectiveSpan(span, docTextOf(this.opts.head.state.doc));
      const sig = NotesListView.sigFor(span, effective);
      // A row the primary change swallowed is gone from `list.rows` even when
      // the signature lands the same (a wholesale replacement by text of the
      // same shape), so `removed` rebuilds too.
      if (sig !== this.spanSig || removed) {
        this.spanSig = sig;
        // Pending with no pieces is the conservative answer while the engine's
        // note index catches up with this keystroke. Not even a provisional
        // piece: keep the rows we have, and the primary change has already
        // carried them. Clearing the list here would take the caret out of the
        // row being typed in.
        if (!(effective?.pending && !effective.pieces?.length)) this.rebuild(effective);
      }
    }
    this.syncErrorLines();
    this.refreshHighlight();
  }

  /** Whether the keyboard is in one of this list's row editors. */
  private rowFocused(): boolean {
    const active = document.activeElement;
    if (!active) return false;
    for (const h of this.handles.values()) if (h.view.dom.contains(active)) return true;
    return false;
  }

  /**
   * Push a primary change made outside a row (a note key, a body edit, an undo)
   * into the live row editors that show that text. A row's own edit is left to
   * its own transaction, which is still on its way through `dispatchRow`.
   */
  private syncRows(): void {
    for (const h of this.handles.values()) {
      if (h.row.id === this.forwardingRow) continue;
      if (docTextOf(h.view.state.doc) !== h.row.text) h.editor.setText(h.row.text);
    }
  }

  /**
   * The list of pieces changed (a scope move, the engine's answer landing, a
   * note added or removed).
   *
   * Rows that still describe the same note keep their row object, their live
   * editor and their height: every keystroke moves a body's end, so the engine's
   * new answer differs on almost every transaction. Destroying and rebuilding
   * all rows here would drop the caret out of the row being typed in.
   */
  private rebuild(span: Span | null): void {
    const doc = docTextOf(this.opts.head.state.doc);
    const next = NotesListView.rowsOfSpan(doc, this.effectiveSpan(span, doc));
    const old = this.list.rows;
    const oldHeights = this.list.heights;
    const focusedHandle = [...this.handles.values()].find((h) => h.view.dom.contains(document.activeElement));
    const focusedId = focusedHandle?.row.id ?? null;
    const focusedSel = focusedHandle ? focusedHandle.view.state.selection.main : null;
    const used = new Set<number>();
    const rows: NoteRow[] = next.map((nr, j) => {
      // Prefer the same index; otherwise the first unused old row whose range
      // still overlaps (or touches) the new one.
      let match = -1;
      if (j < old.length && !used.has(j) && overlaps(old[j].range, nr.range)) match = j;
      if (match < 0) {
        match = old.findIndex((r, i) => !used.has(i) && overlaps(r.range, nr.range));
      }
      if (match < 0 && old.length === next.length && j < old.length && !used.has(j)) match = j;
      if (match >= 0) {
        used.add(match);
        const keep = old[match];
        keep.range = nr.range;
        keep.marker = nr.marker;
        keep.markerTo = nr.markerTo;
        keep.label = nr.label;
        keep.series = nr.series;
        keep.depth = nr.depth;
        keep.text = nr.text;
        return keep;
      }
      return nr;
    });
    const heights: number[] = rows.map((r) => {
      const match = old.indexOf(r);
      return match >= 0 ? oldHeights[match] ?? 48 : 48;
    });
    // Drop the handles and live editors of notes that left the list.
    const keepIds = new Set(rows.map((r) => r.id));
    for (const [id, h] of [...this.handles]) {
      if (keepIds.has(id)) continue;
      this.handles.delete(id);
      this.list.live.delete(id);
      h.editor.destroy();
    }
    this.list.rows = rows;
    this.list.heights = heights;
    // Matched rows keep their editor; bring the header and the index up to date.
    for (const h of this.handles.values()) {
      const index = rows.indexOf(h.row);
      if (index < 0) continue;
      h.index = index;
      h.wrap.dataset.index = String(index);
      if (h.headEl.textContent !== h.row.label) h.headEl.textContent = h.row.label;
      if (docTextOf(h.view.state.doc) !== h.row.text) h.editor.setText(h.row.text);
    }
    this.applyPads(this.pads);
    this.applySpacers();
    this.follow();
    // Keep the keyboard where it was: in a row that survived, or move it from
    // the hidden head into a row once one exists (the fallback that let the
    // writer keep typing while the first note's list was still on its way).
    const head = this.opts.head;
    if (focusedId && this.handles.has(focusedId)) {
      // The row that was taking the typing keeps its own caret, not the head's
      // (which may still be where the note was opened).
      const h = this.handles.get(focusedId)!;
      h.view.focus();
      if (focusedSel) {
        const len = h.view.state.doc.length;
        const anchor = Math.max(0, Math.min(len, focusedSel.anchor));
        const headAt = Math.max(0, Math.min(len, focusedSel.head));
        h.view.dispatch({ selection: { anchor, head: headAt }, annotations: Transaction.addToHistory.of(false) });
      }
    } else if (head.dom.contains(document.activeElement)) {
      // The keyboard was on the hidden head (a note just opened, no row yet):
      // move it into the row that now holds the caret.
      this.focusPosition(head.state.selection.main.head);
    }
  }

  /**
   * The compile's error marks, in the row editors that draw the marked lines.
   *
   * The diagnostic names a line in the pane's own document (the hidden head),
   * and the marks are dispatched to the source panes' views — the head is one
   * of them, but it draws nothing. The rows are what the writer sees, so the
   * head's marked lines are intersected with each row's range and handed to its
   * editor in the row's own line numbers.
   */
  private syncErrorLines(): void {
    for (const h of this.handles.values()) this.syncRowErrorLines(h);
  }

  private syncRowErrorLines(h: RowHandle): void {
    const headDoc = this.opts.head.state.doc;
    const marked = this.opts.head.state.field(errorLines, false) ?? [];
    const local: number[] = [];
    for (const n of marked) {
      if (n < 1 || n > headDoc.lines) continue;
      const line = headDoc.line(n);
      if (line.from > h.row.range.to || line.to < h.row.range.from) continue;
      const at = Math.max(line.from, h.row.range.from) - h.row.range.from;
      const rowDoc = h.view.state.doc;
      local.push(rowDoc.lineAt(Math.max(0, Math.min(at, rowDoc.length))).number);
    }
    const want = [...new Set(local)].sort((a, b) => a - b);
    const now = h.view.state.field(errorLines, false) ?? [];
    if (now.length === want.length && now.every((v, i) => v === want[i])) return;
    h.view.dispatch({ effects: setErrorLines.of(want) });
  }

  /**
   * Light the row the box's last pick is in.
   *
   * The pick (`ownPick`, or the leader's caret) is a primary position, and the
   * rows already hold the current note ranges: the piece is the row whose
   * range contains it. The old reading went through `currentNote`, which asks
   * for the notes span of the text as it is now — and on every edit that put a
   * whole-document narrowing question on the wire from inside the keystroke.
   */
  private refreshHighlight(): void {
    const state = this.opts.head.state;
    const pick = state.field(ownPick, false) ?? state.field(leaderCaret, false) ?? null;
    const piece = pick !== null ? this.pieceNear(pick) : null;
    for (const h of this.handles.values()) {
      let local: { from: number; to: number } | null = null;
      if (piece && piece.to > piece.from) {
        const from = Math.max(piece.from, h.row.range.from);
        const to = Math.min(piece.to, h.row.range.to);
        if (to > from) local = { from: from - h.row.range.from, to: to - h.row.range.from };
      }
      const now = h.view.state.field(rowHighlight, false) ?? null;
      if (local?.from === now?.from && local?.to === now?.to) continue;
      h.view.dispatch({ effects: setRowHighlight.of(local) });
    }
  }

  /** A caret or selection in a row: put the box's own caret at the same place. */
  private reportSelection(row: NoteRow, tr: Tr): void {
    const head = this.opts.head;
    const main = tr.state.selection.main;
    const from = row.range.from;
    // The selection is this row's own, already in primary coordinates: mark it
    // a forward so the box's guard does not re-ask for the list of notes to
    // clamp it (that question carries the whole document to the engine, and it
    // was on every keystroke's path).
    panestate.setForwarding(true);
    try {
      head.dispatch({
        selection: { anchor: from + main.anchor, head: from + main.head },
        userEvent: "select",
        annotations: Transaction.addToHistory.of(false),
      });
    } finally {
      panestate.setForwarding(false);
    }
    // A caret put inside a row (a programmatic selection, or a row scrolled
    // into view) makes the list follow it, just as a caret in the body scrolls
    // the list to the note under it.
    this.revealRow(this.list.rows.findIndex((r) => r.id === row.id));
  }

  // ------------------------------------------------------ the virtual window

  private follow(fromMeasure = false): void {
    if (this.destroyed) return;
    if (!fromMeasure) this.measureRounds = 0;
    const w = this.list.setViewport(this.scrollDOM.scrollTop, Math.max(0, this.scrollDOM.clientHeight));
    this.applySpacers(w.top, w.bottom);
  }

  /**
   * Work the window out once after a batch of row measurements rather than
   * once per measured row.
   *
   * A recompute can bring in more rows whose measurements change the heights
   * again, so a few rounds in a row are expected; they are capped. Past the
   * cap the recompute waits for the next frame, because a layout that keeps
   * moving the window (scroll anchoring does when a spacer above the viewport
   * changes height) must never be allowed to hold the microtask queue forever:
   * no frame ever runs, and every round makes fresh row editors.
   */
  private bookMeasureFollow(): void {
    if (this.destroyed || this.measureFollowQueued) return;
    this.measureFollowQueued = true;
    queueMicrotask(() => {
      this.measureFollowQueued = false;
      if (this.destroyed) return;
      if (this.measureRounds >= MEASURE_FOLLOW_ROUNDS) {
        this.measureRounds = 0;
        this.bookFollow();
        return;
      }
      this.measureRounds += 1;
      this.follow(true);
    });
  }

  private onResize = () => this.bookFollow();

  /** Lay the virtual window out once on the next frame, never twice. */
  private bookFollow(): void {
    if (this.destroyed || this.followFrame) return;
    this.followFrame = requestAnimationFrame(() => {
      this.followFrame = 0;
      if (!this.destroyed) this.follow();
    });
  }

  private applySpacers(top?: number, bottom?: number): void {
    const w = this.list.window;
    const t = top ?? w.top;
    const b = bottom ?? w.bottom;
    this.topSpacer.style.height = `${Math.max(0, Math.round(t))}px`;
    this.bottomSpacer.style.height = `${Math.max(0, Math.round(b))}px`;
  }

  // ------------------------------------------------------------ panescroll

  /**
   * The note at a primary position, read off the rows the list already holds.
   *
   * This is `narrowing.currentNote` without its question to the engine: the
   * rows carry the current body ranges and markers, so the box's follower link
   * (caret in the list -> leader's caret beside the note's chip) does not put a
   * whole-document narrowing request on the wire for every caret report.
   */
  pieceNear(pos: number): Piece | null {
    const rows = this.list.rows;
    if (!rows.length) return null;
    const piece = (r: NoteRow): Piece => ({
      from: r.range.from,
      to: r.range.to,
      label: r.label,
      marker: r.marker,
      markerTo: r.markerTo ?? r.marker,
    });
    for (const r of rows) if (pos >= r.range.from && pos <= r.range.to) return piece(r);
    const doc = this.opts.head.state.doc;
    if (pos < 0 || pos > doc.length) return null;
    const line = doc.lineAt(pos);
    let before: NoteRow | null = null;
    let after: NoteRow | null = null;
    let beforeAt = -Infinity;
    let afterAt = Infinity;
    for (const r of rows) {
      const at = r.marker;
      if (at < line.from || at > line.to) continue;
      if (at <= pos) {
        if (at > beforeAt) {
          before = r;
          beforeAt = at;
        }
      } else if (at < afterAt) {
        after = r;
        afterAt = at;
      }
    }
    const near = before ?? after;
    return near ? piece(near) : null;
  }

  /** The piece whose body holds this primary position, or the row after it. */
  pieceIndexOf(pos: number): number {
    for (let i = 0; i < this.list.rows.length; i++) {
      if (pos <= this.list.rows[i].range.to) return i;
    }
    return this.list.rows.length - 1;
  }

  /** The row standing at content height `y`. */
  pieceIndexOfHeight(y: number): number {
    let acc = 0;
    for (let i = 0; i < this.list.heights.length; i++) {
      acc += this.list.heights[i];
      if (y < acc) return i;
    }
    return Math.max(0, this.list.rows.length - 1);
  }

  /** The primary position a leader scrolled to content height `y` is looking at. */
  positionAtHeight(y: number): number {
    const i = this.pieceIndexOfHeight(y);
    return this.list.rows[i]?.range.from ?? 0;
  }

  /** Recompute the live window now (a scroll was written programmatically). */
  followNow(): void {
    this.follow();
  }

  /** Content top of row `i` (its header's top, without an aligned pad). */
  pieceTop(i: number): number {
    let y = 0;
    for (let k = 0; k < i && k < this.list.heights.length; k++) y += this.list.heights[k];
    return y;
  }

  /** Pad each row's header level with its marker in the box the list follows. */
  applyPads(pads: readonly number[]): void {
    this.pads = pads;
    for (const h of this.handles.values()) {
      const pad = pads[h.index] ?? 0;
      h.headEl.style.paddingTop = pad ? `${pad}px` : "";
    }
  }

  /** Scroll the list so that a note's row sits at `frac` of the viewport. */
  scrollToPiece(i: number, frac: number): boolean {
    if (i < 0 || i >= this.list.rows.length) return false;
    this.scrollDOM.scrollTop = Math.max(0, this.pieceTop(i) - frac * this.scrollDOM.clientHeight);
    return true;
  }

  /** Height of the whole list's content, spacers and estimates included. */
  contentHeight(): number {
    return this.list.heights.reduce((a, b) => a + b, 0);
  }

  destroy(): void {
    if (this.destroyed) return;
    this.destroyed = true;
    this.clearAll();
    window.removeEventListener("resize", this.onResize);
    if (this.followFrame) cancelAnimationFrame(this.followFrame);
    this.followFrame = 0;
    this.ro?.disconnect();
    for (const h of this.handles.values()) h.editor.destroy();
    this.handles.clear();
    this.list.destroy();
    this.scrollDOM.remove();
  }
}

// ---------------------------------------------------------------- registry

const views = new Map<string, NotesListView>();

/**
 * The live row editors, by identity. A row editor is a box's view of one note,
 * not a pane (it is not in `panestate.paneViews`), and `paneview.inHistory` asks
 * this so that Ctrl+Z in a row undoes on the shared primary history.
 */
const rowViews = new WeakSet<EditorView>();
const rowPanes = new WeakMap<EditorView, string>();

export function isNotesRowView(v: EditorView): boolean {
  return rowViews.has(v);
}

/** Put a row's list where an undo or redo changed the text. */
export function followToRow(v: EditorView, pos: number): void {
  const pane = rowPanes.get(v);
  if (pane !== undefined) views.get(pane)?.followHistory(pos);
}

/** The pane whose notes-list holds this row editor, if it is one. */
export function notesRowPaneId(v: EditorView): string | undefined {
  return rowPanes.get(v);
}

/** The visible list of a notes-list pane, when it has one. */
export function notesListViewOf(paneId: string): NotesListView | undefined {
  return views.get(paneId);
}

/** Build the visible list for `paneId`, over the box's hidden head view. */
export function mountNotesListView(opts: NotesListOptions): NotesListView {
  const old = views.get(opts.paneId);
  if (old) old.destroy();
  const v = new NotesListView(opts);
  views.set(opts.paneId, v);
  return v;
}

export function forgetNotesListView(paneId: string): void {
  views.get(paneId)?.destroy();
  views.delete(paneId);
}
