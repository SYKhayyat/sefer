// The Ksav source that travels beside a copy: taken back only when this install
// wrote it, because pasted words are otherwise literal.

import { check } from "./harness.mjs";
import { carried, carryAttribute, payload, CARRIED_TYPE } from "../.tmp-test/carried.mjs";

export async function run() {
  const source = '#הדגשה["א"]\n\nב & <c>';
  const bag = (type, value) => ({ getData: (t) => (t === type ? value : "") });
  const had = Object.getOwnPropertyDescriptor(globalThis, "localStorage");
  const store = new Map();
  Object.defineProperty(globalThis, "localStorage", {
    configurable: true,
    value: { getItem: (k) => store.get(k) ?? null, setItem: (k, v) => store.set(k, v) },
  });
  try {
    check("back from HTML", carried(bag("text/html", `<div ${carryAttribute(source)}>א</div>`))?.source, source);
    check("back from the private type", carried(bag(CARRIED_TYPE, payload(source, true))), { source, line: true });
    check("a foreign page's source is refused", carried(bag(CARRIED_TYPE, JSON.stringify({ k: "no", s: "#x" }))), null);
    check("ordinary HTML carries none", carried(bag("text/html", "<p>a</p>")), null);
  } finally {
    if (had) Object.defineProperty(globalThis, "localStorage", had);
    else delete globalThis.localStorage;
  }
}
