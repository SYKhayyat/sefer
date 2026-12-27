// The settings boot snapshot and the two calls that need Rust rules.
//
// The schema lives in `ksav-settings`. This module is the page's thin door to
// it: the desktop shell loads the one session file and answers
// `ksav_settings_boot` / `ksav_settings_save`; the server and wasm builds
// answer the `settings` service (`POST /settings`, `ksav_call("settings", …)`).
// Nothing here knows a default, a migration or a bound — those live in Rust and
// this file only carries the JSON across.
//
// `bootSettings()` runs before `main` is imported (see `start.ts`), because the
// application reads `settings` synchronously while it builds its chrome. The
// answer is installed as `globalThis.__ksavSettings`, which is the boot snapshot
// `settings.ts` views.

import { SERVICE_PATH } from "./services.gen";

/** Where an old Ksav kept its blob, and where a browser build still keeps it. */
export const SETTINGS_KEY = "ksav.settings";
/** Where an unreadable stored blob is kept instead of being overwritten. */
export const UNREADABLE_KEY = "ksav.settings.unreadable";

export interface SettingsRules {
  zoomMin: number;
  zoomMax: number;
  zoomStep: number;
  zoomDefault: number;
  snapshotsMin: number;
  snapshotsMax: number;
  snapshotsDefault: number;
  historyMbMin: number;
  historyMbMax: number;
  historyMbDefault: number;
  snapshotMinutesMin: number;
  snapshotMinutesMax: number;
  snapshotMinutesDefault: number;
  scrollSpeedMin: number;
  scrollSpeedMax: number;
  scrollSpeedStep: number;
}

export interface SettingsBoot {
  settings: Record<string, unknown>;
  rules: SettingsRules;
  failure?: string | null;
  imported?: boolean;
}


/** Whether this boot has Rust behind it (desktop shell, wasm, or the server). */
let remoteRules = false;

function isTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

function isWasmBuild(): boolean {
  return typeof __WASM__ !== "undefined" && __WASM__;
}

/** Whether the stored text is a JSON object, which is what the reader accepts. */
function parsesAsObject(text: string): boolean {
  try {
    const value: unknown = JSON.parse(text);
    return !!value && typeof value === "object" && !Array.isArray(value);
  } catch {
    /* silent: a blob that does not parse is not an object */
    return false;
  }
}

function readStored(): string | null {
  try {
    return localStorage.getItem(SETTINGS_KEY);
  } catch {
    /* silent: a storage that cannot be read reads as no preference saved */
    return null;
  }
}

function forgetStored(): void {
  try {
    localStorage.removeItem(SETTINGS_KEY);
  } catch {
    /* silent: a storage that cannot remove keeps the old blob, which is not lost */
  }
}

/**
 * Move an unreadable blob out of the way before anything overwrites it.
 *
 * Kept under `ksav.settings.unreadable`; the original key is cleared only when
 * the copy is safely there, so a browser that cannot write either keeps the
 * original rather than losing the one copy.
 */
function quarantine(raw: string): string | null {
  try {
    localStorage.setItem(UNREADABLE_KEY, raw);
    localStorage.removeItem(SETTINGS_KEY);
    return "localStorage " + UNREADABLE_KEY;
  } catch {
    /* silent: a storage that cannot write leaves the original blob where it was */
    return null;
  }
}

async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const core = await import("@tauri-apps/api/core");
  return core.invoke<T>(cmd, args);
}

/**
 * Ask the wasm worker one question.
 *
 * Before `main` is imported the worker is started here and left in the host's
 * cache, so `WasmBackend` adopts the same module when boot creates the engine.
 * After boot the backend has published `__ksavWasmAsk`, which shares its queue
 * and its worker.
 */
async function askWasm(name: string, input: string): Promise<string> {
  if (globalThis.__ksavWasmAsk) return globalThis.__ksavWasmAsk(name, input);
  const host = await import("@wasm-worker-host");
  const worker = host.createEngineWorker();
  return new Promise<string>((resolve, reject) => {
    const timer = setTimeout(() => {
      worker.onmessage = null;
      reject(new Error("the settings worker did not answer"));
    }, 20_000);
    worker.onmessage = (e: MessageEvent<{ id: number; ok: boolean; output?: string; error?: string }>) => {
      const { id, ok, output, error } = e.data;
      if (id !== 0) return;
      clearTimeout(timer);
      worker.onmessage = null;
      if (ok) resolve(output ?? "");
      else reject(new Error(error ?? "settings worker failed"));
    };
    worker.postMessage({ id: 0, call: name, input });
  });
}

async function askService(input: Record<string, unknown>): Promise<string> {
  if (isTauri()) {
    return invoke<string>("ksav_call", { name: "settings", input: JSON.stringify(input) });
  }
  if (isWasmBuild()) return askWasm("settings", JSON.stringify(input));
  const response = await fetch(SERVICE_PATH.settings, {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify(input),
  });
  if (!response.ok) throw new Error(`settings service: ${response.status}`);
  return response.text();
}

function parseService(body: string): Record<string, unknown> {
  const value: unknown = JSON.parse(body);
  if (!value || typeof value !== "object" || Array.isArray(value)) {
    throw new Error("settings service answered with something that is not an object");
  }
  const object = value as Record<string, unknown>;
  if (object.ok === false) {
    throw new Error(String(object.error ?? "the settings service refused"));
  }
  return object;
}

