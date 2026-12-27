// The plugins panel: what is installed, installing a package from a file, and
// the store when its button is pressed.
//
// Nothing on this panel decides whether a plugin may do something — the
// manifest's permissions are checked in `girsa-plugin` when a package is
// read and when a plugin asks for storage. This file draws rows and sends
// what the reader clicked. The store is only ever asked on the button; the
// window never checks it on start and has no timer.

import { api, isShell, type InstalledPlugin, type StorePlugin, type StoreRelease } from "./api.ts";
import { about, announces, button, confirmThat, region, shut } from "./controls.ts";
import { fill, say } from "./say.ts";
import { sayTrouble } from "./trouble.ts";

/** A version as three numbers, ignoring build metadata and a pre-release tag. */
function versionParts(text: string): [number, number, number] | null {
  const clean = text.trim().split("+")[0].split("-")[0];
  const parts = clean.split(".");
  if (parts.length !== 3) return null;
  const nums = parts.map((p) => (/^\d+$/.test(p) ? Number(p) : NaN));
  if (nums.some((n) => Number.isNaN(n))) return null;
  return [nums[0], nums[1], nums[2]];
}

/** Whether `running` is at least `min` — `minAppVersion` compatibility. */
export function atLeast(min: string, running: string): boolean {
  const a = versionParts(min);
  const b = versionParts(running);
  if (!a || !b) return false;
  for (let i = 0; i < 3; i++) {
    if (a[i] !== b[i]) return a[i] < b[i];
  }
  return true;
}

/** The newest release of a store plugin this Girsa can run, if any. */
export function newestCompatible(plugin: StorePlugin, running: string): StoreRelease | null {
  let best: StoreRelease | null = null;
  let bestParts: [number, number, number] | null = null;
  for (const release of plugin.releases) {
    if (!atLeast(release.minAppVersion, running)) continue;
    const parts = versionParts(release.version);
    if (!parts) continue;
    const later =
      !bestParts ||
      parts[0] > bestParts[0] ||
      (parts[0] === bestParts[0] &&
        (parts[1] > bestParts[1] || (parts[1] === bestParts[1] && parts[2] > bestParts[2])));
    if (later) {
      best = release;
      bestParts = parts;
    }
  }
  return best;
}

/** What a plugin asked for, in the panel's own words. */
export function permissionLines(plugin: InstalledPlugin): string[] {
  const lines: string[] = [];
  const p = plugin.manifest.permissions;
  if (p.commands.length) lines.push(fill("pluginsPermCommands", { count: p.commands.length }));
  if (p.storage) lines.push(say("pluginsPermStorage"));
  if (p.network.length) lines.push(fill("pluginsPermNetwork", { hosts: p.network.join(", ") }));
  return lines;
}

export class PluginsView {
  readonly element: HTMLElement;
  private readonly body: HTMLElement;
  private readonly status: HTMLElement;
  private installed: InstalledPlugin[] = [];
  private store: { running: string; plugins: StorePlugin[] } | null = null;
  private busy = false;

  constructor() {
    this.element = document.createElement("div");
    this.element.className = "plugins";
    this.element.hidden = true;
    const sheet = region("dialog", say("plugins"), "plugins-sheet");
    const head = document.createElement("header");
    head.className = "settings-head";
    const title = document.createElement("h2");
    title.textContent = say("plugins");
    head.append(title, shut(() => this.close()));
    this.status = document.createElement("p");
    this.status.className = "plugins-status";
    announces(this.status, say("plugins"));
    this.body = document.createElement("div");
    this.body.className = "plugins-body";
    announces(this.body, say("plugins"));
    sheet.append(head, about(say("pluginsAbout")), this.status, this.body);
    this.element.append(sheet);
    this.element.addEventListener("pointerdown", (event) => {
      if (event.target === this.element) this.close();
    });
  }

  get isOpen(): boolean {
    return !this.element.hidden;
  }

  close(): void {
    this.element.hidden = true;
  }

  async toggle(): Promise<void> {
    if (this.isOpen) {
      this.close();
      return;
    }
    await this.show();
  }

  async show(): Promise<void> {
    this.element.hidden = false;
    await this.refresh();
  }

