// Typing just past the hidden end of a list item or a table cell (#145): the
// text goes inside the brackets, not into the call's arguments.

import { check } from "./harness.mjs";
import { backIntoArgument, proseMode, typeInsideArgument } from "../.tmp-test/ksav-lang.mjs";
import { EditorState } from "@codemirror/state";

export async function run() {
  const at = (marked) => {
    const pos = marked.indexOf("|");
    const doc = marked.slice(0, pos) + marked.slice(pos + 1);
    const to = backIntoArgument(doc, pos);
    return to === null ? null : doc.slice(0, to) + "|" + doc.slice(to);
  };

  check("after a list item's comma, the caret goes back inside it", at("#ממוספרת(\n  פריט[משנה #הערה[ב]],|\n)\n"), "#ממוספרת(\n  פריט[משנה #הערה[ב]|],\n)\n");
  check("after a last item with no comma too", at("#רשימה(\n  פריט[אחרון]|\n)\n"), "#רשימה(\n  פריט[אחרון|]\n)\n");
  check("and after a table cell and a space", at("#טבלה(עמודות: 2,\n  תא[אלף], |תא[בית],\n)\n"), "#טבלה(עמודות: 2,\n  תא[אלף|], תא[בית],\n)\n");
  check("after ordinary marked text the caret stays", at("אמר #מודגש[כך],| ועוד\n"), null);
  check("and after a note", at("גוף #הערה[כאן]|\n"), null);

  for (const userEvent of ["input.type", "input.paste", "input.drop"]) {
    const doc = "#רשימה(\n  פריט[א],\n)\n";
    const pos = doc.indexOf("],") + 2;
    const state = EditorState.create({ doc, extensions: [proseMode, typeInsideArgument] });
    const tr = state.update({ changes: { from: pos, insert: "ב" }, selection: { anchor: pos + 1 }, userEvent });
    check(`${userEvent} past the item lands inside it`, tr.state.doc.toString(), "#רשימה(\n  פריט[אב],\n)\n");
    check(`${userEvent} leaves the caret after the text`, tr.state.selection.main.head, doc.indexOf("]") + 1);
  }
}
