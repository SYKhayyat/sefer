// Multiple export: tick formats, write them all into one folder, report each.
//
// The owner's request was *multiple export* — checkboxes for several formats,
// one action, one chosen folder, per-format progress and failure, and **one
// failure does not stop the others**. The last rule is the one a single-format
// export cannot show, so it is the first thing asserted here.
//
// The orchestration is plain data, and the panel is built against a fake
// document: what this checks is what a reader gets — every box named, the
// default still the `.docx` the old button wrote, Escape closing the panel, and
// a failed format leaving its neighbour written.

import { check, ok, notOk } from "./harness.mjs";
import { EXPORT_FORMATS, ExportPanel, exportMany, writtenSaid } from "../.tmp-test/exportview.mjs";
import { interfaceLanguage, say, speakInterface } from "../.tmp-test/say.mjs";

/** A file the engine says it wrote. */
function written(format) {
  return {
    path: `C:/out/sefer.${format}`,
    segments: 12,
    corrections: 2,
    stale: 0,
    noted: 0,
    file: `sefer.${format}`,
    showing: "fixed",
  };
}

/** A write that records its calls and succeeds. */
function recorder(answer = written) {
  const calls = [];
  const write = async (slug, format, into) => {
    calls.push({ slug, format, into });
    return answer(format);
  };
  return { calls, write };
}

// --- the orchestration -------------------------------------------------------

async function orchestration() {
  // Both formats, one folder, both written.
  {
    const { calls, write } = recorder();
    const seen = [];
    const results = await exportMany(
      "bavli/berakhot",
      ["docx", "txt"],
      "C:/out",
      write,
      (progress) => seen.push(`${progress.format}:${progress.state}`),
    );
    check("both ticked formats are written", calls.map((c) => c.format), ["docx", "txt"]);
    check(
      "both go into the one chosen folder",
      calls.map((c) => c.into),
      ["C:/out", "C:/out"],
    );
    check(
      "each format reports running then written, in order",
      seen,
      ["docx:running", "docx:done", "txt:running", "txt:done"],
    );
    check(
      "the results carry the written files",
      results.map((r) => r.state),
      ["done", "done"],
    );
    ok("and the file names", results[0].written.file === "sefer.docx" && results[1].written.file === "sefer.txt");
  }

  // The rule the owner asked for: **one failure does not stop the others.**
  {
    const calls = [];
    const results = await exportMany(
      "bavli/berakhot",
      ["docx", "txt"],
      undefined,
      async (slug, format, into) => {
        calls.push({ slug, format, into });
        if (format === "docx") throw new Error("the disk is full");
        return written(format);
      },
      () => {},
    );
    check("a failed first format does not stop the second", calls.map((c) => c.format), ["docx", "txt"]);
    check(
      "the failure is recorded against its own format",
      results.map((r) => [r.format, r.state]),
      [
        ["docx", "failed"],
        ["txt", "done"],
      ],
    );
    ok("the failure carries a sentence for the reader", (results[0].why?.said ?? "").length > 0);
    ok("and the developer's string for the hover", (results[0].why?.detail ?? "").length > 0);
    check("the second file is still the one that was written", results[1].written.file, "sefer.txt");
  }

  // A failure in the second format leaves the first one written and reported.
  {
    const results = await exportMany(
      "bavli/berakhot",
      ["txt", "docx"],
      "C:/elsewhere",
      async (_slug, format) => {
        if (format === "docx") throw new Error("no");
        return written(format);
      },
    );
    check(
      "a failed second format does not undo the first",
      results.map((r) => [r.format, r.state]),
      [
        ["txt", "done"],
        ["docx", "failed"],
      ],
    );
  }

  // Nothing ticked writes nothing and asks for no folder.
  {
    const { calls, write } = recorder();
    const results = await exportMany("bavli/berakhot", [], "C:/out", write);
    check("nothing ticked writes no file", calls, []);
    check("and reports no result", results, []);
  }
}

/** The sentence over one written file, kept whole. */
function sentences() {
  const said = writtenSaid(written("docx"));
  ok("the file's own name is in the sentence", said.said.includes("sefer.docx"));
  ok("the path is in it, so the reader can find the file", said.said.includes("C:/out/sefer.docx"));
  ok("the corrections count is in it", said.said.includes("2"));
  notOk("a file with no stale corrections says nothing about them", said.stale);
  const stale = writtenSaid({ ...written("txt"), stale: 3 });
  ok("stale corrections are counted and worth a warning", stale.stale);
  ok("and the count is in the sentence", stale.said.includes("3"));
}

// --- the panel, against a fake document --------------------------------------

function node(tag) {
  return {
    tagName: tag,
    className: "",
    textContent: "",
    title: "",
    type: "",
    value: "",
    checked: false,
    disabled: false,
    aria: {},
    children: [],
    listeners: {},
    removed: false,
    focused: false,
    classList: { add() {}, remove() {}, contains: () => false, toggle() {} },
    setAttribute(name, value) {
      this.aria[name] = value;
    },
    removeAttribute(name) {
      delete this.aria[name];
    },
    append(...kids) {
      this.children.push(...kids);
    },
    replaceChildren(...kids) {
      this.children = [...kids];
    },
    addEventListener(type, fn) {
      (this.listeners[type] ??= []).push(fn);
    },
    remove() {
      this.removed = true;
    },
    focus() {
      this.focused = true;
    },
  };
}

