// The writer's one input layer: where the caret stands (#145, #148), literal
// text (#162), and Enter (#161).

import { check } from "./harness.mjs";
import { aboveTheCall, composed, composedText, listStart, literal, place, step, copyText, proseMode, softBreaks, writerEdit, writerFilter } from "../.tmp-test/writerinput.mjs";
import { scan } from "../.tmp-test/spans.mjs";
import { forwardedEdit } from "../.tmp-test/ksav-lang.mjs";
import { EditorState } from "@codemirror/state";

const make = (marked) => {
  const pos = marked.indexOf("|");
  const doc = marked.slice(0, pos) + marked.slice(pos + 1);
  return EditorState.create({ doc, selection: { anchor: pos }, extensions: [proseMode, writerFilter] });
};
const show = (state) => {
  const d = state.doc.toString();
  const h = state.selection.main.head;
  return d.slice(0, h) + "|" + d.slice(h);
};
const after = (marked, intent) => {
  const state = make(marked);
  return show(state.update(writerEdit(state, intent) ?? {}).state);
};
const moved = (marked) => {
  const state = make(marked);
  const d = state.doc.toString();
  const h = place(state, state.selection.main.head);
  return d.slice(0, h) + "|" + d.slice(h);
};

export async function run() {
  check("after a list item's comma, the caret goes back inside it", moved("#ממוספרת(\n  פריט[משנה ב],|\n)\n"), "#ממוספרת(\n  פריט[משנה ב|],\n)\n");
  check("the end of bold text is inside it", moved("אמר #הדגשה[כך]| ועוד\n"), "אמר #הדגשה[כך|] ועוד\n");
  check("the start of a line takes the formatting after it", moved("|#הדגשה[כך] ועוד\n"), "#הדגשה[|כך] ועוד\n");
  check("a separating line is not a place", moved("אלף\n|\nבית"), "אלף\n\n|בית");

  const list = "טקסט\n\n#רשימה(\n  פריט[א],\n)\n";
  const open = list.indexOf("(") + 1;
  check("the empty line above a list is above the call", aboveTheCall(list, open), list.indexOf("#"));
  check("a call with its text on the same line is left alone", aboveTheCall("#מודגש(\nטקסט", 7), null);

  for (const userEvent of ["input.paste", "input.drop"]) {
    const state = make("#רשימה(\n  פריט[א],|\n)\n");
    const pos = state.selection.main.head;
    const tr = state.update({ changes: { from: pos, insert: "ב" }, selection: { anchor: pos + 1 }, userEvent });
    check(`${userEvent} past the item lands inside it`, show(tr.state), "#רשימה(\n  פריט[אב|],\n)\n");
  }

  // A paste forwarded from the notes box names a place inside the note, which
  // the writer view draws as a marker. Moving it would put the text outside.
  {
    const state = make("א #הערה[שורה |שנייה] ב");
    const at = state.selection.main.head;
    const tr = state.update({ changes: { from: at, insert: "ג" }, annotations: forwardedEdit.of(true), userEvent: "input.paste" });
    check("a forwarded paste stays inside its note", tr.state.doc.toString(), "א #הערה[שורה גשנייה] ב");
  }

  check("brackets and hashes are text", literal("] # [", "", 0), "\\] \\# \\[");
  check("a dash opening a line is text", literal("- a-b", "", 0), "\\- a-b");
  check("a number and dot opening a line are text", literal("1. ", "", 0), "1\\. ");
  check("a second slash opens no comment", literal("http://x", "", 0), "http:/\\/x");
  check("a parenthesis after a call is not its argument", literal("(", "#הדגשה[א]", 9), "\\(");
  check("pasted lines are paragraphs", literal("a\r\nb\n\nc", "", 0), "a\n\nb\n\nc");
  check("typing a bracket writes it escaped", after("א |", { type: "type", text: "]" }), "א \\]|");
  check("typing on a line under prose starts a paragraph", after("אלף\n|", { type: "type", text: "ב" }), "אלף\n\nב|");

  check("Enter starts a paragraph", after("אלף|", { type: "enter" }), "אלף\n\n|");
  check("and splits one", after("אל|ף", { type: "enter" }), "אל\n\n|ף");
  check("at the end of bold it leaves the bold", after("#הדגשה[אלף|]", { type: "enter" }), "#הדגשה[אלף]\n\n|");
  check("inside bold it splits the bold", after("#הדגשה[אל|ף]", { type: "enter" }), "#הדגשה[אל]\n\n#הדגשה[|ף]");
  check("on an empty paragraph it does nothing", after("אלף\n\n|", { type: "enter" }), "אלף\n\n|");
  check("in a list it splits the item", after("#רשימה(\n  פריט[א|ב],\n)", { type: "enter" }), "#רשימה(\n  פריט[א],\n  פריט[|ב],\n)");
  check("on an empty item it ends the list", after("#רשימה(\n  פריט[א],\n  פריט[|],\n)", { type: "enter" }), "#רשימה(\n  פריט[א],\n)\n\n|");
  {
    // The note is open only where the writer has just typed; elsewhere it is a chip.
    const start = make("#רשימה(\n  פריט[#הערה[|ב]],\n)");
    const at = start.selection.main.head;
    const open = start.update({ changes: { from: at, insert: "א" }, selection: { anchor: at + 1 }, userEvent: "input.type" }).state;
    check(
      "Enter in a note in an item does not split the list",
      show(open.update(writerEdit(open, { type: "enter" })).state),
      "#רשימה(\n  פריט[#הערה[א\n\n|ב]],\n)",
    );
  }
  check("Shift+Enter is a line break the page has",after("אלף|", { type: "lineBreak" }), "אלף\\\n|");

  const bold = { type: "toggle", name: "הדגשה" };
  check("bold on", after("א |", bold), "א #הדגשה[|]");
  check("the second press leaves the bold", after("#הדגשה[אלף|]", bold), "#הדגשה[אלף]|");
  check("and a third goes back in", after("#הדגשה[אלף]|", bold), "#הדגשה[אלף|]");
  check("in the middle it splits", after("#הדגשה[אל|ף]", bold), "#הדגשה[אל]|#הדגשה[ף]");
  const selected = (doc, from, to, intent = bold) => {
    const state = EditorState.create({ doc, selection: { anchor: from, head: to }, extensions: [proseMode] });
    return state.update(writerEdit(state, intent)).state.doc.toString();
  };
  check("a selection is made bold", selected("אלף בית", 0, 3), "#הדגשה[אלף] בית");
  check("and bold again is made plain", selected("#הדגשה[אלף] בית", 7, 10), "אלף בית");
  check("part of a bold run is made plain", selected("#הדגשה[אבג]", 8, 9), "#הדגשה[א]ב#הדגשה[ג]");

  const back = { type: "backspace" };
  const del = { type: "delete" };
  check("Backspace after bold takes a letter, not the bold", after("#הדגשה[אלף]|", back), "#הדגשה[אל|]");
  check("Delete before bold takes its first letter", after("א|#הדגשה[בג]", del), "א#הדגשה[|ג]");
  check("the last letter takes the empty formatting with it", after("א #הדגשה[ב|]", back), "א |");
  check("an escaped character goes whole", after("א\\]|", back), "א|");
  check("Backspace joins two paragraphs", after("אלף\n\n|בית", back), "אלף|בית");
  const unbulleted = after("#רשימה(\n  פריט[א],\n  פריט[|ב],\n)", back);
  check("at an item's start only the bullet goes", unbulleted, "#רשימה(\n  פריט[א],\n)\n\n|ב");
  check("and the next Backspace joins the line above", after(unbulleted, back), "#רשימה(\n  פריט[א|ב],\n)\n");
  check("a middle item leaves a list on each side", after("#רשימה(\n  פריט[א],\n  פריט[|ב],\n  פריט[ג],\n)", back), "#רשימה(\n  פריט[א],\n)\n\n|ב\n\n#רשימה(\n  פריט[ג],\n)");
  check("a selection across bold keeps it whole", selected("אב #הדגשה[גד] הו", 1, 11, back), "א#הדגשה[ד] הו");

  // Every press moves on the screen: across a bold word, one letter a press.
  const walk = make("|א #הדגשה[ב] ג");
  const seen = [];
  for (let at = 0, i = 0; i < 4; i++) seen.push((at = step(walk, at, true)));
  check("right arrow never stops twice at one place", seen.join(), "1,2,10,12");

  const listed = (marked) => {
    const state = make(marked);
    const made = listStart(state);
    return made ? show(state.update(made).state) : null;
  };
  check("a dash and a space start a list", listed("\\- |"), "#bullets(\n  item[|],\n)");
  check("in Hebrew, in Hebrew", listed("אלף\n\n1\\. |"), "אלף\n\n#ממוספרת(\n  פריט[|],\n)");
  check("only at the start of a line", listed("אלף \\- |"), null);

  // A composition writes raw characters; its end makes them literal.
  const compose = (marked, ...words) => {
    let state = make(marked);
    state = EditorState.create({ doc: state.doc, selection: state.selection, extensions: [proseMode, writerFilter, composedText] });
    let from = state.selection.main.head;
    let to = from;
    for (const w of words) {
      // Each update carries the whole word so far.
      state = state.update({ changes: { from, to, insert: w }, selection: { anchor: from + w.length }, userEvent: "input.type.compose" }).state;
      to = from + w.length;
    }
    return show(state.update(composed(state) ?? {}).state);
  };
  check("composed markup is made literal", compose("א |", "#", "#ב"), "א \\#ב|");
  check("composed words are left alone", compose("א |", "ב", "בג"), "א בג|");
  check("composed on a line under prose, a paragraph", compose("אלף\n|", "ב"), "אלף\n\nב|");

  // A single newline the page prints as a space is drawn as one.
  const soft = (doc) => softBreaks(scan(doc)).map((r) => r.from).join();
  check("two lines of prose are one", soft("אלף\nבית"), "3");
  check("with the second one's indentation", JSON.stringify(softBreaks(scan("a\n  b"))), JSON.stringify([{ from: 1, to: 4 }]));
  check("beside formatting too", soft("#הדגשה[א]\n#נטוי[ב]"), "9");
  check("a paragraph break stays", soft("a\n\nb"), "");
  check("a line break stays", soft("a\\\nb"), "");
  check("a heading stays", soft("= a\nb\n= c"), "");
  check("a list's lines stay", soft("a\n#רשימה(\n  פריט[א],\n)\nb"), "");
  check("a code block's lines stay", soft("```\na\nb\n```"), "");
  check("Enter at a drawn space splits there", after("אלף|\nבית", { type: "enter" }), "אלף\n\n|בית");
  check("and after it", after("אלף\n|בית", { type: "enter" }), "אלף\n\n|בית");
  check("Shift+Enter there is one line break", after("אלף|\nבית", { type: "lineBreak" }), "אלף\\\n|בית");
  const split = after("#רשימה(\n  פריט[א],\n  פריט[|ב],\n  פריט[ג],\n)", back);
  check("joining again makes one list", after(split, back), "#רשימה(\n  פריט[א|ב],\n  פריט[ג],\n)");
  // Cut, copy and drag over hidden markup leave the source whole.
  {
    const doc = "אב #הדגשה[גד] הו";
    const pick = (from, to, d = doc) => EditorState.create({ doc: d, selection: { anchor: from, head: to }, extensions: [proseMode, writerFilter] });
    const cut = (from, to, d = doc) => {
      const state = pick(from, to, d);
      return state.update({ changes: { from, to }, userEvent: "delete.cut" }).state.doc.toString();
    };
    check("a cut into bold keeps the bold closed", cut(1, 11), "א#הדגשה[ד] הו");
    check("a cut out of bold keeps it closed", cut(11, 15), "אב #הדגשה[ג]ו");
    check("cutting a bold word's letters takes the empty bold", cut(10, 12), "אב  הו");
    const moving = pick(1, 11);
    const dropped = moving.update({ changes: [{ from: 1, to: 11 }, { from: 16, insert: "ז" }], userEvent: "move.drop" }).state.doc.toString();
    check("a drag into another place keeps the source whole", dropped, "א#הדגשה[ד] הוז");
    const copy = (from, to, d = doc) => copyText(pick(from, to, d), d.slice(from, to));
    check("copy ending inside bold closes it", copy(1, 11), "ב #הדגשה[ג]");
    check("copy starting inside bold opens it", copy(11, 15), "#הדגשה[ד] ה");
    check("copy inside one run is unchanged", copy(10, 11), "ג");
    const list = "#רשימה(\n  פריט[אב],\n  פריט[גד],\n)";
    const at = list.indexOf("אב") + 1;
    check("copy across items is a list", copy(at, list.indexOf("גד") + 1, list), "#רשימה(פריט[ב],\n  פריט[ג])");
    const cutAt = pick(1, 11).update({ changes: { from: 1, to: 11 }, userEvent: "delete.cut" }).state;
    check("and leaves a plain caret where Delete would", show(cutAt) + cutAt.selection.main.empty, "א#הדגשה[|ד] הוtrue");
    const drag = dropped && moving.update({ changes: [{ from: 1, to: 11 }, { from: 16, insert: "ז" }], selection: { anchor: 6, head: 7 }, userEvent: "move.drop" }).state;
    check("the dropped text stays selected", drag.sliceDoc(drag.selection.main.from, drag.selection.main.to), "ז");
  }

  // Word and line deletes from CodeMirror's own commands name raw spans.
  {
    const raw = (marked, from, to, userEvent = "delete.backward") => {
      const state = make(marked);
      return state.update({ changes: { from, to }, userEvent }).state.doc.toString();
    };
    check("a word delete cannot take a closing bracket", raw("#הדגשה[אב]|", 9, 10), "#הדגשה[אב]");
    check("nor part of an opening", raw("א |#הדגשה[בג]", 2, 3, "delete.forward"), "א #הדגשה[בג]");
    check("a line delete keeps a call that goes on below", raw("#הדגשה[אב\nגד]| ה", 0, 10, "delete.line"), "#הדגשה[גד] ה");
    check("the writer's own unbulleting is left as it is", after("#רשימה(\n  פריט[א],\n  פריט[|ב],\n)", back), "#רשימה(\n  פריט[א],\n)\n\n|ב");
  }

  // Joining lines never puts words, or a closing bracket, into a comment.
  check("words joining a heading keep their comment outside it", after("#כותרת[אלף]\n\n|בית // x\nגד", back), "#כותרת[אלף|בית // x\n]\nגד");
  check("a heading joining a heading gives it its words", after("#כותרת[אלף]\n\n#כותרת[|בית]", back), "#כותרת[אלף|בית]");
  check("Backspace does not join a paragraph into a comment", after("אלף // x\n\n|בית", back), "אלף // x\n|בית");
  check("nor does Delete", after("אלף // x|\n\nבית", del), "אלף // x|\nבית");

  // Bold over a selection wraps words only, never the source that holds them.
  {
    const whole = (doc) => selected(doc, 0, doc.length);
    check("a comment is not wrapped", selected("א // x\nב", 2, 8), "א // x\n#הדגשה[ב]");
    check("a whole list is bolded item by item", whole("#רשימה(\n  פריט[אב],\n  פריט[גד],\n)"), "#רשימה(\n  פריט[#הדגשה[אב]],\n  פריט[#הדגשה[גד]],\n)");
    check("the comma between items stays a comma", selected("#רשימה(\n  פריט[אב],\n  פריט[גד],\n)", 16, 28), "#רשימה(\n  פריט[א#הדגשה[ב]],\n  פריט[#הדגשה[ג]ד],\n)");
    check("a call over several lines is bolded inside", whole("#מרכז[\nאב\n]"), "#מרכז[\n#הדגשה[אב]\n]");
  }

  // Paste or drop over a selection keeps the formatting that reaches outside it.
  for (const userEvent of ["input.paste", "input.drop"]) {
    const over = (doc, from, to) => {
      const state = EditorState.create({ doc, selection: { anchor: from, head: to }, extensions: [proseMode, writerFilter] });
      return show(state.update({ changes: { from, to, insert: "ז" }, selection: { anchor: from + 1 }, userEvent }).state);
    };
    check(`${userEvent} over the start of bold keeps it closed`, over("אב #הדגשה[גד] הו", 1, 11), "א#הדגשה[ז|ד] הו");
    check(`${userEvent} over the end of bold keeps it closed`, over("אב #הדגשה[גד] הו", 11, 15), "אב #הדגשה[גז|]ו");
    check(`${userEvent} over plain words is as it was`, over("אבג", 1, 2), "אז|ג");
  }

}
