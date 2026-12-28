// Taking the file's version takes all of the file, not only its text.

import { check, ok } from "./harness.mjs";
import * as docs from "../.tmp-test/docs.mjs";
import * as fileui from "../.tmp-test/fileui.mjs";
import { readFileSync } from "node:fs";
import path from "node:path";
import { dirOf } from "../tools/paths.mjs";

const FILEUI = readFileSync(path.join(dirOf(import.meta.url), "..", "src", "fileui.ts"), "utf8");

export async function run() {
  const onDisk = docs.parseDoc(
    docs.serializeDoc({
      id: "x",
      title: "על הדף",
      body: "מהקובץ",
      assets: [{ name: "a.png", data: "aGk=", kind: "image" }],
      customCommands: "#let x = 1",
      updated: 0,
    }),
    "",
  );
  const doc = { id: "x", title: "ישן", body: "ישן", assets: [], updated: 0 };
  fileui.adoptDiskFields(doc, onDisk);
  check("the file's assets are taken", doc.assets.map((a) => a.name), ["a.png"]);
  check("the file's commands are taken", doc.customCommands, "#let x = 1");

  fileui.adoptDiskFields(doc, { assets: [] });
  ok("a file without commands drops the old ones", !("customCommands" in doc));

  const reload = FILEUI.slice(FILEUI.indexOf("export async function reloadFromDisk"));
  ok(
    "reload parses the file instead of loading its raw bytes",
    reload.includes("docs.parseDoc(opened") && reload.includes("loadBody(parsed.body)"),
  );

  ok(
    "Open's take-the-file route refreshes the open document's fields too",
    FILEUI.includes("showChosen(id, merged)") && FILEUI.includes("showChosen(id, stored)"),
  );
}
