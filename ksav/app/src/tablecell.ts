// Editing a drawn table's cells in place, as in a word processor (#209).
//
// The document stays the one source of truth. The cell the selection is in gets
// a small editor of its own, holding that cell's words with the writer's drawing
// and input rules; what is typed there is written into the document at once, and
// the document's selection follows the cell's caret, so the ribbon, the app's
// keys and undo all act on the right place.

import { docTextOf } from "./spans";
import { Annotation, EditorSelection, EditorState, Prec } from "@codemirror/state";
import type { Extension, Transaction, TransactionSpec } from "@codemirror/state";
import { Direction, EditorView, keymap, runScopeHandlers, ViewPlugin } from "@codemirror/view";
import type { ViewUpdate } from "@codemirror/view";
import { standardKeymap } from "@codemirror/commands";
import { cellEditing, cellHolding, drawnTableAt, forwardedEdit, proseMode, proseReveal, restoreCell, writerAtomic } from "./ksav-lang";
import type { DrawnTable } from "./ksav-lang";
import { settings } from "./settings";
import * as spell from "./spell";
import { voidAction } from "./asyncaction";
import { openSpellMenu, spellTip } from "./spellcheck";
import { cellWords, step, writerEdit, writerInput } from "./writerinput";

// ---------------------------------------------------------------- moving between cells

/** The nearest editable cell after (`by` 1) or before (-1) cell `i`, or -1. */
export function nextCell(table: DrawnTable, i: number, by: 1 | -1): number {
  for (let j = i + by; j >= 0 && j < table.cells.length; j += by) if (table.cells[j].editable) return j;
  return -1;
}

/** The editable cell in the row above (-1) or below (1) cell `i`, in the same column, or -1. */
export function cellAcross(table: DrawnTable, i: number, by: 1 | -1): number {
  const at: { row: number; col: number; span: number }[] = [];
  let row = 0;
  let col = 0;
  for (const c of table.cells) {
    at.push({ row, col, span: c.span });
    col += c.span;
    if (col >= table.cols) {
      row++;
      col = 0;
    }
  }
  const here = at[i];
  return at.findIndex(
    (c, j) => c.row === here.row + by && c.col <= here.col && here.col < c.col + c.span && table.cells[j].editable,
  );
}

/**
 * A new empty row after the last cell, written the way the last cell is, with
 * the caret in its first cell. Null when the table ends in something else.
 */
