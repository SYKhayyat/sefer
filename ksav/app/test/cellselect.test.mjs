// Selecting whole cells of a drawn table (#212).

import { check } from "./harness.mjs";
import { emptied, rectangle, selectCells, selectedCells } from "../.tmp-test/cellselect.mjs";
import { cellEditing, drawnTableAt, proseMode } from "../.tmp-test/ksav-lang.mjs";
import { EditorState } from "@codemirror/state";

export async function run() {
  const doc = "#טבלה(עמודות: 2, תא[a], תא[b], תא[c], תא[d])";
  let state = EditorState.create({ doc, extensions: [cellEditing.of(true), proseMode, selectedCells] });
  const table = drawnTableAt(state, 0);
  check("a column is a column, not the text between", rectangle(table, 0, 2), [[0], [2]]);
  check("two corners make a rectangle", rectangle(table, 3, 0), [[0, 1], [2, 3]]);
  state = state.update(selectCells(state, 0, 1, 3)).state;
  check("the selection is kept", state.field(selectedCells).rows, [[1], [3]]);
  check("Delete empties the cells and no others", state.update(emptied(state)).state.doc.toString(), "#טבלה(עמודות: 2, תא[a], תא[], תא[c], תא[])");
  check("moving the caret lets the cells go", state.update({ selection: { anchor: 0 } }).state.field(selectedCells), null);
}
