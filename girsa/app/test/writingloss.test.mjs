// What the writing drawer must never do to a document it could not read, or
// to words it could not save.

import { check, ok } from "./harness.mjs";
import { connect } from "../.tmp-test/api.mjs";
import { WritingView } from "../.tmp-test/writing.mjs";

function element() {
  const listeners = {};
  const classes = new Set();
  return {
    value: "",
    textContent: "",
    title: "",
    classList: {
      add: (c) => classes.add(c),
      remove: (c) => classes.delete(c),
      contains: (c) => classes.has(c),
      toggle() {},
    },
    append() {},
    setAttribute() {},
    removeAttribute() {},
    focus() {},
    addEventListener: (kind, f) => (listeners[kind] = f),
    fire: (kind) => listeners[kind]?.(),
  };
}

export async function run() {
  const realDocument = globalThis.document;
  const realWindow = globalThis.window;
  const disk = new Map([["a", "the old words"]]);
  let unreadable = true;
  let unwritable = false;
  globalThis.document = {
    createElement: () => element(),
    documentElement: { classList: { toggle() {} }, lang: "", dir: "" },
  };
  globalThis.window = {
    reportError() {},
    setTimeout: () => 1,
    clearTimeout() {},
    __TAURI_INTERNALS__: {
      invoke: async (_cmd, { name, input }) => {
        const args = JSON.parse(input);
        if (name === "buffers") return JSON.stringify([...disk.keys()]);
        if (name === "buffer_open") {
          if (unreadable) throw new Error("stream did not contain valid UTF-8");
          return JSON.stringify({ name: args.name, text: disk.get(args.name) ?? "", path: "p" });
        }
        if (name === "buffer_save") {
          if (unwritable) throw new Error("disk full");
          disk.set(args.name, args.text);
          return JSON.stringify("p");
        }
        throw new Error(name);
      },
    },
  };
  try {
    await connect();
    const view = new WritingView();
    const box = view.box;

    await view.show();
    ok("a document that would not read cannot be typed into", box.readOnly);
    box.value = "typed over it";
    box.fire("input");
    await view.flush();
    check("and nothing is saved over it", disk.get("a"), "the old words");

    unreadable = false;
    view.close();
    await view.show();
    check("reopening reads it once it can", [box.value, box.readOnly], ["the old words", false]);

    unwritable = true;
    box.value = "the old words and new ones";
    box.fire("input");
    view.close();
    await view.show();
    check("words that would not save are still in the box", box.value, "the old words and new ones");

    unwritable = false;
    view.close();
    await view.show();
    check("and reach the disk when it takes them", disk.get("a"), "the old words and new ones");

    box.value = "typed just before closing the window";
    box.fire("input");
    check("closing the window may go ahead", await view.beforeClose(), true);
    check("after the pending words reach the disk", disk.get("a"), box.value);

    unwritable = true;
    box.value = "words the disk refuses";
    box.fire("input");
    view.close();
    check("a close that would lose words is held once", await view.beforeClose(), false);
    ok("with the drawer open on them", view.isOpen);
    check("and the next one is not held hostage", await view.beforeClose(), true);
  } finally {
    globalThis.document = realDocument;
    globalThis.window = realWindow;
  }
}
