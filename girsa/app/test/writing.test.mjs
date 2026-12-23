// The writing drawer's saves run in the order the reader asked for them.
//
// The failure this guards: `save()` fired `api.bufferSave` straight from every
// timer and every flush, so two round trips could overlap and the older text
// could finish the file last. The note had the same race one layer up, an old
// success overwriting a later failure's sentence.

import { ok } from "./harness.mjs";
import { readFile } from "node:fs/promises";
import path from "node:path";
import { dirOf } from "../tools/paths.mjs";

export async function run() {
  const src = await readFile(path.join(dirOf(import.meta.url), "..", "src", "writing.ts"), "utf8");
  const at = src.indexOf("private save(): Promise<void> {");
  const end = src.indexOf("  /** Put the markup around the selection", at);
  const save = at >= 0 && end > at ? src.slice(at, end) : "";
  ok("the writing drawer's save is where this guard looks", save.length > 0);
  ok("a save is chained behind the one before it", save.includes("this.writing = this.writing.then("));
  ok("and it returns the chain so flush waits for all of it", save.includes("return this.writing;"));
  ok(
    "a save's status only lands for the document it was asked for",
    save.includes("if (this.name !== name) return;") && save.includes("if (this.name === name) sayTrouble"),
  );
  ok("the save no longer fires two writes at once", !save.includes("void this.save()"));
}
