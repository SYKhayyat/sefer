// A paragraph of your own note is saved as it now reads, including when what it
// now reads is what it said when the editor opened.

import { check } from "./harness.mjs";
import { connect } from "../.tmp-test/api.mjs";
import { YoursView } from "../.tmp-test/yoursview.mjs";

function element() {
  const listeners = {};
  const self = {
    value: "",
    dataset: {},
    children: [],
    classList: { add() {}, remove() {}, toggle() {} },
    append: (...more) => self.children.push(...more),
    setAttribute() {},
    removeAttribute() {},
    addEventListener: (kind, f) => (listeners[kind] = f),
    fire: (kind) => listeners[kind]?.(),
  };
  return self;
}

export async function run() {
  const realDocument = globalThis.document;
  const realWindow = globalThis.window;
  const made = [];
  const written = [];
  let refuse = false;
  globalThis.document = {
    createElement: (tag) => {
      const out = element();
      out.tag = tag;
      made.push(out);
      return out;
    },
    documentElement: { classList: { toggle() {} }, lang: "", dir: "" },
  };
  globalThis.window = {
    reportError() {},
    __TAURI_INTERNALS__: {
      invoke: async (_cmd, { name, input }) => {
        if (name === "note_read") return JSON.stringify([{ id: "note/x#1", text: "first" }]);
        if (name === "note_edit") {
          if (refuse) throw new Error("disk full");
          written.push(JSON.parse(input).text);
          return "null";
        }
        throw new Error(name);
      },
    },
  };
  const settle = () => new Promise((done) => setTimeout(done, 0));
  try {
    await connect();
    const drawer = { note: element() };
    await YoursView.prototype.editor.call(drawer, { name: "x", on: [] });
    const words = made.find((e) => e.tag === "textarea");
    for (const text of ["second", "first"]) {
      words.value = text;
      words.fire("blur");
      await settle();
    }
    check("putting a paragraph back is saved too", written, ["second", "first"]);

    refuse = true;
    words.value = "third";
    words.fire("blur");
    await settle();
    check("a paragraph that would not save says so", !!drawer.note.textContent, true);
    refuse = false;
    words.fire("blur");
    await settle();
    check("and is tried again on the next leave", written.at(-1), "third");
  } finally {
    globalThis.document = realDocument;
    globalThis.window = realWindow;
  }
}
