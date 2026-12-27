// The correction queue drawer's reads.
//
// Opening the queue asks for its page of candidates, and that answer was drawn
// unconditionally: closing and reopening while the first ask was still in
// flight let the slower, older list land last and put a row the reader had just
// dismissed back on screen. A failed read was an unhandled rejection with the
// drawer left blank. The drawer now uses the same newest-answer ticket as the
// other panels, takes it on close, and says what failed.

import { readFileSync } from "node:fs";

import { ok } from "./harness.mjs";

export async function run() {
  const source = readFileSync(new URL("../src/suspects.ts", import.meta.url), "utf8");
  ok("the queue drawer keeps a newest-answer ticket", /private readonly draws = new Latest\(\);/u.test(source));
  const showAt = source.indexOf("async show(): Promise<void> {");
  const showEnd = source.indexOf("  private draw(): void {", showAt);
  const show = showAt >= 0 && showEnd > showAt ? source.slice(showAt, showEnd) : "";
  ok("the queue's show is where this guard looks", show.includes("api.suspects(PAGE)"));
  ok("an older queue answer cannot draw over a newer one or fail silently", show.includes("this.draws.attempt("));
  const closeAt = source.indexOf("  close(): void {");
  const closeEnd = source.indexOf("  private draw(): void {", closeAt);
  const close = closeAt >= 0 && closeEnd > closeAt ? source.slice(closeAt, closeEnd) : "";
  ok("closing the queue burns the ticket of an ask still in flight", close.includes("this.draws.take()"));
}
