// Selecting whole cells of a drawn table, as in a word processor (#212).
//
// Dragging from one cell into another, or Shift+clicking another, selects the
// rectangle of cells between them. While cells are selected Delete empties
// them, Copy and Cut give their words as a table, and typing goes into the
// first. The document's selection rests at the start of that first cell.

import { Prec, StateEffect, StateField } from "@codemirror/state";
import type { EditorState, Extension } from "@codemirror/state";
import { EditorView, keymap, ViewPlugin } from "@codemirror/view";
import type { ViewUpdate } from "@codemirror/view";
import { drawnTableAt } from "./ksav-lang";
import type { DrawnTable } from "./ksav-lang";
import { wordsBetween } from "./boxsearch";
import { literal } from "./writerinput";

/** The selected cells of the table that starts at `table`, by row. */
interface Cells {
  table: number;
  rows: number[][];
}

const setCells = StateEffect.define<Cells | null>();

export const selectedCells = StateField.define<Cells | null>({
  create: () => null,
  update(was, tr) {
    for (const e of tr.effects) if (e.is(setCells)) return e.value;
    return tr.docChanged || tr.selection ? null : was;
  },
});

/** Where each cell stands in the grid. */
export function gridOf(table: DrawnTable): { row: number; col: number; span: number }[] {
  let row = 0;
  let col = 0;
  return table.cells.map((c) => {
    const at = { row, col, span: c.span };
    col += c.span;
    if (col >= table.cols) {
      row++;
      col = 0;
    }
    return at;
  });
}

/** The cells of the rectangle that has cells `a` and `b` at its corners, by row. */
export function rectangle(table: DrawnTable, a: number, b: number): number[][] {
  const grid = gridOf(table);
  const [top, bottom] = [grid[a].row, grid[b].row].sort((x, y) => x - y);
  const left = Math.min(grid[a].col, grid[b].col);
  const right = Math.max(grid[a].col + grid[a].span, grid[b].col + grid[b].span);
  const rows: number[][] = [];
  grid.forEach((c, i) => {
    if (c.row < top || c.row > bottom || c.col >= right || c.col + c.span <= left) return;
    (rows[c.row - top] ??= []).push(i);
  });
  return rows.filter(Boolean);
}

/** Select the rectangle from cell `a` to cell `b` of the table at `from`. */
export function selectCells(state: EditorState, from: number, a: number, b: number) {
  const table = drawnTableAt(state, from);
  if (!table?.cells[a] || !table.cells[b]) return null;
  const rows = rectangle(table, a, b);
  return { selection: { anchor: table.cells[rows[0][0]].from }, effects: setCells.of({ table: table.from, rows }) };
}

/** The words of the selected cells, tabs between cells and a line to a row. */
function copied(state: EditorState): { plain: string; html: string } | null {
  const sel = state.field(selectedCells, false);
  const table = sel && drawnTableAt(state, sel.table);
  if (!sel || !table) return null;
  const words = sel.rows.map((r) => r.map((i) => wordsBetween(state, table.cells[i].from, table.cells[i].to)));
  const safe = (s: string) => s.replace(/&/gu, "&amp;").replace(/</gu, "&lt;").replace(/>/gu, "&gt;");
  return {
    plain: words.map((r) => r.join("\t")).join("\n"),
    html: `<table>${words.map((r) => `<tr>${r.map((w) => `<td>${safe(w)}</td>`).join("")}</tr>`).join("")}</table>`,
  };
}

/** Empty the selected cells; they stay selected. */
export function emptied(state: EditorState) {
  const sel = state.field(selectedCells, false);
  const table = sel && drawnTableAt(state, sel.table);
  if (!sel || !table || state.readOnly) return null;
  const changes = sel.rows.flat().flatMap((i) => (table.cells[i].editable ? [{ from: table.cells[i].from, to: table.cells[i].to }] : []));
  return {
    changes,
    selection: { anchor: table.cells[sel.rows[0][0]].from },
    effects: setCells.of(sel),
    userEvent: "delete",
  };
}

function empty(view: EditorView): boolean {
  if (!view.state.field(selectedCells, false)) return false;
  const spec = emptied(view.state);
  // The writer's caret filter is for text; these are cell words, named exactly.
  if (spec) view.dispatch({ ...spec, filter: false });
  return true;
}

function toClipboard(e: ClipboardEvent, view: EditorView, cut: boolean): boolean {
  const made = copied(view.state);
  if (!made || !e.clipboardData) return false;
  e.preventDefault();
  e.clipboardData.clearData();
  e.clipboardData.setData("text/plain", made.plain);
  e.clipboardData.setData("text/html", made.html);
  if (cut) empty(view);
  return true;
}

