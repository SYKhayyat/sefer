// "That felt off": write down what just happened, for a defect that is hard to
// describe. The record is a file on the writer's own machine and nothing is
// sent anywhere. It holds a DOM snapshot of the window (which includes the
// text on screen), the last commands, the interface settings and an optional
// one-line note.

import { saveExportAs, type ExportFile, type SaveOutcome } from "./files";
import { askText } from "./formmodal";
import { t } from "./i18n";
import { recentCommands, type RecentCommand } from "./recent";
import { setStatus } from "./runtime";
import { settings } from "./settings";

/** Settings that are the writer's own words rather than the interface's state. */
const PRIVATE_SETTINGS = ["customCommands", "snippets", "macros", "reviewer", "newDocument"];

export function interfaceSettings(all: object): Record<string, unknown> {
  return Object.fromEntries(Object.entries(all).filter(([key]) => !PRIVATE_SETTINGS.includes(key)));
}

/** The window's markup, without its scripts. */
function domSnapshot(): string {
  const copy = document.documentElement.cloneNode(true) as HTMLElement;
  for (const script of Array.from(copy.querySelectorAll("script"))) script.remove();
  return copy.outerHTML;
}

export interface FeltRecord {
  at: string;
  note: string;
  window: { width: number; height: number };
  commands: { at: string; id: string }[];
  settings: Record<string, unknown>;
  dom: string;
}

function feltRecord(input: {
  at: Date;
  note: string;
  width: number;
  height: number;
  commands: RecentCommand[];
  settings: object;
  dom: string;
}): FeltRecord {
  return {
    at: input.at.toISOString(),
    // One line, as asked for.
    note: input.note.replace(/\s+/g, " ").trim(),
    window: { width: input.width, height: input.height },
    commands: input.commands.map((c) => ({ at: new Date(c.at).toISOString(), id: c.id })),
    settings: interfaceSettings(input.settings),
    dom: input.dom,
  };
}

/** What the command touches outside itself, so a test can stand in for it. */
export interface FeltDeps {
  snapshot(): { dom: string; width: number; height: number };
  askNote(): Promise<string | null>;
  save(file: ExportFile): Promise<SaveOutcome>;
  said(sentence: string): void;
}

const live: FeltDeps = {
  snapshot: () => ({ dom: domSnapshot(), width: window.innerWidth, height: window.innerHeight }),
  askNote: () => askText(t("feltAsk"), "", { title: t("feltTitle"), okLabel: t("feltSave") }),
  save: saveExportAs,
  said: (sentence) => setStatus(sentence, "ok"),
};

export async function recordFelt(deps: FeltDeps = live): Promise<void> {
  // Taken first: the note's dialog must not be in the picture, and nothing done
  // while it is open belongs to what felt off.
  const at = new Date();
  const seen = deps.snapshot();
  const commands = recentCommands();
  const note = await deps.askNote();
  if (note === null) return;
  const record = feltRecord({ at, note, commands, settings, ...seen });
  const outcome = await deps.save({
    name: `ksav-felt-off-${at.toISOString().slice(0, 19).replace(/:/g, "-")}.json`,
    bytes: new TextEncoder().encode(JSON.stringify(record, null, 2)),
    mime: "application/json",
    filter: "JSON",
    extensions: ["json"],
  });
  if (outcome === "cancelled") return;
  deps.said(t(outcome === "saved" ? "feltSaved" : "feltDownloaded"));
}
