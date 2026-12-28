// The engine check's port walk: a server left behind on this process's port is
// walked past, not talked to (#107).
//
// `generated-html-fails-silently` survived a mutation run because an earlier
// fence had left an unmutated engine listening on `7900 + pid % 100`; the new
// child could not bind, exited, and the health poll took the old server's
// answers. `freeEnginePort` is the guard: it must never choose a port that
// already answers `/commands`.

import http from "node:http";
import { check, ok } from "./harness.mjs";
import { freeEnginePort } from "./rules/engine.mjs";

export async function run() {
  const start = 7900 + (process.pid % 100);
  const blocker = http.createServer((req, res) => {
    res.writeHead(200, { "content-type": "application/json" });
    res.end(JSON.stringify({ ok: true, commands: [] }));
  });
  await new Promise((resolve, reject) => {
    blocker.once("error", reject);
    blocker.listen(start, "127.0.0.1", resolve);
  });
  try {
    const picked = await freeEnginePort(start);
    ok("a free engine port is found", !!picked, JSON.stringify(picked));
    if (!picked) return;
    check("and it is not the port already answering", picked.port === start, false);
    const second = await new Promise((resolve) => {
      const probe = http.createServer();
      probe.once("error", () => resolve(false));
      probe.listen(picked.port, "127.0.0.1", () => probe.close(() => resolve(true)));
    });
    ok("and the chosen port is actually free to bind", second);
  } finally {
    await new Promise((resolve) => blocker.close(resolve));
  }
}
