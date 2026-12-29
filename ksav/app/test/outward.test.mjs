// What is handed to another application. A copy event gets the source at once,
// so that a clipboard is never left empty when the engine does not answer.

import { check } from "./harness.mjs";
import { asGiven, handOver, prepared } from "../.tmp-test/outward.mjs";

export async function run() {
  const had = Object.getOwnPropertyDescriptor(globalThis, "localStorage");
  const store = new Map();
  Object.defineProperty(globalThis, "localStorage", {
    configurable: true,
    value: { getItem: (k) => store.get(k) ?? null, setItem: (k, v) => store.set(k, v) },
  });
  try {
    const source = "#הדגשה[א] <ב>";
    const bag = new Map();
    const data = { clearData: () => bag.clear(), setData: (t, v) => bag.set(t, v) };
    check("with no clipboard to write later, that is said", handOver(source, {}, data), null);
    check("and the event's bag already holds the source", bag.get("text/plain"), source);
    check("escaped in the HTML", bag.get("text/html").includes("#הדגשה[א] &lt;ב&gt;"), true);
    check("which carries it for a paste back", bag.get("text/html").includes("data-ksav-source="), true);
    check("words stand in for both forms", asGiven("א", source).plain, "א");
    check("nothing is ready for a drag before it was asked", prepared(source), null);
  } finally {
    if (had) Object.defineProperty(globalThis, "localStorage", had);
    else delete globalThis.localStorage;
  }
}