function fakeDocument() {
  return {
    body: node("body"),
    activeElement: null,
    createElement: (tag) => node(tag),
  };
}

function walk(element, out = []) {
  out.push(element);
  for (const kid of element.children ?? []) walk(kid, out);
  return out;
}

async function panelBehaviour() {
  const previous = interfaceLanguage();
  speakInterface("english");
  const real = globalThis.document;
  globalThis.document = fakeDocument();
  try {
    // The panel is a named dialogue and every checkbox has a name.
    const boxesSeen = [];
    const writes = [];
    const asked = [];
    const announced = [];
    const panel = new ExportPanel("bavli/berakhot", {
      write: async (slug, format, into) => {
        writes.push({ slug, format, into });
        if (format === "docx") throw new Error("the disk is full");
        return written(format);
      },
      pickFolder: async (title) => {
        asked.push(title);
        return "C:/out";
      },
      shell: true,
      announce: (said, bad, detail) => announced.push({ said, bad, detail }),
    });

    panel.open();
    ok("opening puts the panel in the page", globalThis.document.body.children.includes(panel.element));
    ok("the panel is a dialogue", panel.element.aria.role === "dialog");
    ok("and it has a name", (panel.element.aria["aria-label"] ?? "").length > 0);
    ok("the panel is open", panel.isOpen);

    const all = walk(panel.element);
    const boxes = all.filter((n) => n.type === "checkbox");
    check("there is a checkbox per format", boxes.length, EXPORT_FORMATS.length);
    for (const box of boxes) {
      boxesSeen.push({
        named: (box.aria["aria-label"] ?? "").length > 0,
        label: box.value,
        checked: box.checked,
      });
    }
    ok("every checkbox is labelled", boxesSeen.every((b) => b.named));
    check(
      "the default is still the docx the old button wrote",
      boxesSeen,
      [
        { named: true, label: "docx", checked: true },
        { named: true, label: "txt", checked: false },
      ],
    );
    ok("focus lands on the first checkbox", boxes[0].focused);

    // Tick both: one folder is asked for once, and both are attempted.
    for (const box of boxes) box.checked = true;
    await panel.submit();
    check("the folder is asked for once for all formats", asked.length, 1);
    check("both ticked formats were attempted", writes.map((w) => w.format), ["docx", "txt"]);
    check(
      "and both were given the one chosen folder",
      writes.map((w) => w.into),
      ["C:/out", "C:/out"],
    );

    const lines = walk(panel.element).filter((n) => n.tagName === "li");
    check("there is a progress line per format", lines.length, EXPORT_FORMATS.length);
    ok("the failed format says so on its own line", lines[0].textContent.includes("docx"));
    ok("the written format says its file on its own line", lines[1].textContent.includes("sefer.txt"));
    ok("the summary says one of two was written", panel.element.children.some((n) => (n.textContent ?? "").includes("1 of 2")));
    ok("the failure was announced as trouble", announced.some((a) => a.bad));
    ok("and the summary was announced", announced.some((a) => a.said.includes("1 of 2")));
    ok(
      "the summary is marked as trouble when a format failed",
      announced.find((a) => a.said.includes("1 of 2"))?.bad === true,
    );

    // Escape closes it, wherever focus is inside the panel.
    let prevented = false;
    let stopped = false;
    const keydown = panel.element.listeners.keydown[0];
    ok("the panel listens for keys", typeof keydown === "function");
    keydown({
      key: "Escape",
      preventDefault() {
        prevented = true;
      },
      stopPropagation() {
        stopped = true;
      },
    });
    notOk("Escape closes the export panel", panel.isOpen);
    ok("the panel takes itself out of the page", panel.element.removed);
    ok("and the Escape does not reach the reading behind it", prevented && stopped);

    // Nothing ticked says so and writes nothing.
    const writes2 = [];
    const panel2 = new ExportPanel("bavli/berakhot", {
      write: async (slug, format, into) => {
        writes2.push({ slug, format, into });
        return written(format);
      },
      pickFolder: async () => "C:/out",
      shell: true,
      announce: () => {},
    });
    panel2.open();
    for (const box of walk(panel2.element).filter((n) => n.type === "checkbox")) box.checked = false;
    await panel2.submit();
    check("nothing ticked writes nothing", writes2, []);
    ok(
      "and the panel says no file type is ticked",
      panel2.element.children.some((n) => n.textContent === say("exportNothingTicked")),
    );
  } finally {
    globalThis.document = real;
    speakInterface(previous);
  }
}

export async function run() {
  const previous = interfaceLanguage();
  speakInterface("english");
  try {
    await orchestration();
    sentences();
  } finally {
    speakInterface(previous);
  }
  await panelBehaviour();
}
