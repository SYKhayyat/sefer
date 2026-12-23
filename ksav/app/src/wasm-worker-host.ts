// Spawning the engine worker.
//
// One line of real code, in a file of its own, for a build reason.
//
// `new Worker(new URL("./wasm-worker.ts", import.meta.url))` is a *static*
// construct: the bundler resolves it while walking the module graph, long before
// it evaluates any `if`. Putting it directly behind `if (__WASM__)` therefore did
// not tree-shake — it pulled the worker, its glue, and the 28 MB wasm module
// into the default server/desktop build, which is precisely the download that
// build exists to avoid.
//
// Behind a dynamic `import()` that follows an unconditional throw, the branch is
// dead code the bundler can see is dead, and the chunk goes with it. The only
// build that ships the module is the offline one (`VITE_WASM=1`).

let shared: Worker | null = null;

/**
 * The one engine worker of this page.
 *
 * The settings boot snapshot asks the wasm module one question before `main`
 * is imported; `WasmBackend` then adopts that same worker instead of loading
 * and compiling the 23 MB module a second time.
 */
export function createEngineWorker(): Worker {
  if (!shared) shared = new Worker(new URL("./wasm-worker.ts", import.meta.url), { type: "module" });
  return shared;
}

/** Let a terminated worker go, so the next `createEngineWorker` makes a fresh one. */
export function releaseEngineWorker(worker?: Worker): void {
  if (!worker || shared === worker) shared = null;
}
