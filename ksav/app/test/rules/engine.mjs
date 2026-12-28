// One engine server for a check's lifetime.
//
//   const engine = await engineServer();      // null when there is no binary
//   if (engine) { await fetch(`${engine.url}/scan`, …); engine.stop(); }
//
// Extracted when a second check needed it (#372): the port comes from the process
// id so two runs on one machine do not collide, `KSAV_SCAN_URL` points a check at
// a server somebody is already running, and a missing release binary is `null`
// rather than a failure — a shell that cannot build the engine cannot measure
// this, and a check that fails for that reason names the wrong thing.
//
// # A server somebody else left behind is not this check's server
//
// Many fences leave their process through `process.exit`, and several never call
// `stop()` at all, so a run that goes red (a mutation run is eighty runs that go
// red on purpose) leaves engine servers listening. The old port rule —
// `7900 + pid % 100` — then handed a later check a port whose owner was already
// answering. The freshly spawned binary could not bind, exited, and the health
// poll happily talked to the old process instead: the mutation run's
// `generated-html-fails-silently` started the mutated binary, got the *previous*
// unmutated server's answers, and the fence stayed green with the mutation in
// place (#107).
//
// So a port with a live `/commands` is skipped before spawning, a child that
// exits before it answers is never mistaken for a server, and every child this
// module starts is killed when the process exits.

import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { takeHeavy } from "./budget.mjs";

const HERE = path.dirname(fileURLToPath(import.meta.url));
/** `ksav/app` */
export const APP = path.resolve(HERE, "../..");
/** `ksav/` */
export const KSAV = path.resolve(APP, "..");

/** The release binary, wherever this machine built it (`ksav.exe` on Windows). */
export function engineBinary() {
  const exe = process.platform === "win32" ? ".exe" : "";
  const explicit = process.env.KSAV_ENGINE_BIN;
  if (explicit && existsSync(explicit)) return explicit;
  const target = process.env.CARGO_TARGET_DIR;
  const candidates = [
    ...(target ? [path.join(target, "release", `ksav${exe}`)] : []),
    path.join(KSAV, "engine/target/release", `ksav${exe}`),
  ];
  for (const candidate of candidates) if (existsSync(candidate)) return candidate;
  return null;
}

/** Children this process started, so an exit through `process.exit` kills them. */
const TRACKED = new Set();
let exitHook = false;
function track(child) {
  TRACKED.add(child);
  if (exitHook) return;
  exitHook = true;
  process.once("exit", () => {
    for (const live of TRACKED) {
      try {
        live.kill();
      } catch {
        /* silent: the child is already gone */
      }
    }
    TRACKED.clear();
  });
}

/** Whether something is already answering `/commands` on this URL. */
async function occupied(url) {
  try {
    const r = await fetch(`${url}/commands`, { signal: AbortSignal.timeout(400) });
    return r.ok;
  } catch {
    return false;
  }
}

/**
 * The first free engine port at or after `start` in the 7900–7999 range.
 *
 * Exported for the test that puts a server on the pid's own port and asks this
 * to walk past it.
 */
export async function freeEnginePort(start = 7900 + (process.pid % 100)) {
  for (let k = 0; k < 100; k++) {
    const port = 7900 + ((((start - 7900) % 100) + 100 + k) % 100);
    const url = `http://127.0.0.1:${port}`;
    if (!(await occupied(url))) return { port, url };
  }
  return null;
}

/** A `/scan`-speaking server, or null. */
export async function engineServer() {
  if (process.env.KSAV_SCAN_URL) return { url: process.env.KSAV_SCAN_URL, stop: () => {} };
  const bin = engineBinary();
  if (!bin) return null;
  // One engine run at a time on this machine (`rules/budget.mjs`): a layout is CPU
  // the browser fences need, and two at once is how a 10 s click became a flake.
  const unlock = await takeHeavy({ what: "the engine binary" });
  const picked = await freeEnginePort();
  if (!picked) {
    unlock();
    return null;
  }
  const { port, url } = picked;
  const child = spawn(bin, ["serve", `127.0.0.1:${port}`], { stdio: "ignore" });
  track(child);
  let exited = false;
  child.once("exit", () => {
    exited = true;
  });
  child.once("error", () => {
    exited = true;
  });
  let stopped = false;
  const stop = () => {
    if (stopped) return;
    stopped = true;
    TRACKED.delete(child);
    try {
      child.kill();
    } catch {
      /* silent: the child is already gone */
    }
    unlock();
  };
  for (let i = 0; i < 120; i++) {
    // The child refusing the port (somebody took it between the probe and the
    // bind, or the binary failed to start) must never be answered for by
    // whoever else is on that port.
    if (exited || child.exitCode !== null) {
      stop();
      return null;
    }
    try {
      const r = await fetch(`${url}/commands`, { signal: AbortSignal.timeout(1000) });
      if (r.ok && !exited && child.exitCode === null) return { url, stop };
    } catch {
      /* silent: the server has not bound its port yet */
    }
    await new Promise((r) => setTimeout(r, 250));
  }
  stop();
  return null;
}
