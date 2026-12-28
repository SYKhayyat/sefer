// Differential proof for the two note decisions that moved from TypeScript to
// the engine's note crate through the in-editor wasm module:
//
//   - reading a note's argument list for its destination (`notes.noteDestination`);
//   - deciding where a newly deferred body is filed (`deferred.fileNewBody`).
//
// The expected answers were recorded from the retiring TypeScript over the
// engine's scan-oracle corpus before it was deleted
// (`tools/emit-note-rules-old.mjs` -> `test/fixtures/note-rules-diff.json`).
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import path from "node:path";
import { dirOf } from "../tools/paths.mjs";
import { check, ok } from "./harness.mjs";
import * as spans from "../.tmp-test/spans.mjs";
import { lexNoteDestinationAt, lexFileNewBody } from "../.tmp-test/lexwasm.mjs";

const HERE = dirOf(import.meta.url);
const FIXTURE = path.join(HERE, "fixtures", "note-rules-diff.json");
const hash = (value) => createHash("sha256").update(JSON.stringify(value)).digest("hex");
const norm = (v) => JSON.parse(JSON.stringify(v));

const noteNames = new Set([
  "הערה", "fnote", "הערתסיום", "endnote", "הערת_גיליון", "sidenote",
  "הערת_ימין", "noteright", "הערת_שמאל", "noteleft", "הערה_זרם", "stream_note",
  "מדור_א", "band1", "מדור_ב", "band2", "מדור_ג", "band3",
  "מדור_ד", "band4", "מדור_ה", "band5", "מדור_ו", "band6", "מדור_ז", "band7",
  "מדור_בדרגה", "band", "הערה_בדרגה", "tier",
]);

function newDestinations(text) {
  const sc = spans.scan(text);
  const out = [];
  for (const n of sc.nodes) {
    if (!noteNames.has(n.name)) continue;
    out.push({
      from: n.from,
      command: n.name,
      pick: lexNoteDestinationAt(text, n.from, n.name),
    });
  }
  return out;
}

export async function run() {
  const fixture = JSON.parse(readFileSync(FIXTURE, "utf8"));
  let pickBad = 0;
  for (const c of fixture.pickCases) {
    const got = hash(norm(newDestinations(c.text)));
    if (got !== c.expected) pickBad++;
  }
  check(
    `note rules diff · noteDestination matches the old answers on ${fixture.pickCases.length} corpus cases`,
    pickBad,
    0,
  );

  let fileBad = 0;
  for (const c of fixture.fileCases) {
    const got = norm(
      lexFileNewBody(
        c.text, c.entry, c.name, c.grouped, c.home, c.near, c.companion, c.heads,
      ),
    );
    if (hash(got) !== c.expected) fileBad++;
  }
  check(
    `note rules diff · fileNewBody matches the old answers on ${fixture.fileCases.length} corpus cases`,
    fileBad,
    0,
  );
  ok("note rules diff · the corpus was not empty", fixture.pickCases.length > 100 && fixture.fileCases.length > 100);
}
