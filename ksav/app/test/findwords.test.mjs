// Find and replace in the writing view work on the words shown (#233).

import { check, ok } from "./harness.mjs";
import { boxReplacePlan, matchesInRanges, shownWords } from "../.tmp-test/boxsearch.mjs";
import { findIn } from "../.tmp-test/find.mjs";
import { proseMode } from "../.tmp-test/ksav-lang.mjs";
import { EditorState } from "@codemirror/state";
import { SearchQuery } from "@codemirror/search";

const writer = (doc) => EditorState.create({ doc, extensions: [proseMode] });
const code = (doc) => EditorState.create({ doc });
const found = (state, search, more = {}) =>
  matchesInRanges(state, new SearchQuery({ search, literal: true, ...more }), null).map((m) => state.sliceDoc(m.from, m.to));
const replaced = (state, search, replace, more = {}) =>
  state.update({ changes: boxReplacePlan(state, new SearchQuery({ search, replace, ...more }), null).changes }).state.doc.toString();

export async function run() {
  const doc = "one #bold[two] three";
  check("a phrase crossing formatting is found", found(writer(doc), "one two three"), [doc]);
  check("a command name is not found", found(writer(doc), "bold"), []);
  check("the code view still finds it", found(code(doc), "bold"), ["bold"]);
  check("a bracket is not found", found(writer(doc), "["), []);
  check("replace all leaves the commands alone", replaced(writer("#bold[a bold b]"), "bold", "x"), "#bold[a x b]");
  check("replacing across a boundary stays balanced", replaced(writer(doc), "two three", "2"), "one #bold[2]");
  check("replacing inside formatting keeps it", replaced(writer(doc), "two", "2"), "one #bold[2] three");
  check("what is typed is literal", replaced(writer(doc), "three", "#x"), "one #bold[two] \\#x");
  check("a regular expression reads the words", replaced(writer(doc), "t(w)o", "$1", { regexp: true }), "one #bold[w] three");

  const note = "one#הערה[deep #bold[note]] two";
  check("a phrase runs past a note", found(writer(note), "one two").length, 1);
  check("a note's words are found", found(writer(note), "deep note").length, 1);
  check("a note survives replacing the phrase around it", replaced(writer(note), "one two", "x"), "x#הערה[deep #bold[note]]");

  const table = "#טבלה(עמודות: 2, תא[alpha], תא[beta])";
  check("cell words are found", found(writer(table), "beta"), ["beta"]);
  check("cells are not one phrase", found(writer(table), "alphabeta"), []);
  ok("cell words are replaced in place", replaced(writer(table), "beta", "b").includes("תא[b]"));

  const hits = (body, q) => findIn(body, null, q, { scope: "source", shown: shownWords(writer(body)) }).hits;
  check("the find drawer reads the words too", hits("a\n\n#bold[two] three", "two three").map((h) => [h.line, h.text]), [[3, "two three"]]);
  check("and not the commands", hits(doc, "bold"), []);

  const list = "#bullets(\n  item[aa],\n  item[bb],\n)";
  check("list items are not one word", found(writer(list), "aabb"), []);
  check("a list's scaffolding is not found", found(writer(list), "item"), []);
}
