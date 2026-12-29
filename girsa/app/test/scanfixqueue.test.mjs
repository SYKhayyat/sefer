// #201: a saved correction closes its queue entry even if the reader has
// turned the page meanwhile. The view needs a real DOM to drive, so this holds
// the order of the two steps in the source.

import { readFileSync } from "node:fs";
import { ok } from "./harness.mjs";

export function run() {
  const source = readFileSync(new URL("../src/scanview.ts", import.meta.url), "utf8");
  const saved = source.indexOf("await api.scanFix(");
  const closed = source.indexOf("if (after) await after();", saved);
  const stale = source.indexOf("if (onPage !== this.page) return;", saved);
  ok("the queue is told before a turned page returns early", saved > 0 && closed > saved && closed < stale);
}