export function newRow(state: EditorState, table: DrawnTable): TransactionSpec | null {
  const last = table.cells[table.cells.length - 1];
  if (!last?.editable) return null;
  const head = state.doc.sliceString(table.from, last.from);
  const m = /(#?)([^\s#()[\],]*)(?:\([^()]*\))?\[$/u.exec(head);
  if (!m) return null;
  const [, hash, written] = m;
  // A row added under a header row is an ordinary one.
  const name = written.includes("כותרת") ? "תא" : /head/iu.test(written) ? "cell" : written;
  const cell = `${hash}${name}[]`;
  const insert = (hash ? ` ${cell}` : `, ${cell}`).repeat(table.cols);
  const at = last.to + 1;
  return {
    changes: { from: at, insert },
    selection: { anchor: at + (hash ? 1 : 2) + cell.length - 1 },
    userEvent: "input",
  };
}

// ---------------------------------------------------------------- what kind of edit

/**
 * How an edit made in the cell is told to the document. A paste or a drop keeps
 * its name, so that it is an undo step of its own as it is in the text; the
 * cell has already placed it, so the document's caret filter is told to leave it.
 */
export function forwarded(transactions: readonly Transaction[]): Pick<TransactionSpec, "userEvent" | "annotations"> {
  for (const userEvent of ["input.paste", "input.drop"]) {
    if (transactions.some((tr) => tr.isUserEvent(userEvent))) return { userEvent, annotations: forwardedEdit.of(true) };
  }
  return { userEvent: transactions.some((tr) => tr.isUserEvent("delete")) ? "delete" : "input.type" };
}

// ---------------------------------------------------------------- spelling

/** The document's squiggles that lie in `from`..`to`, in the cell's own offsets. */
export function cellMisspellings(list: readonly spell.Misspelling[], from: number, to: number): spell.Misspelling[] {
  return list.filter((m) => m.start >= from && m.start + m.len <= to).map((m) => ({ ...m, start: m.start - from }));
}

// ---------------------------------------------------------------- the editor in the cell

/** A change that came from the document, not to be written back to it. */
const fromDocument = Annotation.define<boolean>();

interface Mounted {
  view: EditorView;
  cell: HTMLElement;
  wrap: HTMLElement;
  /** Where the cell's words start in the document. */
  from: number;
}

class CellEditor {
  private on: Mounted | null = null;
  private writing = false;
  /** The cell had the keyboard before the grid was drawn again under it. */
  private held = false;

  constructor(readonly outer: EditorView) {
    outer.dom.addEventListener("pm-cell-click", this.click);
    outer.contentDOM.addEventListener("focus", this.focused);
    outer.requestMeasure({ read: () => null, write: () => queueMicrotask(() => this.sync()) });
  }

  // Before the drawing changes: a cell taken off the page has lost the focus
  // by the time `sync` looks, and the keyboard would be left nowhere.
  update() {
    this.held = !!this.on?.view.hasFocus;
  }

  destroy() {
    this.outer.dom.removeEventListener("pm-cell-click", this.click);
    this.outer.contentDOM.removeEventListener("focus", this.focused);
    this.on?.view.destroy();
    this.on = null;
  }

  /**
   * The document took the focus while its caret is in a cell: a command (insert
   * table, a ribbon button) ends by focusing it. The browser's own event, since
   * the editor's `focusChanged` says nothing when focus leaves and returns at once.
   */
  private focused = () => {
    queueMicrotask(() => {
      if (document.activeElement === this.outer.contentDOM && this.where()) this.refocus();
    });
  };

  private click = (e: Event) => {
    const inner = this.on?.view;
    if (!inner) return;
    const { x, y } = (e as CustomEvent<{ x: number; y: number }>).detail;
    inner.focus();
    const at = inner.posAtCoords({ x, y }, false);
    inner.dispatch({ selection: { anchor: at } });
  };

  /** The table and cell the document's selection is in. */
  private where(): { table: DrawnTable; i: number } | null {
    const { from, to } = this.outer.state.selection.main;
    const table = drawnTableAt(this.outer.state, from);
    if (!table) return null;
    const i = cellHolding(table, from, to);
    return i < 0 ? null : { table, i };
  }

  /** The DOM of the drawn table that starts at `from`. */
  private wrapAt(from: number): HTMLElement | null {
    const all = this.outer.contentDOM.querySelectorAll<HTMLElement>(".pm-table-wrap");
    return [...all].find((el) => this.outer.posAtDOM(el) === from) ?? null;
  }

  /** Put the cell editor where the document's selection is, holding what is there. */
  sync() {
    if (this.writing) return;
    const at = this.where();
    const wrap = at && this.wrapAt(at.table.from);
    const cell = wrap?.querySelectorAll<HTMLElement>(":scope > table > tbody > tr > *")[at!.i];
    // Held, unless the focus has since gone to something the writer chose.
    const lost = this.held && (!document.activeElement || document.activeElement === document.body);
    const hadFocus = !!this.on?.view.hasFocus || lost;
    this.held = false;
    if (this.on && this.on.cell !== cell) this.unmount();
    if (!at || !wrap || !cell) {
      if (hadFocus) this.outer.focus();
      return;
    }
    const { from, to } = at.table.cells[at.i];
    const text = this.outer.state.sliceDoc(from, to);
    const main = this.outer.state.selection.main;
    const selection = EditorSelection.single(main.anchor - from, main.head - from);
    if (!this.on) {
      this.on = this.mount(wrap, cell, text, selection, from);
      if (hadFocus || this.outer.hasFocus) this.on.view.focus();
      this.spelling(from, to);
      return;
    }
    this.on.from = from;
    const inner = this.on.view;
    const was = docTextOf(inner.state.doc);
    if (was !== text) {
      let a = 0;
      while (a < was.length && a < text.length && was[a] === text[a]) a++;
      let b = 0;
      while (b < was.length - a && b < text.length - a && was[was.length - 1 - b] === text[text.length - 1 - b]) b++;
      inner.dispatch({
        changes: { from: a, to: was.length - b, insert: text.slice(a, text.length - b) },
        selection,
        annotations: fromDocument.of(true),
      });
    } else if (!inner.state.selection.main.eq(selection.main)) {
      inner.dispatch({ selection, annotations: fromDocument.of(true) });
    }
    this.spelling(from, to);
  }

  /** The cell's squiggles are the document's: checked once, drawn in both. */
  private spelling(from: number, to: number) {
    const inner = this.on!.view;
    const want = cellMisspellings(this.outer.state.field(spell.misspellings, false) ?? [], from, to);
    const have = inner.state.field(spell.misspellings);
    const same = want.length === have.length && want.every((m, i) => m.start === have[i].start && m.len === have[i].len);
    if (!same) inner.dispatch({ effects: spell.setMisspellings.of(want), annotations: fromDocument.of(true) });
  }

  /** A right-click on a squiggle in the cell: the menu, on the document's word. */
  private suggest(e: MouseEvent, inner: EditorView): boolean {
    if (!settings.spellcheck || !this.on) return false;
    const pos = inner.posAtCoords({ x: e.clientX, y: e.clientY });
    const m = pos == null ? null : spell.misspellingUnder(inner, pos);
    if (!m) return false;
    e.preventDefault();
    const found = { ...m, start: this.on.from + m.start };
    voidAction("general", () => openSpellMenu(found, e.clientX, e.clientY));
    return true;
  }

  /** The document's focus came back while a cell is being edited. */
  refocus() {
    const inner = this.on?.view;
    if (!inner) return;
    inner.focus();
    // Focusing puts the browser's caret at the start of the cell, and CodeMirror
    // then reads that as a move made there: put the cell's selection back first.
    const { anchor, head } = inner.state.selection.main;
    const a = inner.domAtPos(anchor);
    const h = inner.domAtPos(head);
    document.getSelection()?.setBaseAndExtent(a.node, a.offset, h.node, h.offset);
  }

  private mount(wrap: HTMLElement, cell: HTMLElement, doc: string, selection: EditorSelection, from: number): Mounted {
    const rtl = getComputedStyle(cell).direction === "rtl";
    cell.textContent = "";
    const host = cell.appendChild(document.createElement("div"));
    host.className = "pm-cell-editor";
    const view = new EditorView({
      parent: host,
      state: EditorState.create({
        doc,
        selection,
        extensions: [
          Prec.highest(keymap.of(this.keys())),
          proseMode,
          proseReveal,
          writerAtomic,
          writerInput,
          cellWords.of(true),
          spell.misspellings,
          spell.spellDecorations,
          spell.spellTooltip(spellTip),
          EditorView.domEventHandlers({ contextmenu: (e, v) => this.suggest(e, v) }),
          keymap.of([
            ...standardKeymap,
            // Everything else is the app's: undo, bold, save, the menus' keys.
            {
              any: (_, e) =>
                (e.ctrlKey || e.metaKey || e.altKey || e.key === "Escape" || /^F\d+$/u.test(e.key)) &&
                runScopeHandlers(this.outer, e, "editor"),
            },
          ]),
          EditorView.lineWrapping,
          EditorView.perLineTextDirection.of(true),
          EditorView.contentAttributes.of({ dir: rtl ? "rtl" : "ltr" }),
          EditorState.readOnly.of(this.outer.state.readOnly),
          EditorView.updateListener.of((u) => this.write(u)),
        ],
      }),
    });
    return { view, cell, wrap, from };
  }

  private unmount() {
    const was = this.on!;
    this.on = null;
    was.view.destroy();
    if (was.wrap.isConnected) restoreCell(was.wrap, was.cell);
  }

  /** What was done in the cell, done to the document. */
  private write(u: ViewUpdate) {
    const on = this.on;
    if (!on || on.view !== u.view || u.transactions.some((tr) => tr.annotation(fromDocument))) return;
    if (!u.docChanged && !u.selectionSet) return;
    const changes: { from: number; to: number; insert: string }[] = [];
    u.changes.iterChanges((a, b, _c, _d, insert) => changes.push({ from: on.from + a, to: on.from + b, insert: insert.toString() }));
    const main = u.state.selection.main;
    this.writing = true;
    try {
      this.outer.dispatch({
        changes,
        selection: EditorSelection.single(on.from + main.anchor, on.from + main.head),
        // A selection move carries no user event: the document's caret filter
        // must leave the caret where the cell put it.
        ...(u.docChanged ? forwarded(u.transactions) : {}),
      });
    } finally {
      this.writing = false;
    }
    // The grid was drawn afresh under the editor: find the cell again.
    if (!on.cell.isConnected) queueMicrotask(() => this.sync());
  }

  // ------------------------------------------------------------ the cell's own keys

  /** Select all of cell `j`, as Tab does, or stand at one end of it. */
  private go(table: DrawnTable, j: number, caret: "all" | "start" | "end"): true {
    const { from, to } = table.cells[j];
    const at = caret === "start" ? from : to;
    this.outer.dispatch({ selection: caret === "all" ? { anchor: from, head: to } : { anchor: at } });
    this.refocus();
    return true;
  }

  /** To one end of the document, out of whatever table this is. */
  private toEnd(anchor: number): true {
    this.outer.focus();
    this.outer.dispatch({ selection: { anchor }, scrollIntoView: true, userEvent: "select" });
    return true;
  }

  /** Out of the table, to the text before or after it. */
  private leave(table: DrawnTable, forward: boolean): true {
    const end = this.outer.state.doc.length;
    const anchor = forward ? Math.min(table.to + 1, end) : Math.max(table.from - 1, 0);
    this.outer.focus();
    this.outer.dispatch({ selection: { anchor }, scrollIntoView: true, userEvent: "select" });
    return true;
  }

  private tab(by: 1 | -1): boolean {
    const at = this.where();
    if (!at) return false;
    const j = nextCell(at.table, at.i, by);
    if (j >= 0) return this.go(at.table, j, "all");
    const row = by > 0 && !this.outer.state.readOnly ? newRow(this.outer.state, at.table) : null;
    if (row) {
      this.outer.dispatch(row);
      this.refocus();
    }
    return true;
  }

  /** A left or right arrow with nowhere to go in this cell goes to the next one. */
  private sideways(inner: EditorView, toRight: boolean): boolean {
    const main = inner.state.selection.main;
    const at = this.where();
    if (!at || !main.empty) return false;
    const forward = toRight !== (inner.textDirectionAt(main.head) === Direction.RTL);
    const to = step(inner.state, main.head, forward, (p) => inner.moveByChar(EditorSelection.cursor(p), forward).head);
    if (to !== main.head) return false;
    const j = nextCell(at.table, at.i, forward ? 1 : -1);
    return j >= 0 ? this.go(at.table, j, forward ? "start" : "end") : this.leave(at.table, forward);
  }

  /** An up or down arrow on the cell's first or last line goes to the next row. */
  private upDown(inner: EditorView, down: boolean): boolean {
    const main = inner.state.selection.main;
    const at = this.where();
    if (!at || !main.empty) return false;
    const moved = inner.moveVertically(main, down);
    const here = inner.coordsAtPos(main.head);
    const there = inner.coordsAtPos(moved.head);
    if (here && there && Math.abs(there.top - here.top) > 2) return false;
    const j = cellAcross(at.table, at.i, down ? 1 : -1);
    return j >= 0 ? this.go(at.table, j, down ? "start" : "end") : this.leave(at.table, down);
  }

  private keys() {
    // A paragraph break would end the cell's line in the source and on the page
    // alike; inside a cell Enter is a line break, as the document's own Enter is.
    const broken = (inner: EditorView) => {
      const spec = writerEdit(inner.state, { type: "lineBreak" });
      if (spec) inner.dispatch(spec);
      return true;
    };
    return [
      // The document's ends, not the cell's: standard keys would stop at the cell.
      { key: "Mod-Home", run: () => this.toEnd(0) },
      { key: "Mod-End", run: () => this.toEnd(this.outer.state.doc.length) },
      { key: "Tab", run: () => this.tab(1) },
      { key: "Shift-Tab", run: () => this.tab(-1) },
      { key: "Enter", run: broken, shift: broken },
      { key: "ArrowLeft", run: (v: EditorView) => this.sideways(v, false) },
      { key: "ArrowRight", run: (v: EditorView) => this.sideways(v, true) },
      { key: "ArrowUp", run: (v: EditorView) => this.upDown(v, false) },
      { key: "ArrowDown", run: (v: EditorView) => this.upDown(v, true) },
    ];
  }
}

const plugin = ViewPlugin.fromClass(CellEditor);

/** The writer's cell editing: installed beside `proseMode`. */
export const tableCells: Extension = [
  cellEditing.of(true),
  plugin,
  // After the DOM is drawn, which is when the cell to edit exists.
  EditorView.updateListener.of((u) => {
    const cells = u.view.plugin(plugin);
    if (!cells) return;
    cells.sync();
  }),
];