  private async refresh(): Promise<void> {
    if (!isShell()) {
      this.installed = [];
      this.draw();
      this.status.textContent = say("pluginsShellOnly");
      return;
    }
    try {
      this.installed = await api.plugins();
      this.status.textContent = "";
      this.status.removeAttribute("title");
      this.status.classList.remove("is-trouble");
    } catch (e) {
      sayTrouble(this.status, e, "general");
    }
    this.draw();
  }

  private async act(work: () => Promise<InstalledPlugin[]>): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    try {
      this.installed = await work();
      this.status.textContent = "";
      this.status.removeAttribute("title");
      this.status.classList.remove("is-trouble");
    } catch (e) {
      sayTrouble(this.status, e, "general");
    } finally {
      this.busy = false;
      this.draw();
    }
  }

  private async install(): Promise<void> {
    if (!isShell()) {
      this.status.textContent = say("pluginsShellOnly");
      return;
    }
    try {
      const { open } = await import("@tauri-apps/plugin-dialog");
      const chosen = await open({
        multiple: false,
        filters: [{ name: "Girsa plugin", extensions: ["girsa-plugin"] }],
      });
      if (typeof chosen !== "string") return;
      await this.act(() => api.pluginInstall(chosen));
      const file = chosen.split(/[\\/]/).pop() ?? chosen;
      this.status.textContent = fill("pluginsInstalledToast", { name: file });
    } catch (e) {
      sayTrouble(this.status, e, "general");
    }
  }

  private async run(plugin: InstalledPlugin, command: string): Promise<void> {
    if (!isShell()) {
      this.status.textContent = say("pluginsShellOnly");
      return;
    }
    if (this.busy) return;
    this.busy = true;
    this.status.textContent = say("pluginsRunning");
    try {
      const outcome = await api.pluginRun(plugin.manifest.id, command);
      this.status.classList.toggle("is-trouble", outcome.status !== 0);
      this.status.textContent =
        outcome.status === 0
          ? outcome.output || say("pluginsRunOk")
          : fill("pluginsRunFailed", { status: String(outcome.status), output: outcome.output });
    } catch (e) {
      sayTrouble(this.status, e, "general");
    } finally {
      this.busy = false;
      this.draw();
    }
  }

  private async storeInstall(plugin: StorePlugin, release: StoreRelease): Promise<void> {
    if (!isShell()) {
      this.status.textContent = say("pluginsShellOnly");
      return;
    }
    if (this.busy) return;
    this.busy = true;
    try {
      this.installed = await api.pluginStoreInstall(plugin.id, release.version);
      this.status.textContent = fill("pluginsInstalledToast", { name: plugin.name });
      this.status.classList.remove("is-trouble");
    } catch (e) {
      sayTrouble(this.status, e, "general");
    } finally {
      this.busy = false;
      this.draw();
    }
  }

  private async openStore(): Promise<void> {
    if (!isShell()) {
      this.status.textContent = say("pluginsShellOnly");
      return;
    }
    try {
      const catalogue = await api.pluginStore();
      this.store = { running: catalogue.running, plugins: catalogue.plugins };
      this.status.textContent = "";
      this.status.removeAttribute("title");
      this.status.classList.remove("is-trouble");
    } catch (e) {
      sayTrouble(this.status, e, "general");
    }
    this.draw();
  }

  private draw(): void {
    this.body.replaceChildren();
    this.body.append(this.heading(say("pluginsInstalled")));
    if (!this.installed.length) {
      const none = document.createElement("p");
      none.className = "plugins-note";
      none.textContent = say("pluginsNone");
      this.body.append(none);
    }
    for (const plugin of this.installed) this.body.append(this.row(plugin));

    const actions = document.createElement("div");
    actions.className = "plugins-actions";
    const install = button(say("pluginsInstall"), say("pluginsInstallWhy"), () => this.install());
    const store = button(say("pluginsStore"), say("pluginsStoreWhy"), () => this.openStore());
    actions.append(install, store);
    this.body.append(actions);

    if (this.store) {
      this.body.append(this.heading(say("pluginsStoreTitle")));
      if (!this.store.plugins.length) {
        const none = document.createElement("p");
        none.className = "plugins-note";
        none.textContent = say("pluginsStoreEmpty");
        this.body.append(none);
      }
      for (const plugin of this.store.plugins) this.body.append(this.storeRow(plugin, this.store.running));
    }
  }

  private heading(text: string): HTMLElement {
    const out = document.createElement("h3");
    out.className = "settings-heading";
    out.textContent = text;
    return out;
  }

  private row(plugin: InstalledPlugin): HTMLElement {
    const row = document.createElement("div");
    row.className = "plugins-row";
    const main = document.createElement("div");
    main.className = "plugins-main";
    const name = document.createElement("strong");
    name.textContent = `${plugin.manifest.name} ${plugin.manifest.version}`;
    const id = document.createElement("span");
    id.className = "plugins-id";
    id.textContent = plugin.manifest.id;
    main.append(name, " ", id);
    if (plugin.manifest.description) {
      const desc = document.createElement("p");
      desc.className = "plugins-note";
      desc.textContent = plugin.manifest.description;
      main.append(desc);
    }
    const perms = permissionLines(plugin);
    const permLine = document.createElement("p");
    permLine.className = "plugins-note";
    permLine.textContent = perms.length ? perms.join(" · ") : say("pluginsNoPermissions");
    main.append(permLine);
    const commands = plugin.manifest.contributes.commands;
    if (commands.length) {
      const list = document.createElement("div");
      list.className = "plugins-commands";
      for (const command of commands) {
        const runnable = Boolean(command.module && command.handler);
        const run = button(
          `${say("pluginsRun")} · ${command.title}`,
          command.description || (runnable ? command.name : say("pluginsNoModule")),
          () => void this.run(plugin, command.name),
        );
        run.disabled = !plugin.enabled || !runnable;
        run.title = command.description || command.name;
        list.append(run);
      }
      main.append(list);
    }

    const controls = document.createElement("div");
    controls.className = "plugins-row-actions";
    const state = document.createElement("span");
    state.className = "plugins-state";
    state.textContent = plugin.enabled ? say("pluginsEnabled") : say("pluginsDisabled");
    const toggle = button(
      plugin.enabled ? say("pluginsDisable") : say("pluginsEnable"),
      plugin.enabled ? say("pluginsDisable") : say("pluginsEnable"),
      () => this.act(() => api.pluginSetEnabled(plugin.manifest.id, !plugin.enabled)),
    );
    const remove = button(say("pluginsRemove"), say("pluginsRemove"), async () => {
      const yes = await confirmThat(fill("pluginsRemoveAsk", { name: plugin.manifest.name }));
      if (!yes) return;
      await this.act(() => api.pluginRemove(plugin.manifest.id));
    });
    controls.append(state, toggle, remove);
    row.append(main, controls);
    return row;
  }

  private storeRow(plugin: StorePlugin, running: string): HTMLElement {
    const row = document.createElement("div");
    row.className = "plugins-row";
    const main = document.createElement("div");
    main.className = "plugins-main";
    const name = document.createElement("strong");
    name.textContent = plugin.name;
    const id = document.createElement("span");
    id.className = "plugins-id";
    id.textContent = plugin.id;
    main.append(name, " ", id);
    if (plugin.description) {
      const desc = document.createElement("p");
      desc.className = "plugins-note";
      desc.textContent = plugin.description;
      main.append(desc);
    }
    const release = newestCompatible(plugin, running);
    const facts = document.createElement("p");
    facts.className = "plugins-note";
    if (release) {
      const rating = release.rating.count
        ? fill("pluginsRating", { average: release.rating.average.toFixed(1), count: release.rating.count })
        : "";
      facts.textContent = [
        fill("pluginsRelease", { version: release.version }),
        say("pluginsCompatible"),
        fill("pluginsDownloads", { count: release.downloads }),
        rating,
      ]
        .filter(Boolean)
        .join(" · ");
    } else {
      const min = plugin.releases.at(-1)?.minAppVersion ?? "";
      facts.textContent = min
        ? `${say("pluginsIncompatible")} · ${fill("pluginsNeeds", { version: min })}`
        : say("pluginsStoreNoneCompatible");
      facts.classList.add("is-trouble");
    }
    main.append(facts);
    if (release) {
      const install = button(
        say("pluginsStoreInstall"),
        release.sha256 ? say("pluginsStoreInstallWhy") : say("pluginsNoChecksum"),
        () => void this.storeInstall(plugin, release),
      );
      install.disabled = !release.sha256;
      install.title = release.sha256 ? release.version : say("pluginsNoChecksum");
      const controls = document.createElement("div");
      controls.className = "plugins-row-actions";
      controls.append(install);
      row.append(main, controls);
    } else {
      row.append(main);
    }
    return row;
  }
}
