// Multi-format export: the format catalog, the remembered selection, and the
// sequential run where one failed format is recorded and never stops the next.

import { check, ok, notOk, installChrome } from "./harness.mjs";
import { openExportManyPanel } from "../.tmp-test/exportpanel.mjs";
import {
  DEFAULT_SELECTION,
  FORMAT_LABEL,
  MULTI_FORMATS,
  SELECTION_KEY,
  loadSelection,
  parseSelection,
  runExportMany,
  saveSelection,
} from "../.tmp-test/exportmany.mjs";

function memoryStorage(initial = {}) {
  const map = new Map(Object.entries(initial));
  return {
    map,
    getItem: (k) => (map.has(k) ? map.get(k) : null),
    setItem: (k, v) => map.set(k, String(v)),
  };
}

export async function run() {
  {
    const chrome = installChrome();
    openExportManyPanel();
    ok("with no modal on the page the panel opens nothing and does not throw", true);
    chrome.restore();
  }
  // ------------------------------------------------ the catalog
  check("every format is offered once", MULTI_FORMATS.length, new Set(MULTI_FORMATS).size);
  for (const format of ["pdf", "word", "latex", "odt", "epub", "org", "text"]) {
    ok(`the catalog includes ${format}`, MULTI_FORMATS.includes(format));
  }
  for (const format of MULTI_FORMATS) {
    ok(`${format} has a label key`, typeof FORMAT_LABEL[format] === "string" && FORMAT_LABEL[format].length > 0);
  }
  check("PDF is first, the old single-format default", MULTI_FORMATS[0], "pdf");

  // ------------------------------------------------ the remembered set
  check("nothing remembered means PDF", loadSelection(memoryStorage()), [...DEFAULT_SELECTION]);
  {
    const storage = memoryStorage();
    saveSelection(["word", "org", "word"], storage);
    check("the ticked set round-trips, de-duplicated", loadSelection(storage), ["word", "org"]);
    check("and it is stored under the preference key", JSON.parse(storage.getItem(SELECTION_KEY)), ["word", "org"]);
  }
  {
    const storage = memoryStorage({ [SELECTION_KEY]: "{not json" });
    check("a corrupt stored value falls back to the default", loadSelection(storage), [...DEFAULT_SELECTION]);
  }
  {
    const storage = memoryStorage({ [SELECTION_KEY]: JSON.stringify(["pdf", "invented", 7, "text", "pdf"]) });
    check("unknown formats are dropped", loadSelection(storage), ["pdf", "text"]);
  }
  check("parseSelection of a non-array is the default", parseSelection("pdf"), [...DEFAULT_SELECTION]);
  {
    const broken = {
      getItem: () => {
        throw new Error("denied");
      },
      setItem: () => {
        throw new Error("denied");
      },
    };
    check("storage that throws still reads the default", loadSelection(broken), [...DEFAULT_SELECTION]);
    let threw = false;
    try {
      saveSelection(["pdf"], broken);
    } catch {
      threw = true;
    }
    notOk("and saving into storage that throws is quiet", threw);
  }

  // ------------------------------------------------ the run
  {
    const seen = [];
    const written = [];
    const progress = [];
    const results = await runExportMany(
      ["pdf", "org", "word"],
      async (format) => {
        seen.push(format);
        if (format === "org") throw new Error("conversion refused");
        return {
          files: [{ name: `sefer.${format === "pdf" ? "pdf" : "docx"}`, bytes: new Uint8Array([1]), mime: "x" }],
          said: `Wrote ${format}`,
          kind: "ok",
        };
      },
      async (file) => {
        written.push(file.name);
        return file.name;
      },
      (p) => progress.push(`${p.format}:${p.state}`),
    );
    check("every format is attempted in order", seen, ["pdf", "org", "word"]);
    check("a failure does not stop the formats after it", written, ["sefer.pdf", "sefer.docx"]);
    check(
      "the failed format is recorded against itself",
      results.map((r) => `${r.format}:${r.state}`),
      ["pdf:done", "org:failed", "word:done"],
    );
    check("and its reason is kept", results[1].why, "conversion refused");
    check(
      "progress is reported running, then done or failed",
      progress,
      [
        "pdf:running",
        "pdf:done",
        "org:running",
        "org:failed",
        "word:running",
        "word:done",
      ],
    );
  }

  {
    // A write failure (full disk, refused path) is the format's failure too.
    const written = [];
    const results = await runExportMany(
      ["pdf", "text"],
      async (format) => ({
        files: [{ name: `sefer.${format === "pdf" ? "pdf" : "txt"}`, bytes: new Uint8Array([1]), mime: "x" }],
        said: `Wrote ${format}`,
        kind: "ok",
      }),
      async (file) => {
        if (file.name.endsWith(".pdf")) throw new Error("disk full");
        written.push(file.name);
        return file.name;
      },
    );
    check("a failed write is that format's failure", results[0].state, "failed");
    check("and the next file is still written", written, ["sefer.txt"]);
  }

  {
    // A two-file format writes both, and reports both names.
    const written = [];
    const results = await runExportMany(
      ["typstCompact"],
      async () => ({
        files: [
          { name: "ksav.typ", bytes: new Uint8Array([1]), mime: "text/plain" },
          { name: "sefer.typ", bytes: new Uint8Array([2]), mime: "text/plain" },
        ],
        said: "Wrote the pair",
        kind: "ok",
      }),
      async (file) => {
        written.push(file.name);
        return file.name;
      },
    );
    check("a pair writes both files", written, ["ksav.typ", "sefer.typ"]);
    check("and reports both names", results[0].files, ["ksav.typ", "sefer.typ"]);
  }
}
