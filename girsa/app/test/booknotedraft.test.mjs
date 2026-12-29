// The panel redraws itself when the face or the paper is saved; a note typed
// and not yet saved has to still be in the box afterwards.

import { check } from "./harness.mjs";
import { BookView } from "../.tmp-test/bookview.mjs";

function element() {
  const self = {
    value: "",
    dataset: {},
    style: {},
    classList: { add() {}, remove() {}, toggle() {} },
    append() {},
    replaceChildren() {},
    setAttribute() {},
    removeAttribute() {},
    addEventListener() {},
    querySelector: () => null,
  };
  return self;
}

export function run() {
  const realDocument = globalThis.document;
  const made = [];
  globalThis.document = {
    createElement: (tag) => {
      const out = element();
      out.tag = tag;
      made.push(out);
      return out;
    },
    documentElement: { classList: { toggle() {} }, lang: "", dir: "" },
  };
  const book = (slug, note) => ({
    work: { slug, title: slug, he_title: slug, categories: [], scan: false },
    note,
    sections: [],
    shelves: [],
    representations: [],
    credits: [],
    fonts: [],
    pages: 0,
  });
  const box = () => made.filter((e) => e.tag === "textarea").at(-1);
  try {
    const view = { body: element(), note: element() };
    const draw = (b) => BookView.prototype.draw.call(view, b);
    draw(book("a", "kept"));
    box().value = "kept, and a new line";
    draw(book("a", "kept"));
    check("a redraw keeps what was typed", box().value, "kept, and a new line");
    draw(book("b", "another"));
    check("another sefer has its own note", box().value, "another");
    draw(book("c", "one"));
    draw(book("c", "changed elsewhere"));
    check("an untouched box follows the stored note", box().value, "changed elsewhere");
  } finally {
    globalThis.document = realDocument;
  }
}