function validBoot(value: unknown): SettingsBoot {
  const o = value as Partial<SettingsBoot> | null;
  if (!o || typeof o !== "object" || !o.settings || typeof o.settings !== "object" || !o.rules) {
    throw new Error("the shell did not give a boot snapshot");
  }
  return o as SettingsBoot;
}

function adoptLegacy(boot: SettingsBoot, legacy: string | null): void {
  if (legacy === null) return;
  if (boot.imported) {
    forgetStored();
    return;
  }
  if (boot.failure) {
    // Quarantine only a blob that will not read. A boot can also report a
    // failure after reading the blob perfectly well — the shell read the old
    // preferences and could not write the session file (a full disk, a locked
    // file). Moving the readable copy to the unreadable key there did not save
    // anything: the preferences were then under a key nothing ever reads, and
    // the next boot showed the defaults. Leave the old copy where it is.
    if (parsesAsObject(legacy)) return;
    quarantine(legacy);
    return;
  }
  // A browser build that migrated in memory writes the canonical snapshot
  // under the same key, so the next boot reads one shape.
  try {
    localStorage.setItem(SETTINGS_KEY, JSON.stringify(boot.settings));
  } catch {
    /* silent: the old blob is still there if this write could not happen */
  }
}

async function bootFromService(legacy: string | null): Promise<SettingsBoot> {
  const body = await askService({ op: "boot", stored: legacy });
  return validBoot(parseService(body));
}

/**
 * A static bundle with no engine behind it — the browser tests' build — has no
 * Rust to ask. It gets a fixture snapshot the test page injected; a canonical
 * snapshot the app itself saved under `ksav.settings` is already in the flat
 * shape and is read as it is.
 */
function bootFromFixture(legacy: string | null): SettingsBoot {
  const fixture = globalThis.__ksavSettings;
  if (!fixture) throw new Error("settings: no boot snapshot was given");
  if (legacy === null || legacy === "") return validBoot(fixture);
  try {
    const parsed: unknown = JSON.parse(legacy);
    if (parsed && typeof parsed === "object" && !Array.isArray(parsed)) {
      return validBoot({
        ...fixture,
        settings: { ...fixture.settings, ...(parsed as Record<string, unknown>) },
        failure: null,
        imported: false,
      });
    }
  } catch {
    /* silent: a blob that will not parse falls through to the failure answer below */
  }
  return {
    settings: fixture.settings,
    rules: fixture.rules,
    failure: "your Ksav preferences would not read (not JSON) — a fresh set is being shown",
    imported: false,
  };
}

async function bootAll(): Promise<SettingsBoot> {
  const legacy = readStored();
  if (isTauri()) {
    remoteRules = true;
    const boot = validBoot(await invoke<SettingsBoot>("ksav_settings_boot", { legacy }));
    adoptLegacy(boot, legacy);
    return boot;
  }
  if (isWasmBuild()) {
    remoteRules = true;
    const boot = await bootFromService(legacy);
    adoptLegacy(boot, legacy);
    return boot;
  }
  if (legacy === null && globalThis.__ksavSettings) {
    return validBoot(globalThis.__ksavSettings);
  }
  try {
    const boot = await bootFromService(legacy);
    remoteRules = true;
    adoptLegacy(boot, legacy);
    return boot;
  } catch {
    const boot = bootFromFixture(legacy);
    if (legacy !== null && boot.failure) quarantine(legacy);
    return boot;
  }
}

/**
 * Load the settings before the application module runs, and install the
 * snapshot where `settings.ts` reads it.
 */
export async function bootSettings(): Promise<void> {
  const boot = await bootAll();
  globalThis.__ksavSettings = boot;
}

/**
 * Hand a changed settings object to Rust and get the clamped snapshot back.
 *
 * `null` when this build has no Rust behind it (the static test bundle) or when
 * the answer did not arrive; the localStorage copy is still written by
 * `saveSettings` in that case.
 */
export async function saveSnapshot(
  settings: Record<string, unknown>,
): Promise<Record<string, unknown> | null> {
  if (isTauri()) {
    const boot = validBoot(await invoke<SettingsBoot>("ksav_settings_save", { settings }));
    return boot.settings;
  }
  if (!isTauri() && !remoteRules) return null;
  try {
    if (isWasmBuild() && !globalThis.__ksavWasmAsk) return null;
    const body = await askService({ op: "save", settings });
    const answer = parseService(body);
    const next = answer.settings;
    return next && typeof next === "object" && !Array.isArray(next)
      ? (next as Record<string, unknown>)
      : null;
  } catch {
    /* silent: a save that did not answer leaves the live setting unchanged */
    return null;
  }
}

/**
 * Validate a ribbon file through Rust: `kind: "ksav-ribbon"` and the part-by-
 * part reading live in `ksav-settings` and nowhere else.
 */
export async function readRibbonFile(text: string): Promise<unknown | null> {
  try {
    const body = await askService({ op: "ribbon", text });
    const answer = parseService(body);
    return answer.ribbon ?? null;
  } catch {
    /* silent: an unreadable ribbon validates to nothing; the caller keeps its own */
    return null;
  }
}
