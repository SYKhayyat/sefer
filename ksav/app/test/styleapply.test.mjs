// The decisions behind the font and size boxes at a bare caret.
//
// The boxes used to insert an empty command wherever the caret was. The rule
// now is: touching a word means the whole word; touching no word leaves the
// empty command for the next keystroke, and `styleapply` removes it if the
// writer walks away.

import { EditorState } from "@codemirror/state";
import { check } from "./harness.mjs";
import { scanDoc } from "../.tmp-test/spans.mjs";
import { wrappersIn } from "../.tmp-test/pressed.mjs";
import {
  fontValueAt,
  pendingEmptyStyle,
  rememberInsertedEmptyStyle,
  sizeValueAt,
  styleWordAt,
  wordAt,
} from "../.tmp-test/styleapply.mjs";

function scanOf(text) {
  return scanDoc(EditorState.create({ doc: text }).doc);
}

function wrappersAt(marked) {
  const text = marked.replace("|", "");
  return wrappersIn(scanOf(text), marked.indexOf("|"));
}

export async function run() {
  // ---------------------------------------------------------------- the word at the caret
  check("inside a word: the whole word", wordAt("שלום עולם", 2), { from: 0, to: 4 });
  check("at the start edge: the word after it", wordAt("שלום עולם", 0), { from: 0, to: 4 });
  check("at the end edge: the word before it", wordAt("שלום עולם", 4), { from: 0, to: 4 });
  check("the next word's start edge", wordAt("שלום עולם", 5), { from: 5, to: 9 });
  check("the next word's end edge", wordAt("שלום עולם", 9), { from: 5, to: 9 });
  check("between two spaces: no word", wordAt("שלום  עולם", 5), null);
  check("on an empty line: no word", wordAt("\n\n", 1), null);
  check("before punctuation: the word before it", wordAt("שלום, עולם", 4), { from: 0, to: 4 });
  check("after punctuation: no word", wordAt("שלום, עולם", 5), null);
  check("a hyphen joins the word as the scanner reads it", wordAt("על-פי", 4), { from: 0, to: 5 });
  check("combining marks stay in the word", wordAt("שָׁלוֹם", 2), { from: 0, to: 7 });

  // ---------------------------------------------------------------- never inside markup
  const command = "#גודל_גופן(16pt)[שלום]";
  check("a caret in the command's name is not a word", styleWordAt(scanOf(command), 3), null);
  check("nor is one in its argument list", styleWordAt(scanOf(command), 14), null);
  const body = command.indexOf("שלום") + 2;
  check("the body is prose again", styleWordAt(scanOf(command), body), {
    from: command.indexOf("שלום"),
    to: command.indexOf("שלום") + 4,
  });
  check("a comment is not a word to wrap", styleWordAt(scanOf("// שלום"), 5), null);
  check("a raw block is not a word to wrap", styleWordAt(scanOf("`שלום`"), 3), null);

  // ---------------------------------------------------------------- the value in force
  check("font in force, Hebrew spelling", fontValueAt(wrappersAt('#גופן_שונה("David Libre")[א|]')), "David Libre");
  check("font in force, English spelling", fontValueAt(wrappersAt('#usefont("David Libre")[א|]')), "David Libre");
  check("innermost font wins", fontValueAt(wrappersAt('#גופן_שונה("א")[#גופן_שונה("ב")[|]]')), "ב");
  check("no font wrapper: the document's own", fontValueAt(wrappersAt("[א|]")), "");
  check("size in force", sizeValueAt(wrappersAt("#גודל_גופן(16pt)[א|]")), 16);
  check("size in force, English spelling", sizeValueAt(wrappersAt("#fsize(10.5pt)[א|]")), 10.5);
  check("innermost size wins", sizeValueAt(wrappersAt("#גודל_גופן(12pt)[#גודל_גופן(24pt)[|]]")), 24);
  check("no size wrapper: nothing", sizeValueAt(wrappersAt("[א|]")), null);

  // ---------------------------------------------------------------- the abandoned empty command
  const empty = "#גודל_גופן(16pt)[]";
  const viewAt = (doc, head) => ({ state: EditorState.create({ doc, selection: { anchor: head } }) });
  const inside = viewAt(empty, empty.indexOf("[") + 1);
  rememberInsertedEmptyStyle(inside, 0, 0);
  check("an empty command with the caret in its body is remembered", pendingEmptyStyle(inside), {
    from: 0,
    to: empty.length,
    text: empty,
  });

  const away = viewAt(empty, empty.length);
  rememberInsertedEmptyStyle(away, 0, 0);
  check("…but not one the writer has already left", pendingEmptyStyle(away), null);

  const filled = viewAt("#גודל_גופן(16pt)[שלום]", 2);
  rememberInsertedEmptyStyle(filled, 0, 0);
  check("…nor one that is no longer empty", pendingEmptyStyle(filled), null);
}