const cellsOf = (wrap: Element) => [...wrap.querySelectorAll(":scope > table > tbody > tr > *")];

/** The mouse: a drag from cell to cell, or a Shift+click. */
const dragging = ViewPlugin.fromClass(
  class {
    private drag: { wrap: HTMLElement; from: number; a: number; b: number } | null = null;

    constructor(readonly view: EditorView) {
      view.dom.addEventListener("mousedown", this.down, true);
    }

    destroy() {
      this.view.dom.removeEventListener("mousedown", this.down, true);
      this.up();
    }

    private down = (e: MouseEvent) => {
      const cell = (e.target as Element).closest("th, td");
      const wrap = cell?.closest<HTMLElement>(".pm-table-wrap");
      if (e.button !== 0 || !cell || !wrap) return;
      const from = this.view.posAtDOM(wrap);
      const a = cellsOf(wrap).indexOf(cell);
      if (a < 0) return;
      if (e.shiftKey) {
        const table = drawnTableAt(this.view.state, from);
        const head = this.view.state.selection.main.head;
        const was = table?.cells.findIndex((c) => c.from <= head && head <= c.to) ?? -1;
        if (was >= 0 && was !== a) {
          e.preventDefault();
          e.stopPropagation();
          this.select(from, was, a);
          return;
        }
      }
      this.drag = { wrap, from, a, b: -1 };
      document.addEventListener("mousemove", this.move, true);
      document.addEventListener("mouseup", this.up, true);
    };

    private move = (e: MouseEvent) => {
      const drag = this.drag;
      if (!drag || !(e.buttons & 1)) return this.up();
      const cell = document.elementFromPoint(e.clientX, e.clientY)?.closest("th, td");
      if (!cell || cell.closest(".pm-table-wrap") !== drag.wrap) return;
      const b = cellsOf(drag.wrap).indexOf(cell);
      // Within the cell it began in, a drag is the words' own.
      if (b < 0 || (drag.b < 0 && b === drag.a)) return;
      e.preventDefault();
      e.stopPropagation();
      if (b === drag.b) return;
      drag.b = b;
      // The browser is still dragging a text selection of its own.
      this.view.dom.classList.add("pm-selecting-cells");
      this.select(drag.from, drag.a, b);
    };

    private up = () => {
      this.drag = null;
      this.view.dom.classList.remove("pm-selecting-cells");
      document.removeEventListener("mousemove", this.move, true);
      document.removeEventListener("mouseup", this.up, true);
    };

    private select(from: number, a: number, b: number) {
      const spec = selectCells(this.view.state, from, a, b);
      if (!spec) return;
      this.view.focus();
      this.view.dispatch(spec);
    }

    update(u: ViewUpdate) {
      const sel = u.state.field(selectedCells);
      if (sel === u.startState.field(selectedCells, false) && !u.docChanged) return;
      u.view.requestMeasure({
        read: (view) =>
          [...view.contentDOM.querySelectorAll<HTMLElement>(".pm-table-wrap")].map((wrap) => ({
            cells: cellsOf(wrap),
            on: sel && view.posAtDOM(wrap) === sel.table ? sel.rows.flat() : [],
          })),
        write: (tables) =>
          tables.forEach((t) => t.cells.forEach((c, i) => c.classList.toggle("pm-cell-selected", t.on.includes(i)))),
      });
    }
  },
);

export const cellSelection: Extension = [
  selectedCells,
  dragging,
  Prec.highest(
    EditorView.domEventHandlers({
      copy: (e, view) => toClipboard(e, view, false),
      cut: (e, view) => toClipboard(e, view, true),
    }),
  ),
  Prec.highest(
    keymap.of([
      { key: "Backspace", run: empty },
      { key: "Delete", run: empty },
    ]),
  ),
  Prec.highest(
    EditorView.inputHandler.of((view, _from, _to, text) => {
      const sel = view.state.field(selectedCells, false);
      const table = sel && drawnTableAt(view.state, sel.table);
      const cell = table?.cells[sel!.rows[0][0]];
      if (!cell || view.state.readOnly || view.composing || !text) return false;
      const lit = literal(text, view.state.sliceDoc(0, cell.from + 1), cell.from);
      view.dispatch({
        changes: { from: cell.from, to: cell.to, insert: lit },
        selection: { anchor: cell.from + lit.length },
        userEvent: "input.type",
        filter: false,
      });
      return true;
    }),
  ),
];
