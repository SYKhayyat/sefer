// Editing a table's cells in place (#209): when the grid stays drawn, where the
// caret may be, and what moving between cells does.

import { check, ok, notOk } from "./harness.mjs";
import { cellEditing, cellHolding, drawnTableAt, proseMode } from "../.tmp-test/ksav-lang.mjs";
import { cellAcross, cellMisspellings, forwarded, newRow, nextCell } from "../.tmp-test/tablecell.mjs";
import { cellWords, pasted, writerEdit, writerRules } from "../.tmp-test/writerinput.mjs";
import { EditorState } from "@codemirror/state";

const make = (doc, pos = 0) =>
  EditorState.create({ doc, selection: { anchor: pos }, extensions: [proseMode, cellEditing.of(true), writerRules.of(true)] });
const select = (state, anchor, head = anchor) => state.update({ selection: { anchor, head } }).state;

export async function run() {
  const doc = "פתיחה\n\n#טבלה(עמודות: 2, תא[א], תא[ב], תא[ג], תא[ד])\nסוף";
  const table = doc.indexOf("#טבלה");
  const b = doc.indexOf("[ב]") + 1;
  const drawn = (state) => drawnTableAt(state, table);

  // The grid stays while the caret is in a cell's words.
  {
    const inCell = select(make(doc), b);
    ok("a caret in a cell leaves the table drawn", !!drawn(inCell));
    check("…and names the cell", cellHolding(drawn(inCell), b, b), 1);
    ok("…also at the end of its words", !!drawn(select(inCell, b + 1)));
    ok("a selection inside one cell too", !!drawn(select(inCell, b, b + 1)));
    notOk("one running from a cell to another opens the source", !!drawn(select(inCell, b, b + 8)));
    notOk("the machinery between cells opens the source", !!drawn(select(inCell, table + 3)));
  }

  // The cells are still found after an edit above moves the table.
  {
    const moved = make(doc).update({ changes: { from: 0, insert: "עוד " } }).state;
    const t = drawnTableAt(moved, table + 4);
    check("cell positions follow the table", moved.sliceDoc(t.cells[1].from, t.cells[1].to), "ב");
  }

  // Typing through the document in a cell is literal, and stays in the cell.
  {
    const state = select(make(doc), b + 1);
    const next = state.update(writerEdit(state, { type: "type", text: "]" })).state;
    check("a bracket typed in a cell is a character", next.doc.toString(), doc.replace("[ב]", "[ב\\]]"));
    ok("…and the table is still drawn", !!drawnTableAt(next, table));
  }

  // The cell shows the document's squiggles, at its own offsets.
  {
    const list = [{ start: 2, len: 3, word: "abc" }, { start: 12, len: 4, word: "teh " }, { start: 30, len: 2, word: "xx" }];
    check("only the cell's, shifted", JSON.stringify(cellMisspellings(list, 10, 20)), JSON.stringify([{ start: 2, len: 4, word: "teh " }]));
  }

  // A paste in a cell is a paste to the document too: an undo step of its own.
  {
    const state = make(doc);
    const by = (userEvent) => state.update({ changes: { from: 0, insert: "x" }, userEvent });
    check("a paste keeps its name", forwarded([by("input.paste")]).userEvent, "input.paste");
    check("typing stays typing", forwarded([by("input")]).userEvent, "input.type");
    check("a deletion stays one", forwarded([by("delete.backward")]).userEvent, "delete");
  }

  // A cell holds no paragraphs: pasted lines are line breaks.
  {
    const state = select(make(doc), b + 1);
    const cell = EditorState.create({ doc: "ב", selection: { anchor: 1 }, extensions: [cellWords.of(true)] });
    check("pasted lines in a cell", pasted(cell, "one\r\n\r\n- two\n"), "one\\\n\\- two");
    check("…and paragraphs outside one", pasted(state, "one\ntwo"), "one\n\ntwo");
  }

  // Moving between cells.
  {
    const t = drawn(select(make(doc), b));
    check("Tab goes on", nextCell(t, 1, 1), 2);
    check("Shift+Tab goes back", nextCell(t, 1, -1), 0);
    check("nothing before the first", nextCell(t, 0, -1), -1);
    check("nothing after the last", nextCell(t, 3, 1), -1);
    check("down a column", cellAcross(t, 1, 1), 3);
    check("up a column", cellAcross(t, 2, -1), 0);
    check("no row above the first", cellAcross(t, 1, -1), -1);
  }

  // Tab past the last cell adds a row, written as the table is written.
  for (const [source, row] of [
    [doc, ", תא[], תא[]"],
    ["#טבלה(columns: 2, [a], [b])", ", [], []"],
    ["#טבלה(עמודות: 2)[#תא[א] #תא[ב]]", " #תא[] #תא[]"],
    ["#טבלה(עמודות: 2, כותרת_תא[א], כותרת_תא[ב])", ", תא[], תא[]"],
  ]) {
    const from = source.indexOf("#טבלה");
    const state = make(source, 0);
    const t = drawnTableAt(state, from);
    const last = t.cells[t.cells.length - 1];
    const next = state.update(newRow(state, t)).state;
    check(`a new row after ${source.slice(from)}`, next.doc.toString(), source.slice(0, last.to + 1) + row + source.slice(last.to + 1));
    const grown = drawnTableAt(next, from);
    check("…with the caret in its first cell", cellHolding(grown, next.selection.main.head, next.selection.main.head), t.cells.length);
  }
}
